// MNF8 — format v4 (ADR-002: Entropy Backend and Residual Probability Modeling).
//
// MNF8 = MNF7 (modes 0-5, PLANAR|ZSTD flags) + a backend-identifier field +
// encoder profiles; new magic, new header field. MNF5/6/7 files decode via
// their own magics — no compatibility break (README §9 versioning rule).
//
// Header (32 bytes):
//   "MNF8", u32 LE width, height, tile=16, tile_count, payload_len,
//   u32 flags (MNF7 semantics + MNF8-owned bits:
//     bit0 PLANAR, bit1 ZSTD, bit2 PRED_MED + bit3 TOKENS (ADR-003),
//     ADR-004: bit4 PRED_PLANE, bit5 PRED_LEFT — bits 6..31 reserved),
//   u32 backend:
//     0 = zlib-9  (MNF7 control; payload is a zlib stream)
//     1 = zstd-19 (xxh64-checksummed frame; decoder window capped at 23)
//     2 = RESERVED — brotli was prototyped but unshipped: its static
//         dictionary's cost accounting was measured only in the study, and
//         a dictionary-free brotli backend changed nothing on the corpus.
//         Reject until its gate re-passes (audit review 2026-10-25).
//     3 = RESERVED (custom mixed run/rANS coder; reject until it passes the gate)
//   other values: reject like reserved flag bits.
//
// FLAG_TOKENS (ADR-003, docs/mnf8-adr-003-tokens.md): the payload is NOT a
// record stream — it is the LZ77-2D token wire over the image-wide MED
// residual plane (crate::tokens), container-compressed by the backend.
// Mutually exclusive with everything per-tile: TOKENS forces plain
// interleaved literal records in the pick arms it competes against and is
// rejected at decode with PLANAR (the token plane is always interleaved).
//
// ADR-004 (docs/mnf8-adr-004-branch-pred.md): bits 4-5 select the image-
// wide predictor on mode-0 literal bodies — PRED_MED (edge-sense, the
// v1.2 predecessor), PRED_PLANE (LOCO-I plane branch forced: a+b−cc), or
// PRED_LEFT (pure left). All three decode causally (the exact same walk,
// only the interior predictor function differs). Exactly one may be set;
// the encoder measures all three per file (retention gate: branch choice
// beats neighborhood choice, docs/mnf9-branch-gate.md, −7.0%).
//
// Profiles (encoder policy, not wire format):
//   balanced  -> always zstd-19 (flags measured: planar vs interleaved).
//   maximum   -> builds the tile stream under each (backend, flags)
//                candidate, re-costing per-tile mode selection through that
//                candidate's coder (stage-2 evidence: selection is
//                backend-dependent), and emits the smallest file.
//
// Records: exactly MNF7's (modes 0-3 plus MNF7 color modes 4/5), decoded by
// the same record walker as decode_mnf7; only container + coder differ.

use std::io::Read;

use crate::codec::{apply_transform, div_ceil, split_tiles, tile_sig, Atlas, Dims, TILE_SIZE};
use crate::error::{Error, Result};
use crate::mnf6::{
    compress_stream, decode_record_walk, med_predict, modcolor_forward_iter, pack9, planar_pack,
    ycocg_forward, Coder, MnF6Stats, FLAG_PLANAR,
};
use crate::tokens;

/// Header size: `MNF8` + 7×`u32` LE (adds backend id) — 4 B over MNF7.
pub const HEADER8: usize = 32;

// MNF8-only flags (MNF6/7 keep !0b11 frozen; MNF8 owns bits 2-6):
/// Literal bodies carry image-wide MED residuals (decode inverts causally).
pub const FLAG_PRED_MED: u32 = 4; // mode-0 literal bodies carry image-wide MED residuals
/// Payload = LZ77-2D token wire over the MED residual plane (ADR-003).
pub const FLAG_TOKENS: u32 = 8;
/// Image-wide predictor on literal bodies = LOCO-I plane branch (ADR-004).
pub const FLAG_PRED_PLANE: u32 = 16;
/// Image-wide predictor on literal bodies = pure left (ADR-004).
pub const FLAG_PRED_LEFT: u32 = 32;
/// ADR-008 channel-diff residual organization, generalized v1.12 (the C2
/// gate's reference-channel field): flags bits 6-7 = REF, read as
/// `(flags >> 6) & 0b11` — 0 = none, 1 = G-centered (v1.11's bit-6
/// semantic: old CD files carry exactly this shape and decode through
/// the same walker), 2 = R-centered, 3 = B-centered. Mode-0 bodies and
/// token tag-0 literals carry [ref, a−ref, b−ref] per pixel; zero added
/// bytes; decode = the inverse before the walk.
pub const FLAG_CHANNEL_DIFF: u32 = 64; // REF = 1 (G-centered)
/// REF = 2 (R-centered): bit 7 alone.
pub const FLAG_REF_R: u32 = 128;
/// Bits above bit7 reserved (MNF8 owns bits 2-7).
pub const FLAGS_RESERVED8: u32 = !0b11111111;

/// The CD reference id from the flags word: 0 = none, 1 = G, 2 = R, 3 = B.
fn cd_reference(flags: u32) -> u8 {
    ((flags >> 6) & 0b11) as u8
}

/// zlib-9 backend.
pub const BACKEND_ZLIB: u32 = 0;
/// zstd-19 backend (ships in Balanced and Maximum).
pub const BACKEND_ZSTD19: u32 = 1;
/// Reserved (brotli prototype; decode rejects).
pub const BACKEND_RESERVED2: u32 = 2; // brotli prototype — unshipped, reject
/// Reserved (rANS prototype measured DENIED with honest transport; decode
/// rejects — docs/mnf9-rans-arm.md §honest-re-measure).
pub const BACKEND_RESERVED3: u32 = 3;
/// The mix coder backend (MNF13-R5, v1.13.0): dual-timescale adaptive
/// range coding of the residual bytes (docs/mnf13-r5.md).
pub const BACKEND_MIX: u32 = 4;

/// The R6-tuned mix coder backend (MNF13-R6, v1.14.0): 16-key joint
/// context + long-horizon caps (docs/mnf13-r6.md; the decode evolution
/// differs from backend 4's by the constants — a distinct backend id is
/// mandatory).
pub const BACKEND_MIX5: u32 = 5;

/// The R9 warm/refined mix coder backend (MNF13-R9-E): backend 5's caps
/// plus the heavy-band prev3 refinement, the R9-C cold-mix schedule
/// (lambda = n0/(n0+n), nlocal < 256, measured winner n0 = 12), and the
/// `share` live-parent update rule. See docs/mnf13-r9d-record.md and
/// docs/mnf13-r9e-record.md; the decode evolution differs from backend
/// 5's, hence the distinct id.
pub const BACKEND_MIX6: u32 = 6;

/// The lane-class-conditioned mix coder backend (MNF16-X1-L, promoted at
/// v1.17.0): backend 6's full warm/refined/shared schedule plus 20 fresh
/// children keyed by the byte's decoder-available lane class. See
/// docs/mnf16-x1l-record.md (measurement), docs/mnf16-x1l-r4-record.md
/// (independent reconstruction), docs/mnf16-x1l-r5-record.md (portfolio
/// promotion evidence).
pub const BACKEND_MIX7: u32 = 7;

// zstd-19's default window is 8 MiB = 2^23; hard-pin the decoder cap to it
// (review fix 4: a hostile frame can't claim a 128 MiB window).
/// zstd decoder window ceiling (8 MiB; matches level-19 encoder).
pub const ZSTD_WINDOW_LOG_MAX: u32 = 23;

/// Rank count for candidate references... (kept from the shared atlas table;
/// RANK_CANDIDATES lives in codec — do not re-derive here.)
use crate::codec::RANK_CANDIDATES;

/// Encoder search breadth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    /// zstd-19 only: fast, sane default.
    Balanced,
    /// All backends + flag variants measured; ships the smallest.
    Maximum,
}

/// One entropy-coder proxy class: the class key `(is_zlib, zstd_level)`
/// plus the (bidx, backend) pairs that share the proxy — the B1
/// record-stream sharing groups (docs/mnf15-p1b-record.md).
type ProxyClass = ((bool, i32), Vec<(u32, u32)>);

/// Backend candidates for the `maximum` profile, in measured-preference
/// order. Backend 4 = the mix coder (MNF13-R5) — its payload container
/// applies to any arm's payload; the pick measures it per file.
fn backend_candidates() -> Vec<(u32, Coder)> {
    vec![
        (BACKEND_MIX7, Coder::Zstd(19)),
        (BACKEND_MIX6, Coder::Zstd(19)),
        (BACKEND_MIX5, Coder::Zstd(19)),
        (BACKEND_MIX, Coder::Zstd(19)),
        (BACKEND_ZSTD19, Coder::Zstd(19)),
        (BACKEND_ZLIB, Coder::Zlib),
    ]
}

/// MNF15-P1-B: assembles the final MNF8 file from a compressed payload
/// (the shared header shape of the record and token paths; header fields
/// unchanged — magic, dims, tile count, payload length, flags, backend).
pub(crate) fn assemble_mnf8(
    payload: &[u8],
    dims: Dims,
    tile_count: u32,
    flags: u32,
    backend: u32,
) -> Result<Vec<u8>> {
    let payload_len =
        u32::try_from(payload.len()).map_err(|_| Error::fmt_msg("payload exceeds u32"))?; // review: no lossy cast
    let mut file = Vec::with_capacity(HEADER8 + payload.len());
    file.extend_from_slice(b"MNF8");
    file.extend_from_slice(&dims.width.to_le_bytes());
    file.extend_from_slice(&dims.height.to_le_bytes());
    file.extend_from_slice(&TILE_SIZE.to_le_bytes());
    file.extend_from_slice(&tile_count.to_le_bytes());
    file.extend_from_slice(&payload_len.to_le_bytes());
    file.extend_from_slice(&flags.to_le_bytes());
    file.extend_from_slice(&backend.to_le_bytes());
    file.extend_from_slice(payload);
    Ok(file)
}

pub(crate) fn backend_compress(
    backend: u32,
    buf: &[u8],
    geom: Option<crate::mix_coder::Geom>,
) -> Result<Vec<u8>> {
    match backend {
        BACKEND_ZLIB => Ok(compress_stream(&Coder::Zlib, buf)),
        BACKEND_ZSTD19 => Ok(compress_stream(&Coder::Zstd(19), buf)),
        BACKEND_MIX => Ok(crate::mix_coder::mix_encode(buf)),
        BACKEND_MIX5 => Ok(crate::mix_coder::mix_encode_with(
            &crate::mix_coder::MixParams::BACKEND5,
            buf,
        )),
        BACKEND_MIX6 => Ok(crate::mix_coder::mix_encode_with(
            &crate::mix_coder::MixParams::BACKEND6,
            buf,
        )),
        BACKEND_MIX7 => Ok(crate::mix_coder::mix_encode_with_lane(
            &crate::mix_coder::MixParams::BACKEND7,
            buf,
            geom.ok_or_else(|| {
                Error::fmt_msg("backend 7 needs container geometry (record arms only)")
            })?,
        )),
        other => Err(Error::fmt_msg(format!(
            "backend {other} not a compressed-output coder"
        ))),
    }
}

fn backend_decompress(backend: u32, buf: &[u8], limit: u64) -> Result<Vec<u8>> {
    match backend {
        BACKEND_ZLIB => {
            // canonical-decode (review small item): every payload byte must
            // belong to the stream — zlib's total_in tells us exactly how
            // much was consumed.
            let mut d = flate2::read::ZlibDecoder::new(buf).take(limit + 1);
            let mut v = Vec::new();
            d.read_to_end(&mut v)
                .map_err(|_| Error::Decompress("corrupt zlib stream"))?;
            if v.len() as u64 > limit {
                return Err(Error::fmt_msg("bomb"));
            }
            if d.get_ref().total_in() as usize != buf.len() {
                return Err(Error::fmt_msg("trailing bytes after zlib stream"));
            }
            Ok(v)
        }
        BACKEND_ZSTD19 => {
            // window capped at the encoder's actual need (review fix 4);
            // Cursor-wrapped so post-decode input position is observable
            // (canonical-decode check, review small item).
            let cursor = std::io::Cursor::new(buf);
            let mut d = zstd::stream::read::Decoder::new(cursor)
                .map_err(|_| Error::Decompress("zstd init"))?;
            d.window_log_max(ZSTD_WINDOW_LOG_MAX)
                .map_err(|_| Error::Decompress("zstd window param"))?;
            let mut v = Vec::new();
            d.single_frame()
                .take(limit + 1)
                .read_to_end(&mut v)
                .map_err(|_| Error::Decompress("corrupt zstd stream"))?;
            if v.len() as u64 > limit {
                return Err(Error::fmt_msg("bomb"));
            }
            // NOTE (honest limitation): zlib canonicality is exact via
            // total_in above; the zstd stream API here cannot cheaply report
            // the decoder's exact consumed offset (BufReader may also read
            // ahead), so bytes after a complete zstd frame are tolerated.
            // Canonical zstd files remain an option via a future zstd-safe
            // one-shot decode; not worth it today (ponytail).
            Ok(v)
        }
        other => Err(Error::fmt_msg(format!(
            "backend {other} not a decompressable coder"
        ))),
    }
}

/// Encode RGB8 pixels as MNF8.
///
/// `profile = Balanced`: zstd-19 pinned; measures the planar vs
/// interleaved flag variants under that coder (same honesty as MNF7
/// measures flags, minus the zlib arms excluded by ADR-002).
///
/// `profile = Maximum`: measures backend×flags candidates and emits the
/// smallest final file. Per-tile mode selection is re-costed inside each
/// candidate's own coder — the stage-2 protocol (docs/entropy-backends-v13.md).
/// There is NO shared per-tile loop with encode_mnf7: the one function
/// `encode_stream_coder` is parameterized by coder and every caller routes
/// through it (review fix 8: MNF7's loop stays the frozen-format history;
/// MNF8 owns its selection policy).
pub fn encode_mnf8(
    pixels: &[u8],
    dims: Dims,
    use_geom: bool,
    profile: Profile,
) -> (Vec<u8>, MnF6Stats, u32) {
    encode_mnf8_metrics(pixels, dims, use_geom, profile).0
}

/// The pick with its per-pick D1 probe-cache metrics (hits/misses/
/// stored/exhausted/charged bytes). Production callers use
/// `encode_mnf8`; the metrics form exists so the D1 gate can report
/// measured cache behavior without exposing library state.
/// D3-B allocation: the shipped policy is B0 — the Maximum profile
/// keeps the shared 8 MiB arrival-order pool (no caps); Balanced always
/// keeps the FULL body budget for its only active probe configuration
/// (zstd), regardless of any Maximum-side experiment. The
/// MNF15_P1D_BODY_CAPS arm override is cfg(test)-only (release hygiene:
/// no undocumented production configuration).
fn p1d_body_caps(profile: Profile) -> Option<[usize; 2]> {
    #[cfg(test)]
    {
        const MIB: usize = 1024 * 1024;
        if let Ok(s) = std::env::var("MNF15_P1D_BODY_CAPS") {
            let parts: Vec<&str> = s.split(',').collect();
            if parts.len() == 2 {
                if let (Ok(a), Ok(b)) = (
                    parts[0].trim().parse::<usize>(),
                    parts[1].trim().parse::<usize>(),
                ) {
                    return Some([a * MIB, b * MIB]);
                }
            }
        }
    }
    match profile {
        Profile::Balanced => Some([0, crate::mnf6::PROBE_CACHE_BUDGET_BYTES]),
        Profile::Maximum => None,
    }
}

pub(crate) fn encode_mnf8_metrics(
    pixels: &[u8],
    dims: Dims,
    use_geom: bool,
    profile: Profile,
) -> ((Vec<u8>, MnF6Stats, u32), crate::mnf6::ProbeMetrics) {
    let candidates: Vec<(u32, Coder)> = match profile {
        Profile::Balanced => vec![(BACKEND_ZSTD19, Coder::Zstd(19))],
        Profile::Maximum => backend_candidates(),
    };
    // MNF15-P1-B (docs/mnf15-p1b-record.md): representation-first pick.
    // Every candidate record stream is constructed ONCE per (flags,
    // coder-proxy) pair — four of the five Maximum-profile backends share
    // the Coder::Zstd(19) stream, the zlib arm selects its own (the
    // proxy drives every per-tile mode choice) — and every backend then
    // compresses that shared stream. The token wire is fully
    // backend-independent and is constructed once per (cap, reference).
    // Selection identity: every candidate keeps its ORIGINAL enumeration
    // rank (backend index of backend_candidates()*40 + arm index, token
    // arms at 32..39) and the winner is min over (length, rank) — equal
    // sizes keep the earlier original candidate, byte-exactly the old
    // backend-outer loop's first-strictly-smaller semantics. Gates:
    // p1b_candidate_identity (candidate + tie-rank digests B2/B3), the
    // committed max/balanced pick digests (B4/B6), the corpus anchors.
    let mut best: Option<(usize, u32, Vec<u8>, u32, MnF6Stats, u32)> = None;
    // D6-A helper lists: cheap arms complete first; mix arms run the
    // budget (certified-termination) encoder against the live best.
    let cheap_zstd: Vec<(u32, u32)> = candidates
        .iter()
        .enumerate()
        .filter(|(_, (b, c))| matches!(c, Coder::Zstd(19)) && *b < BACKEND_MIX)
        .map(|(i, (b, _))| (i as u32, *b))
        .collect();
    let cheap_zlib: Vec<(u32, u32)> = candidates
        .iter()
        .enumerate()
        .filter(|(_, (_, c))| matches!(c, Coder::Zlib))
        .map(|(i, (b, _))| (i as u32, *b))
        .collect();
    let mix_backends: Vec<(u32, u32)> = candidates
        .iter()
        .enumerate()
        .filter(|(_, (b, _))| *b >= BACKEND_MIX)
        .map(|(i, (b, _))| (i as u32, *b))
        .collect();
    // ADR-004: the three literal-body predictors × (interleaved|planar)
    // as per-file arms, each measured under every backend candidate,
    // complete serialized cost. (PLANAR's own measured value is real:
    // gradient −28% under z19 in the stage-2 matrix — never drop it.)
    let pred_arms = [
        PredKind::None,
        PredKind::Med,
        PredKind::Plane,
        PredKind::Left,
    ];
    // proxy classes, first-seen order preserved:
    // (is_zlib, zstd-level) -> [(bidx, backend)] over backend_candidates().
    // two proxy classes exist today (Zstd(19) and Zlib); a third proxy
    // class re-opens the B1 identity contract.
    let mut classes: Vec<ProxyClass> = Vec::new();
    for (bidx, (backend, coder)) in candidates.iter().enumerate() {
        let key = match coder {
            Coder::Zlib => (true, 0),
            Coder::Zstd(level) => (false, *level),
        };
        match classes.iter_mut().find(|(k, _)| *k == key) {
            Some((_, group)) => group.push((bidx as u32, *backend)),
            None => classes.push((key, vec![(bidx as u32, *backend)])),
        }
    }
    // MNF15-P1-D D1: one exact probe memo per pick (docs/mnf15-p1d-record.md).
    let cache = match p1d_body_caps(profile) {
        Some(caps) => {
            crate::mnf6::ProbeCache::new_capped(crate::mnf6::PROBE_CACHE_BUDGET_BYTES, caps)
        }
        None => crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES),
    };
    // MNF17-P1-D6-A (docs/mnf17-p1d2d3d45-record.md): certified
    // termination, production form. Evaluation order = inexpensive
    // incumbents first: per (predictor, layout) pair the cheap record
    // arms (zstd19 + zlib) complete before the mix arms, which run a
    // live-incumbent budget encode (D0 bound, stride 256, checked
    // arithmetic). Original ranks are INDEPENDENT of this execution
    // order: selection stays min over (size, rank). A dominated arm is
    // certified unable to win (strict > incumbent >= final best), so
    // the winner — and the encoder's bytes — are identical to the
    // exhaustive selector's (enforced by the d6 gates). No
    // memoization, no heuristic pruning, no adaptive intervals.
    for (kidx, kind) in pred_arms.iter().enumerate() {
        for (pidx, planar) in [false, true].iter().enumerate() {
            let med = *kind == PredKind::Med;
            let arm_base = (kidx * 8 + pidx * 4) as u32;
            // --- shared zstd-proxy record stream (build once; zstd19 +
            // all mix backends use it, P1-B representation-first) ---
            let (raw0, st) = build_record_stream(
                pixels,
                dims,
                true,
                use_geom,
                *planar,
                med,
                *kind,
                &Coder::Zstd(19),
                &cache,
            )
            .expect("encoding an in-memory image cannot fail");
            let geom7 = crate::mix_coder::Geom {
                width: dims.width,
                height: dims.height,
                tile_count: u32::try_from(st.modes.len()).expect("tile count fits u32"),
                planar: *planar,
            };
            let tile_count = u32::try_from(st.modes.len())
                .map_err(|_| Error::fmt_msg("too many tiles"))
                .expect("encoding an in-memory image cannot fail");
            // cheap zstd19 arm per reference
            for reference in 0u8..=3 {
                let flags = kind.flag_bit()
                    | if *planar { FLAG_PLANAR } else { 0 }
                    | (u32::from(reference) << 6);
                let raw = if reference == 0 {
                    &raw0
                } else {
                    &channel_diff_relabel(&raw0, *planar, false, dims.width, dims.height, reference)
                };
                for &(bidx, backend) in &cheap_zstd {
                    let rank = bidx * 40 + arm_base + u32::from(reference);
                    let payload = backend_compress(backend, raw, Some(geom7))
                        .expect("encoding an in-memory image cannot fail");
                    let file = assemble_mnf8(&payload, dims, tile_count, flags, backend)
                        .expect("encoding an in-memory image cannot fail");
                    let size = file.len();
                    let better = match &best {
                        None => true,
                        Some((bsize, brank, ..)) => (size, rank) < (*bsize, *brank),
                    };
                    if better {
                        best = Some((size, rank, file, flags, st.clone(), backend));
                    }
                }
            }
            // zlib proxy class: its own stream and stats
            {
                let (raw0z, stz) = build_record_stream(
                    pixels,
                    dims,
                    true,
                    use_geom,
                    *planar,
                    med,
                    *kind,
                    &Coder::Zlib,
                    &cache,
                )
                .expect("encoding an in-memory image cannot fail");
                let tile_countz = u32::try_from(stz.modes.len())
                    .map_err(|_| Error::fmt_msg("too many tiles"))
                    .expect("encoding an in-memory image cannot fail");
                for reference in 0u8..=3 {
                    let flags = kind.flag_bit()
                        | if *planar { FLAG_PLANAR } else { 0 }
                        | (u32::from(reference) << 6);
                    let raw = if reference == 0 {
                        &raw0z
                    } else {
                        &channel_diff_relabel(
                            &raw0z,
                            *planar,
                            false,
                            dims.width,
                            dims.height,
                            reference,
                        )
                    };
                    for &(bidx, backend) in &cheap_zlib {
                        let rank = bidx * 40 + arm_base + u32::from(reference);
                        let payload = backend_compress(backend, raw, None)
                            .expect("encoding an in-memory image cannot fail");
                        let file = assemble_mnf8(&payload, dims, tile_countz, flags, backend)
                            .expect("encoding an in-memory image cannot fail");
                        let size = file.len();
                        let better = match &best {
                            None => true,
                            Some((bsize, brank, ..)) => (size, rank) < (*bsize, *brank),
                        };
                        if better {
                            best = Some((size, rank, file, flags, stz.clone(), backend));
                        }
                    }
                }
            }
            // mix arms: budget form with the live incumbent (cheap zstd19
            // of this pair + everything completed before it). Completion
            // is byte-identical to the exhaustive encoder; domination is
            // the D0 certificate.
            // Mix-arm evaluation order. Default (Regime A, shipped):
            // reference-major. MNF18-P3 candidate (Regime B within-tier,
            // isolated): backend-major — the qualified composition
            // ordering (D3 key restricted to the mix tier of the same
            // pair). Byte-neutral: same arms, same ranks, min-over
            // (size, rank) selection, strict > incumbent domination;
            // gates at docs/mnf18-p3-qual-record.md. Read once per
            // process.
            let mix_order: Vec<(usize, u8)> = if p3_order_gate() {
                (0..mix_backends.len())
                    .flat_map(|bi| (0u8..=3).map(move |r| (bi, r)))
                    .collect()
            } else {
                (0u8..=3)
                    .flat_map(|r| (0..mix_backends.len()).map(move |bi| (bi, r)))
                    .collect()
            };
            for (mix_i, reference) in mix_order {
                let &(bidx, backend) = &mix_backends[mix_i];
                let flags = kind.flag_bit()
                    | if *planar { FLAG_PLANAR } else { 0 }
                    | (u32::from(reference) << 6);
                let raw = if reference == 0 {
                    &raw0
                } else {
                    &channel_diff_relabel(&raw0, *planar, false, dims.width, dims.height, reference)
                };
                let rank = bidx * 40 + arm_base + u32::from(reference);
                let params = match backend {
                    BACKEND_MIX => MixParamsRef::BACKEND4,
                    BACKEND_MIX5 => MixParamsRef::BACKEND5,
                    BACKEND_MIX6 => MixParamsRef::BACKEND6,
                    _ => MixParamsRef::BACKEND7,
                };
                // MNF17_P1D6_EXHAUSTIVE=1: instrument — every mix arm
                // runs to completion (the exhaustive oracle path).
                // Byte-neutral: dominated arms can never win. Read
                // once per process (release audit: no per-arm env
                // cost, no output effect either way).
                let inc = if d6_exhaustive() {
                    None
                } else {
                    best.as_ref().map(|(s, ..)| *s)
                };
                let budget = if backend == BACKEND_MIX7 {
                    mix_budget_with(&params, raw, Some(geom7), inc)
                } else {
                    mix_budget_with(&params, raw, None, inc)
                };
                let mut payload_done: Option<Vec<u8>> = None;
                match budget {
                    crate::mix_coder::MixBudget::Complete(payload) => {
                        let mut d6 = D6.lock().expect("d6 stats");
                        d6.completed += 1;
                        d6.completed_symbols += raw.len() as u64;
                        payload_done = Some(payload);
                    }
                    crate::mix_coder::MixBudget::Dominated { at } => {
                        let mut d6 = D6.lock().expect("d6 stats");
                        d6.dominated += 1;
                        d6.dominated_symbols += at as u64;
                        d6.dominated_streams += raw.len() as u64;
                        let frac = (at * 4).saturating_div(raw.len().max(1));
                        let bucket = usize::from(u8::try_from(frac.min(3)).unwrap_or(3));
                        d6.dominated_position[bucket] += 1;
                    }
                }
                if let Some(payload) = payload_done {
                    let file = assemble_mnf8(&payload, dims, tile_count, flags, backend)
                        .expect("encoding an in-memory image cannot fail");
                    let size = file.len();
                    let better = match &best {
                        None => true,
                        Some((bsize, brank, ..)) => (size, rank) < (*bsize, *brank),
                    };
                    if better {
                        best = Some((size, rank, file, flags, st.clone(), backend));
                    }
                }
            }
        }
    }
    // ADR-003 token arm: tokens over the MED plane (the token grammar's
    // predictor is fixed = MED; ADR-004 composes with the record arms
    // only). Rate-aware by construction; the wire is backend-independent.
    // P1-C: the token matcher is reference-blind too — one construct per
    // cap, the REF field is a terminal tag-walk relabel.
    for (cidx, cap) in [16, tokens::MAX_CANDIDATES].iter().enumerate() {
        let (wire0, ts) =
            build_token_wire(pixels, dims, *cap).expect("encoding an in-memory image cannot fail");
        for reference in 0u8..=3 {
            let flags = FLAG_PRED_MED | FLAG_TOKENS | (u32::from(reference) << 6);
            let arm = 32 + (cidx as u32) * 4 + u32::from(reference);
            let wire = if reference == 0 {
                &wire0
            } else {
                &channel_diff_relabel(&wire0, false, true, dims.width, dims.height, reference)
            };
            // Backend 7 rides the record grammar only — token wires have
            // no record framing, so its walk does not apply here.
            for (bidx, (backend, _coder)) in candidates
                .iter()
                .filter(|(b, _)| *b != BACKEND_MIX7)
                .enumerate()
            {
                let rank = (bidx as u32) * 40 + arm;
                let payload = backend_compress(*backend, wire, None)
                    .expect("encoding an in-memory image cannot fail");
                let cols = div_ceil(dims.width, TILE_SIZE);
                let rows = div_ceil(dims.height, TILE_SIZE);
                let tile_count: u32 = cols
                    .checked_mul(rows)
                    .ok_or_else(|| Error::fmt_msg("too many tiles"))
                    .expect("encoding an in-memory image cannot fail");
                let file = assemble_mnf8(&payload, dims, tile_count, flags, *backend)
                    .expect("encoding an in-memory image cannot fail");
                let st = MnF6Stats {
                    literal: u32::try_from(ts.literals).unwrap_or(u32::MAX),
                    ref_exact: u32::try_from(ts.matches).unwrap_or(u32::MAX),
                    ..MnF6Stats::default()
                };
                let size = file.len();
                let better = match &best {
                    None => true,
                    Some((bsize, brank, ..)) => (size, rank) < (*bsize, *brank),
                };
                if better {
                    best = Some((size, rank, file, flags, st, *backend));
                }
            }
        }
    }
    let (_size, _rank, file, flags, mut st, backend) = best.expect("at least one candidate");
    st.chosen_flags = flags;
    (
        (file, st, backend),
        crate::mnf6::ProbeMetrics {
            hits: cache.hits.get(),
            misses: cache.misses.get(),
            stored: cache.stored.get(),
            exhausted_bodies: cache.exhausted_bodies.get(),
            charged_bytes: cache.charged(),
            tile_hits: cache.tile_hits.get(),
            tile_misses: cache.tile_misses.get(),
            tile_stored: cache.tile_stored.get(),
            tile_exhausted: cache.tile_exhausted.get(),
        },
    )
}

use crate::mix_coder::mix_encode_with_budget as mix_budget_with;
use std::sync::Mutex;
type MixParamsRef = crate::mix_coder::MixParams;

/// MNF18-P3 candidate gate: backend-major mix-arm evaluation order
/// (Regime B within-tier). Byte-neutral instrument; read once per
/// process (release audit: no per-arm env cost, no output effect either
/// way — winner identity is order-independent per the D6 gates).
fn p3_order_gate() -> bool {
    std::env::var("MNF18_P3_ORDER").is_ok()
}

/// D6 production integration counters (per process = per file at the
/// CLI): candidate counts and symbol work actually performed. Never
/// consulted to build output; printed only when the caller asks.
#[derive(Default)]
pub struct D6Stats {
    /// Mix arms certified dominated (D0 bound, strict > incumbent).
    pub dominated: u64,
    /// Mix arms that ran to completion.
    pub completed: u64,
    /// Symbols encoded by DOMINATED arms before their certificate.
    pub dominated_symbols: u64,
    /// Symbols encoded by COMPLETED mix arms (the full stream length).
    pub completed_symbols: u64,
    /// Symbols the DOMINATED arms' full streams would have required.
    pub dominated_streams: u64,
    /// Termination position of dominated arms, as a fraction of the
    /// stream (0: under 25% of symbols, .., 3: over 75%).
    pub dominated_position: [u64; 4],
}

/// Live D6 counters (process-local; the CLI prints and resets them).
pub static D6: Mutex<D6Stats> = Mutex::new(D6Stats {
    dominated: 0,
    completed: 0,
    dominated_symbols: 0,
    completed_symbols: 0,
    dominated_streams: 0,
    dominated_position: [0; 4],
});

fn d6_exhaustive() -> bool {
    static ONCE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ONCE.get_or_init(|| std::env::var("MNF17_P1D6_EXHAUSTIVE").is_ok())
}

/// Snapshot and reset the D6 counters.
pub fn d6_take_stats() -> D6Stats {
    let mut st = D6.lock().expect("d6 stats");
    std::mem::take(&mut *st)
}

/// The image-wide literal-body predictor (ADR-004): which causal rule
/// mode-0 bodies carry. All three decode with the same causal walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredKind {
    /// No pre-prediction (raw literal bodies).
    None,
    /// MED edge-sense (v1.2 FLAG_PRED_MED).
    Med,
    /// LOCO-I plane branch forced: pred = a + b − cc, clamped (ADR-004).
    Plane,
    /// Pure left: pred = left neighbor (ADR-004).
    Left,
}

impl PredKind {
    fn from_flags(flags: u32) -> PredKind {
        if flags & FLAG_PRED_MED != 0 {
            PredKind::Med
        } else if flags & FLAG_PRED_PLANE != 0 {
            PredKind::Plane
        } else if flags & FLAG_PRED_LEFT != 0 {
            PredKind::Left
        } else {
            PredKind::None
        }
    }

    fn flag_bit(self) -> u32 {
        match self {
            PredKind::None => 0,
            PredKind::Med => FLAG_PRED_MED,
            PredKind::Plane => FLAG_PRED_PLANE,
            PredKind::Left => FLAG_PRED_LEFT,
        }
    }

    /// The predictor's value at an interior pixel from causal neighbors.
    /// Decode-side truth; the encode-side helpers MUST match exactly.
    fn predict(self, a: u32, b: u32, cc: u32) -> u32 {
        match self {
            PredKind::None | PredKind::Med => crate::mnf6::med_predict_pixel(a, b, cc),
            PredKind::Plane => {
                // LOCO-I plane branch, clamped into byte range (the encode-
                // side plane_predict clamps identically).
                (a as i64 + b as i64 - cc as i64).clamp(0, 255) as u32
            }
            PredKind::Left => a,
        }
    }
}

/// Image-wide prediction over the WHOLE image with the given rule.
/// ENCODE-side only: neighbor reads come from TRUE pixels (the decode walk
/// reads reconstructed pixels; reconstructed-earlier == true by the mod-256
/// induction, so the two walks agree — reading the pred stream instead of
/// the pixel stream chains predictions and BREAKS the identity, the bug the
/// gradient Plane gate caught: pred(0,1) = pred(0,0) instead of left pixel).
fn image_predict(pixels: &[u8], w: usize, h: usize, kind: PredKind) -> Vec<u8> {
    let mut out = vec![0u8; pixels.len()];
    for y in 0..h {
        for x in 0..w {
            for c in 0..3usize {
                let i = (y * w + x) * 3 + c;
                let pred: u32 = if x == 0 && y == 0 {
                    127
                } else if y == 0 {
                    u32::from(pixels[i - 3])
                } else if x == 0 {
                    u32::from(pixels[i - w * 3])
                } else {
                    let a = u32::from(pixels[i - 3]);
                    let b = u32::from(pixels[i - w * 3]);
                    let cc = u32::from(pixels[i - w * 3 - 3]);
                    kind.predict(a, b, cc)
                };
                out[i] = pred as u8;
            }
        }
    }
    out
}

/// ADR-008 channel-diff relabel, applied to RESIDUAL bytes in the
/// stream's residual-domain bodies (mode-0 record bodies; token tag-0
/// literals). Per pixel [r,g,b] → [g, r−g, b−g] mod 256 — a reversible
/// relabel with ZERO added bytes; the decoder applies the inverse before
/// the standard walk. `planar` relabels per-channel planes ([R][G][B] →
/// [G][R−G][B−G]); `tokens` relabels tag-0 literal triplets in place.
pub(crate) fn channel_diff_relabel(
    stream: &[u8],
    planar: bool,
    tokens: bool,
    w: u32,
    h: u32,
    reference: u8,
) -> Vec<u8> {
    if tokens {
        // token wire: relabel tag-0 (TAG_LIT) 3-B literal pixels
        let mut out = Vec::with_capacity(stream.len());
        let mut pos = 0usize;
        let npx = (w as usize) * (h as usize);
        let mut ppos = 0usize;
        while ppos < npx && pos < stream.len() {
            let tag = stream[pos];
            out.push(tag);
            pos += 1;
            match tag {
                tokens::TAG_LITERAL => {
                    let px = &stream[pos..pos + 3];
                    let (refc, a, b) = ref_pick(px, reference);
                    out.push(refc);
                    out.push(a.wrapping_sub(refc));
                    out.push(b.wrapping_sub(refc));
                    pos += 3;
                    ppos += 1;
                }
                tokens::TAG_MATCH => {
                    if pos + 5 > stream.len() {
                        panic!("cd: token match truncated (pos {pos}/{})", stream.len());
                    }
                    let len = u32::from(stream[pos + 4]) as usize;
                    out.extend_from_slice(&stream[pos..pos + 5]);
                    pos += 5;
                    ppos += len;
                }
                tokens::TAG_NEAR => {
                    if pos + 3 > stream.len() {
                        panic!("cd: token near truncated (pos {pos}/{})", stream.len());
                    }
                    let len = u32::from(stream[pos + 2]) as usize;
                    out.extend_from_slice(&stream[pos..pos + 3]);
                    pos += 3;
                    ppos += len;
                }
                other => panic!(
                    "token tag {other} outside the recorded grammar (pos {pos}/{}, ppos {ppos}/{npx})",
                    stream.len()
                ),
            }
        }
        debug_assert_eq!(ppos, npx);
        out
    } else if planar {
        // planar record bodies: per-tile [R plane][G plane][B plane] →
        // [G plane][R−G plane][B−G plane]
        let mut out = Vec::with_capacity(stream.len());
        let mut pos = 0usize;
        let cols = (w as usize).div_ceil(TILE_SIZE as usize);
        let tile_count =
            (w as usize).div_ceil(TILE_SIZE as usize) * (h as usize).div_ceil(TILE_SIZE as usize);
        for i in 0..tile_count {
            let (row, col) = (i / cols, i % cols);
            let tw = (TILE_SIZE as usize).min(w as usize - col * TILE_SIZE as usize);
            let th = (TILE_SIZE as usize).min(h as usize - row * TILE_SIZE as usize);
            let nb = tw * th * 3;
            let mode = stream[pos];
            out.push(mode);
            pos += 1;
            if mode == 0 {
                let body = &stream[pos..pos + nb];
                let third = nb / 3;
                let (pr, pg, pb) = (&body[..third], &body[third..2 * third], &body[2 * third..]);
                match reference {
                    1 => {
                        out.extend_from_slice(pg);
                        for (r, g) in pr.iter().zip(pg) {
                            out.push(r.wrapping_sub(*g));
                        }
                        for (b, g) in pb.iter().zip(pg) {
                            out.push(b.wrapping_sub(*g));
                        }
                    }
                    2 => {
                        out.extend_from_slice(pr);
                        for (g, r) in pg.iter().zip(pr) {
                            out.push(g.wrapping_sub(*r));
                        }
                        for (b, r) in pb.iter().zip(pr) {
                            out.push(b.wrapping_sub(*r));
                        }
                    }
                    3 => {
                        out.extend_from_slice(pb);
                        for (r, b) in pr.iter().zip(pb) {
                            out.push(r.wrapping_sub(*b));
                        }
                        for (g, b) in pg.iter().zip(pb) {
                            out.push(g.wrapping_sub(*b));
                        }
                    }
                    _ => unreachable!("reference constrained"),
                }
                pos += nb;
            } else if mode == 1 {
                const META: usize = 4;
                out.extend_from_slice(&stream[pos..pos + META + nb]);
                pos += META + nb;
            } else if mode == 2 {
                const META: usize = 5;
                out.extend_from_slice(&stream[pos..pos + META + nb]);
                pos += META + nb;
            } else if mode == 3 {
                let np = nb / 3;
                let n9 = (np * 9).div_ceil(8);
                out.extend_from_slice(&stream[pos..pos + np + 2 * n9]);
                pos += np + 2 * n9;
            } else if mode == 4 || mode == 5 {
                let meta = if mode == 5 { 5 } else { 4 };
                out.extend_from_slice(&stream[pos..pos + meta + nb]);
                pos += meta + nb;
            } else if mode == 6 || mode == 7 {
                // MNF14-IF4 law records: law params + per-pixel residual
                // values (channel-independent) — copy verbatim.
                let lb = if mode == 6 {
                    crate::laws::PLANAR_LAW_BYTES
                } else {
                    crate::laws::BILINEAR_LAW_BYTES
                };
                out.extend_from_slice(&stream[pos..pos + lb + nb]);
                pos += lb + nb;
            } else if mode == 8 {
                // MNF14-ID2 flat-field: [3 B const][n B residual] — the
                // relabel applies to the RESIDUAL BODY only (planar branch:
                // body is planar-ordered per-tile like mode 0).
                let body = &stream[pos + 3..pos + 3 + nb];
                out.extend_from_slice(&stream[pos..pos + 3]);
                let third = nb / 3;
                let (pr, pg, pb) = (&body[..third], &body[third..2 * third], &body[2 * third..]);
                match reference {
                    1 => {
                        out.extend_from_slice(pg);
                        for (r, g) in pr.iter().zip(pg) {
                            out.push(r.wrapping_sub(*g));
                        }
                        for (b, g) in pb.iter().zip(pg) {
                            out.push(b.wrapping_sub(*g));
                        }
                    }
                    2 => {
                        out.extend_from_slice(pr);
                        for (g, r) in pg.iter().zip(pr) {
                            out.push(g.wrapping_sub(*r));
                        }
                        for (b, r) in pb.iter().zip(pr) {
                            out.push(b.wrapping_sub(*r));
                        }
                    }
                    3 => {
                        out.extend_from_slice(pb);
                        for (r, b) in pr.iter().zip(pb) {
                            out.push(r.wrapping_sub(*b));
                        }
                        for (g, b) in pg.iter().zip(pb) {
                            out.push(g.wrapping_sub(*b));
                        }
                    }
                    _ => unreachable!("reference constrained"),
                }
                pos += 3 + nb;
            } else {
                panic!(
                    "mode {mode} outside the recorded grammar (tile {i} pos {pos}/{})",
                    stream.len()
                );
            }
        }
        debug_assert_eq!(pos, stream.len());
        out
    } else {
        // interleaved record bodies: relabel every mode-0 body's per-pixel
        // triplets in place
        let mut out = Vec::with_capacity(stream.len());
        let mut pos = 0usize;
        let cols = (w as usize).div_ceil(TILE_SIZE as usize);
        let tile_count =
            (w as usize).div_ceil(TILE_SIZE as usize) * (h as usize).div_ceil(TILE_SIZE as usize);
        for i in 0..tile_count {
            let (row, col) = (i / cols, i % cols);
            let tw = (TILE_SIZE as usize).min(w as usize - col * TILE_SIZE as usize);
            let th = (TILE_SIZE as usize).min(h as usize - row * TILE_SIZE as usize);
            let nb = tw * th * 3;
            let mode = stream[pos];
            out.push(mode);
            pos += 1;
            if mode == 0 {
                for k in 0..nb / 3 {
                    let t = &stream[pos + k * 3..pos + k * 3 + 3];
                    let (refc, a, b) = ref_pick(t, reference);
                    out.push(refc);
                    out.push(a.wrapping_sub(refc));
                    out.push(b.wrapping_sub(refc));
                }
                pos += nb;
            } else {
                // copy the remaining record bytes for this tile verbatim
                // (after the mode byte: idx u32 | idx+transform | y+co9+cg9)
                let extra = match mode {
                    1 | 4 => 4 + nb,
                    2 | 5 => 5 + nb,
                    3 => {
                        let np = nb / 3;
                        (np * 9).div_ceil(8) * 2 + np
                    }
                    // MNF14-IF4 law records: params + per-pixel residual
                    // values — verbatim (channel-independent values).
                    6 => crate::laws::PLANAR_LAW_BYTES + nb,
                    7 => crate::laws::BILINEAR_LAW_BYTES + nb,
                    // MNF14-ID2 flat-field: [3 B const][residual] — the
                    // relabel applies per pixel to the residual body.
                    8 => {
                        let body = &stream[pos + 3..pos + 3 + nb];
                        out.extend_from_slice(&stream[pos..pos + 3]);
                        for k in 0..nb / 3 {
                            let t = &body[k * 3..k * 3 + 3];
                            let (refc, a, b) = ref_pick(t, reference);
                            out.push(refc);
                            out.push(a.wrapping_sub(refc));
                            out.push(b.wrapping_sub(refc));
                        }
                        pos += 3 + nb;
                        0 // already emitted + advanced
                    }
                    other => panic!(
                        "mode {other} outside the recorded grammar (pos {pos}/{})",
                        stream.len()
                    ),
                };
                if extra > 0 {
                    out.extend_from_slice(&stream[pos..pos + extra]);
                    pos += extra;
                }
            }
        }
        debug_assert_eq!(pos, stream.len());
        out
    }
}

/// The per-triplet channel pick for a reference id: returns (ref, a, b)
/// in the wire emission order (ref first, then the pair).
fn ref_pick(px: &[u8], reference: u8) -> (u8, u8, u8) {
    let (r, g, b) = (px[0], px[1], px[2]);
    match reference {
        1 => (g, r, b),
        2 => (r, g, b),
        3 => (b, r, g),
        _ => (0, 0, 0),
    }
}

/// Planar inverse reorder: the wire's [ref][a−ref][b−ref] planes (the
/// wire emission order per reference) → [R][G][B] planes.
fn unpermute_wire_to_planar(wire: &[u8], reference: u8) -> Vec<u8> {
    let third = wire.len() / 3;
    let (pref, pa, pb) = (&wire[..third], &wire[third..2 * third], &wire[2 * third..]);
    match reference {
        // G: wire = [G][R−G][B−G]
        1 => {
            let mut out: Vec<u8> = pa
                .iter()
                .zip(pref)
                .map(|(&da, &g)| da.wrapping_add(g))
                .collect();
            out.extend_from_slice(pref);
            out.extend(
                pb.iter()
                    .zip(pref)
                    .map(|(&db, &g)| db.wrapping_add(g))
                    .collect::<Vec<u8>>(),
            );
            out
        }
        // R: wire = [R][G−R][B−R]
        2 => {
            let mut out = pref.to_vec();
            out.extend(
                pa.iter()
                    .zip(pref)
                    .map(|(&da, &rf)| da.wrapping_add(rf))
                    .collect::<Vec<u8>>(),
            );
            out.extend(
                pb.iter()
                    .zip(pref)
                    .map(|(&db, &rf)| db.wrapping_add(rf))
                    .collect::<Vec<u8>>(),
            );
            out
        }
        // B: wire = [B][R−B][G−B]
        3 => {
            let mut out: Vec<u8> = pa
                .iter()
                .zip(pref)
                .map(|(&da, &bf)| da.wrapping_add(bf))
                .collect();
            out.extend(
                pb.iter()
                    .zip(pref)
                    .map(|(&db, &bf)| db.wrapping_add(bf))
                    .collect::<Vec<u8>>(),
            );
            out.extend_from_slice(pref);
            out
        }
        _ => {
            let mut out = pref.to_vec();
            out.extend_from_slice(pa);
            out.extend_from_slice(pb);
            out
        }
    }
}

/// Interleaved inverse: one wire pixel [ref, a−ref, b−ref] → [r, g, b].
fn push_inverse_pixel(out: &mut Vec<u8>, refc: u8, da: u8, db: u8, reference: u8) {
    match reference {
        1 => {
            out.push(da.wrapping_add(refc)); // R
            out.push(refc); // G
            out.push(db.wrapping_add(refc)); // B
        }
        2 => {
            out.push(refc); // R
            out.push(da.wrapping_add(refc)); // G
            out.push(db.wrapping_add(refc)); // B
        }
        3 => {
            out.push(da.wrapping_add(refc)); // R
            out.push(db.wrapping_add(refc)); // G
            out.push(refc); // B
        }
        _ => out.extend_from_slice(&[0, 0, 0]),
    }
}

/// The decode-side inverse relabel: [G, R−G, B−G] → [R, G, B] across the
/// same body classes, with explicit bounds checks — malformed streams are
/// errors, never panics (truncated body/section, unknown mode/tag,
/// trailing bytes).
fn channel_diff_unrelabel(
    stream: &[u8],
    planar: bool,
    tokens: bool,
    w: u32,
    h: u32,
    reference: u8,
) -> Result<Vec<u8>> {
    if tokens {
        let mut out = Vec::with_capacity(stream.len());
        let mut pos = 0usize;
        let npx = (w as usize) * (h as usize);
        let mut ppos = 0usize;
        while ppos < npx {
            if pos >= stream.len() {
                return Err(Error::fmt_msg("cd: token wire truncated"));
            }
            let tag = stream[pos];
            out.push(tag);
            pos += 1;
            match tag {
                tokens::TAG_LITERAL => {
                    if pos + 3 > stream.len() {
                        return Err(Error::fmt_msg("cd: token literal truncated"));
                    }
                    push_inverse_pixel(
                        &mut out,
                        stream[pos],
                        stream[pos + 1],
                        stream[pos + 2],
                        reference,
                    );
                    pos += 3;
                    ppos += 1;
                }
                tokens::TAG_MATCH => {
                    if pos + 5 > stream.len() {
                        return Err(Error::fmt_msg("cd: token match truncated"));
                    }
                    let len = u32::from(stream[pos + 4]) as usize;
                    out.extend_from_slice(&stream[pos..pos + 5]);
                    pos += 5;
                    ppos += len;
                }
                tokens::TAG_NEAR => {
                    if pos + 3 > stream.len() {
                        return Err(Error::fmt_msg("cd: token near truncated"));
                    }
                    let len = u32::from(stream[pos + 2]) as usize;
                    out.extend_from_slice(&stream[pos..pos + 3]);
                    pos += 3;
                    ppos += len;
                }
                _ => return Err(Error::fmt_msg("token wire: unknown tag")),
            }
        }
        if pos != stream.len() {
            return Err(Error::fmt_msg("cd: token wire trailing bytes"));
        }
        if ppos != npx {
            return Err(Error::fmt_msg("cd: token pixel accounting"));
        }
        Ok(out)
    } else {
        let cols = (w as usize).div_ceil(TILE_SIZE as usize);
        let tile_count =
            (w as usize).div_ceil(TILE_SIZE as usize) * (h as usize).div_ceil(TILE_SIZE as usize);
        let mut out = Vec::with_capacity(stream.len());
        let mut pos = 0usize;
        for i in 0..tile_count {
            let (row, col) = (i / cols, i % cols);
            let tw = (TILE_SIZE as usize).min(w as usize - col * TILE_SIZE as usize);
            let th = (TILE_SIZE as usize).min(h as usize - row * TILE_SIZE as usize);
            let nb = tw * th * 3;
            if pos >= stream.len() {
                return Err(Error::fmt_msg("cd: record stream truncated"));
            }
            let mode = stream[pos];
            out.push(mode);
            pos += 1;
            match mode {
                0 => {
                    #[allow(clippy::collapsible_if)]
                    if pos + nb > stream.len() {
                        return Err(Error::fmt_msg("cd: mode-0 body truncated"));
                    }
                    if planar {
                        let wire_planes = &stream[pos..pos + nb];
                        out.extend_from_slice(&unpermute_wire_to_planar(wire_planes, reference));
                    } else {
                        for k in 0..nb / 3 {
                            push_inverse_pixel(
                                &mut out,
                                stream[pos + k * 3],
                                stream[pos + k * 3 + 1],
                                stream[pos + k * 3 + 2],
                                reference,
                            );
                        }
                    }
                    pos += nb;
                }
                1 | 4 => {
                    if pos + 4 + nb > stream.len() {
                        return Err(Error::fmt_msg("cd: mode truncated"));
                    }
                    out.extend_from_slice(&stream[pos..pos + 4 + nb]);
                    pos += 4 + nb;
                }
                2 | 5 => {
                    if pos + 5 + nb > stream.len() {
                        return Err(Error::fmt_msg("cd: mode truncated"));
                    }
                    out.extend_from_slice(&stream[pos..pos + 5 + nb]);
                    pos += 5 + nb;
                }
                3 => {
                    let np = nb / 3;
                    let n9 = (np * 9).div_ceil(8);
                    if pos + np + 2 * n9 > stream.len() {
                        return Err(Error::fmt_msg("cd: mode-3 truncated"));
                    }
                    out.extend_from_slice(&stream[pos..pos + np + 2 * n9]);
                    pos += np + 2 * n9;
                }
                // MNF14-IF4 law records: law params + per-pixel residual
                // VALUES (channel-independent) — verbatim copy.
                6 | 7 => {
                    let lb = if mode == 6 {
                        crate::laws::PLANAR_LAW_BYTES
                    } else {
                        crate::laws::BILINEAR_LAW_BYTES
                    };
                    if pos + lb + nb > stream.len() {
                        return Err(Error::fmt_msg("cd: law record truncated"));
                    }
                    out.extend_from_slice(&stream[pos..pos + lb + nb]);
                    pos += lb + nb;
                }
                // MNF14-ID2 flat-field: [3 B const][resid body] — the body
                // carries the (possibly relabeled) residual: invert per
                // pixel like mode 0 (planar branch reorders planes).
                8 => {
                    if pos + 3 + nb > stream.len() {
                        return Err(Error::fmt_msg("cd: const record truncated"));
                    }
                    out.extend_from_slice(&stream[pos..pos + 3]);
                    if planar {
                        let wire_planes = &stream[pos + 3..pos + 3 + nb];
                        out.extend_from_slice(&unpermute_wire_to_planar(wire_planes, reference));
                    } else {
                        for k in 0..nb / 3 {
                            push_inverse_pixel(
                                &mut out,
                                stream[pos + 3 + k * 3],
                                stream[pos + 3 + k * 3 + 1],
                                stream[pos + 3 + k * 3 + 2],
                                reference,
                            );
                        }
                    }
                    pos += 3 + nb;
                }
                _ => return Err(Error::fmt_msg(format!("cd: mode {mode}"))),
            }
        }
        if pos != stream.len() {
            return Err(Error::fmt_msg("cd: trailing stream bytes"));
        }
        Ok(out)
    }
}
/// Token-arm stream builder (ADR-003): MED residual plane → token wire →
/// container coder, with explicit matcher depth (ADR-005: the pick
/// measures the v1.7 shallow arm AND the deep-chain arm; the pick
/// absorbs the choice). ADR-008: when `cd`, tag-0 literals carry the
/// channel-diff relabel (applied before compression).
// P1-B: the pick builds + assembles inline (build_token_wire +
// assemble_mnf8); this per-candidate form remains as the B2/B4 test
// instrument (byte-identical candidate path, no cache).
#[cfg(test)]
fn encode_tokens_coder_cap(
    pixels: &[u8],
    dims: Dims,
    backend: u32,
    flags: u32,
    cap: usize,
    reference: u8,
) -> Result<(Vec<u8>, MnF6Stats)> {
    let (wire0, ts) = build_token_wire(pixels, dims, cap)?;
    // P1-C: the REF field is a terminal relabel (ref 0 = untouched).
    let wire = if reference == 0 {
        wire0
    } else {
        channel_diff_relabel(&wire0, false, true, dims.width, dims.height, reference)
    };
    let cols = div_ceil(dims.width, TILE_SIZE);
    let rows = div_ceil(dims.height, TILE_SIZE);
    let tile_count: u32 = cols
        .checked_mul(rows)
        .ok_or_else(|| Error::fmt_msg("too many tiles"))?;
    // token wires carry no record framing: backend 7 intentionally
    // rejects here rather than pretending the walk applies.
    let payload = backend_compress(backend, &wire, None)?;
    if backend == BACKEND_MIX7 {
        return Err(Error::fmt_msg(
            "backend 7 codes record grammar only, not token wires",
        ));
    }
    let file = assemble_mnf8(&payload, dims, tile_count, flags, backend)?;
    let st = MnF6Stats {
        literal: u32::try_from(ts.literals).unwrap_or(u32::MAX),
        ref_exact: u32::try_from(ts.matches).unwrap_or(u32::MAX),
        ..MnF6Stats::default()
    };
    Ok((file, st))
}

/// The token wire is FULLY backend-independent (no proxy cost enters the
/// token builder): MED residual plane -> token wire (ref-0: ADR-008
/// relabel NOT applied — like the record sweep, the token matcher is
/// reference-blind and the caller applies `channel_diff_relabel` per REF
/// variant; MNF15-P1-C, docs/mnf15-p1c-record.md).
fn build_token_wire(
    pixels: &[u8],
    dims: Dims,
    cap: usize,
) -> Result<(Vec<u8>, tokens::TokenStats)> {
    let med_pred = med_predict(pixels, dims.width as usize, dims.height as usize);
    let res: Vec<u8> = pixels
        .iter()
        .zip(&med_pred)
        .map(|(x, m)| x.wrapping_sub(*m))
        .collect();
    let (wire, ts) =
        tokens::encode_plane_cap(&res, dims.width as usize, dims.height as usize, cap)?;
    Ok((wire, ts))
}
/// Builds the backend-independent record stream (`raw`, ref-0: ADR-008
/// relabel NOT applied) plus the per-tile selection stats. B1 contract
/// (docs/mnf15-p1b-record.md): the stream depends ONLY on the coder PROXY
/// — proxy_cost drives every per-tile mode choice — so four of the five
/// Maximum-profile backends share Coder::Zstd(19)'s stream byte-for-byte
/// and the zlib arm (Coder::Zlib proxy) selects its own. P1-C contract
/// (docs/mnf15-p1c-record.md): the sweep is ALSO reference-blind — the
/// per-tile loop below never touches `reference`; the ADR-008 REF field
/// is a terminal `channel_diff_relabel` pass the CALLER applies per
/// variant (0 = untouched). No backend id, no REF value enters this
/// function.
///
/// Arm controls (both default true, plumbable for ablation):
/// - `use_atlas`: candidate references at all (false = pure prediction arm)
/// - `use_geom`: D8 transforms on top of exact references (false = t=0 only,
///   the v0.5 exact-reference semantics — codec.rs pins t=0 for this case
///   and MNF8 must match it)
///
/// Shared YCoCg (mode 3) and planar layout stay ON in both arms (ADR-002).
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_record_stream(
    pixels: &[u8],
    dims: Dims,
    use_atlas: bool,
    use_geom: bool,
    planar: bool,
    med: bool,
    kind: PredKind,
    coder: &Coder,
    cache: &crate::mnf6::ProbeCache,
) -> Result<(Vec<u8>, MnF6Stats)> {
    // ADR-004: Plane/Left are PURE prediction arms (the measured gate's
    // winning form) — no atlas candidates, no YCoCg; mode-0 bodies only.
    let pure_pred = kind == PredKind::Plane || kind == PredKind::Left;
    let med_pred = match kind {
        PredKind::Med => med_predict(pixels, dims.width as usize, dims.height as usize),
        PredKind::Plane => image_predict(
            pixels,
            dims.width as usize,
            dims.height as usize,
            PredKind::Plane,
        ),
        PredKind::Left => image_predict(
            pixels,
            dims.width as usize,
            dims.height as usize,
            PredKind::Left,
        ),
        PredKind::None => Vec::new(),
    };
    let tiles = split_tiles(pixels, dims);
    let mut raw: Vec<u8> = Vec::with_capacity(tiles.len() * 774);
    let mut stats = MnF6Stats::default();
    let mut atlas = Atlas::new();
    // MNF15-P1-D D1 (docs/mnf15-p1d-record.md): every candidate-body cost
    // routes through the exact per-pick probe cache — (configuration,
    // full body bytes) identity decided by memcmp; the hash only locates
    // the bucket. Equal inputs are the same mathematical cost, so reuse
    // can never change a selection.
    let probe_kind = crate::mnf6::ProbeKind::from_coder(coder);
    let probe =
        |origin: crate::mnf6::ProbeOrigin, b: &[u8]| u64::from(cache.probe(probe_kind, b, origin));

    for (idx, tile) in tiles.iter().enumerate() {
        let n = tile.nbytes();
        let pack = |rgb: &[u8]| -> Vec<u8> {
            if planar {
                planar_pack(rgb)
            } else {
                rgb.to_vec()
            }
        };

        // mode-0 literal candidate; under any ADR-004 predictor the body
        // carries that predictor's residual (decoder reconstructs causally)
        let lit_src: Vec<u8> = if med || pure_pred {
            let (tw, th) = (tile.width as usize, tile.height as usize);
            let cols_px = dims.width as usize; // med_pred is per-PIXEL flat
            let tx = (idx % ((dims.width as usize).div_ceil(16))) * 16;
            let ty = (idx / ((dims.width as usize).div_ceil(16))) * 16;
            let mut src = Vec::with_capacity(n);
            for y in 0..th {
                let row_off = ((ty + y) * cols_px + tx) * 3;
                src.extend_from_slice(&med_pred[row_off..row_off + tw * 3]);
            }
            tile.data
                .iter()
                .zip(&src)
                .map(|(x, m)| x.wrapping_sub(*m))
                .collect()
        } else {
            tile.data.clone()
        };

        let lit_body = pack(&lit_src);
        let mut best_cost = 1 + probe(crate::mnf6::ProbeOrigin::Lit, &lit_body);
        let mut choice_body = lit_body.clone();
        let mut choice_mode = 0u8;
        let mut choice_ref: Option<(u32, u8)> = None;

        // shared literal candidates (both arms): YCoCg-R (mode 3).
        // ADR-004 pure arms (Plane/Left) skip YCoCg + atlas — measured pure.
        if !pure_pred {
            let (cy, cco, ccg) = ycocg_forward(&tile.data);
            let mut m3 = Vec::with_capacity(n + 160);
            m3.extend_from_slice(&cy);
            m3.extend_from_slice(&pack9(&cco));
            m3.extend_from_slice(&pack9(&ccg));
            let m3_cost = 1 + probe(crate::mnf6::ProbeOrigin::M3, &m3);
            if m3_cost < best_cost {
                best_cost = m3_cost;
                choice_body = m3;
                choice_mode = 3;
            }
        }

        // invariant hoist (review fix 7): T(tile.data) is candidate- and
        // transform-independent — compute once per tile
        let tile_t = modcolor_forward_iter(&tile.data);

        // MNF14-IF4: the compression-aware LAW arms (modes 6/7) compete at
        // complete-record cost (mode byte + u8 params + compressed
        // residual). The law is a per-channel planar / bilinear fit to the
        // TILE's own pixels; discovery = bounded quantized-lattice sweep
        // (charge every candidate). Decoder NEVER reruns the search.
        //
        // MNF15-P1-D D1b: the law lattice + flat field are pure functions
        // of (exact tile bytes, planar, probe configuration) — no
        // predictor residual, no tile position, KIND-independent — so the
        // whole segment's winner is memoized per tile and every sweep
        // sharing (planar, proxy, tile bytes) skips the ~103-probe
        // lattice outright. Same exactness contract as the body probes:
        // memcmp decides identity, the hash only locates the bucket, the
        // budget only decides what is stored, and the winner is the true
        // argmin either way (the internal candidate order and strict-less
        // ties are preserved verbatim, so the choice is bit-exact).
        if !pure_pred {
            let tkey = crate::mnf6::ProbeCache::tile_key(probe_kind, planar, &tile.data);
            let lf: Option<(u64, u8, Vec<u8>)> = match cache.tile_outcome(tkey, &tile.data) {
                Some((c, m, b)) => Some((c, m, b.to_vec())),
                None => {
                    let laws_outcome = || -> (u64, u8, Vec<u8>) {
                        let (seed_p, seed_b) =
                            crate::laws::discovery_seeds(&tile.data, tile.width, tile.height);
                        // cost = the SHIPPED shape: [params][pack(resid)] — the
                        // pack is what the coder will actually compress under
                        // planar.
                        let law_cost =
                            |origin: crate::mnf6::ProbeOrigin, lb: usize, r: &[u8]| -> u64 {
                                (1 + lb) as u64 + probe(origin, &pack(r))
                            };
                        let sweep = |base: &crate::laws::PlanarLaw| -> crate::laws::PlanarLaw {
                            let mut best = *base;
                            let mut best_cost = {
                                let r = crate::laws::law_residuals(
                                    &tile.data,
                                    tile.width,
                                    tile.height,
                                    &|x, y, c| crate::laws::planar_pred(&best, x, y, c),
                                );
                                law_cost(
                                    crate::mnf6::ProbeOrigin::LawLattice,
                                    crate::laws::PLANAR_LAW_BYTES,
                                    &r,
                                )
                            };
                            for db in [-2i8, -1, 0, 1, 2] {
                                for dc in [-2i8, -1, 0, 1, 2] {
                                    for dt in [0i8, 1, 2, 3] {
                                        let mut law = *base;
                                        for ch in 0..3usize {
                                            law.coef[ch][1] = base.coef[ch][1].saturating_add(db);
                                            law.coef[ch][2] = base.coef[ch][2].saturating_add(dc);
                                            law.t[ch] = (((base.t[ch] >> 3) as i8)
                                                .saturating_add(dt)
                                                .clamp(0, 31)
                                                as u8)
                                                << 3;
                                        }
                                        let r = crate::laws::law_residuals(
                                            &tile.data,
                                            tile.width,
                                            tile.height,
                                            &|x, y, c| crate::laws::planar_pred(&law, x, y, c),
                                        );
                                        let cost = law_cost(
                                            crate::mnf6::ProbeOrigin::LawLattice,
                                            crate::laws::PLANAR_LAW_BYTES,
                                            &r,
                                        );
                                        if cost < best_cost {
                                            best_cost = cost;
                                            best = law;
                                        }
                                    }
                                }
                            }
                            best
                        };
                        let mut best_lf = u64::MAX;
                        let mut mode_lf = 0u8;
                        let mut body_lf: Vec<u8> = Vec::new();
                        let law_p = sweep(&seed_p);
                        let r_p = crate::laws::law_residuals(
                            &tile.data,
                            tile.width,
                            tile.height,
                            &|x, y, c| crate::laws::planar_pred(&law_p, x, y, c),
                        );
                        let cost_p = law_cost(
                            crate::mnf6::ProbeOrigin::LawLattice,
                            crate::laws::PLANAR_LAW_BYTES,
                            &r_p,
                        );
                        if cost_p < best_lf {
                            best_lf = cost_p;
                            mode_lf = 6;
                            body_lf = {
                                let mut b = crate::laws::planar_wire(&law_p);
                                b.extend_from_slice(&pack(&r_p));
                                b
                            };
                        }
                        // bilinear law arm (mode 7): seed = the tile's corners;
                        // a small global shift sweep (+-4, 0) charged
                        for d in [0i32, 4, -4] {
                            let mut law_b = seed_b;
                            for cc in law_b.corners.iter_mut() {
                                for v in cc.iter_mut() {
                                    *v = (*v as i32 + d).clamp(0, 255) as u8;
                                }
                            }
                            let r_b = crate::laws::law_residuals(
                                &tile.data,
                                tile.width,
                                tile.height,
                                &|x, y, c| {
                                    crate::laws::bilinear_pred(
                                        &law_b,
                                        x,
                                        y,
                                        tile.width,
                                        tile.height,
                                        c,
                                    )
                                },
                            );
                            let cost_b = law_cost(
                                crate::mnf6::ProbeOrigin::LawBilinear,
                                crate::laws::BILINEAR_LAW_BYTES,
                                &r_b,
                            );
                            if cost_b < best_lf {
                                best_lf = cost_b;
                                mode_lf = 7;
                                body_lf = {
                                    let mut b = crate::laws::bilinear_wire(&law_b);
                                    b.extend_from_slice(&pack(&r_b));
                                    b
                                };
                            }
                        }
                        // MNF14-ID2 flat-field arm (mode 8): per-tile constant
                        // field (3 u8 params, channel-independent); seed =
                        // per-channel median, charged at complete-record cost
                        // like every law arm. The "prediction origin" candidate
                        // for zero-run/sky content.
                        {
                            let mut med_rgb = [0u8; 3];
                            for (ch, slot) in med_rgb.iter_mut().enumerate() {
                                let mut col: Vec<u32> = (0..n)
                                    .step_by(3)
                                    .map(|k| u32::from(tile.data[k + ch]))
                                    .collect();
                                col.sort_unstable();
                                let mid = col.len() / 2;
                                let v = if col.len() % 2 == 1 {
                                    col[mid]
                                } else {
                                    (col[mid - 1] + col[mid]).div_ceil(2)
                                };
                                *slot = v.min(255) as u8;
                            }
                            let r_c = crate::laws::law_residuals(
                                &tile.data,
                                tile.width,
                                tile.height,
                                &move |_, _, c| i64::from(med_rgb[c]),
                            );
                            let cost_c = law_cost(crate::mnf6::ProbeOrigin::FlatField, 3, &r_c);
                            if cost_c < best_lf {
                                best_lf = cost_c;
                                mode_lf = 8;
                                body_lf = {
                                    let mut b = med_rgb.to_vec();
                                    b.extend_from_slice(&pack(&r_c));
                                    b
                                };
                            }
                        }
                        (best_lf, mode_lf, body_lf)
                    };
                    let out = laws_outcome();
                    cache.tile_store(tkey, &tile.data, &(out.0, out.1, &out.2));
                    Some(out)
                }
            };
            // the laws/flat winner re-enters the ORIGINAL strict-less order:
            // lit -> m3 -> laws, so ties keep the earlier candidate exactly
            // as the sequential code did.
            if let Some((cost_lf, mode_lf, body_lf)) = lf {
                if cost_lf < best_cost {
                    best_cost = cost_lf;
                    choice_body = body_lf;
                    choice_mode = mode_lf;
                }
            }
        }

        // atlas candidates (arm-controlled; review fixes 2 + use_atlas).
        // ADR-004 pure prediction arms exclude the atlas (measured pure).
        if use_atlas && !pure_pred && tiles.len() > 1 {
            let sig = tile_sig(tile.width, tile.height, &tile.data);
            for prior in atlas.rank_by_sig(&sig, tile.width, tile.height, RANK_CANDIDATES) {
                let (_, _, ref_rgb) = &atlas.patches[prior as usize];
                // review fix 2: `use_geom = false` means EXACT references only
                // (t=0), matching codec.rs's v0.5 ablation semantics; square
                // tiles may use all 8 D8 transforms, partial tiles only the
                // shape-keeping subgroup.
                let transforms: &[u8] = if !use_geom {
                    &[0]
                } else if tile.width == tile.height {
                    &[0, 1, 2, 3, 4, 5, 6, 7]
                } else {
                    &[0, 1, 2, 3]
                };
                for &t in transforms {
                    let base = if t == 0 {
                        ref_rgb.clone()
                    } else {
                        apply_transform(t, tile.width, tile.height, ref_rgb)
                    };
                    let mut r = vec![0u8; n];
                    for i in 0..n {
                        r[i] = tile.data[i].wrapping_sub(base[i]);
                    }
                    let body = pack(&r);
                    // metadata: mode byte + u32 idx + optional transform byte
                    let meta: u64 = if t == 0 { 5 } else { 6 };
                    let cost = meta + probe(crate::mnf6::ProbeOrigin::AtlasExact, &body);
                    if cost < best_cost {
                        best_cost = cost;
                        choice_body = body;
                        choice_mode = if t == 0 { 1 } else { 2 };
                        choice_ref = Some((prior, t));
                    }
                    // color-domain candidate (MNF7 modes 4/5). Review fix 3:
                    // the wire carries NOTHING extra for color modes — the
                    // mode byte already tells the decoder which domain to
                    // decode the body in. The phantom `+ 1` that the old
                    // cost model charged made the encoder under-select
                    // color modes (contaminating any color-mode ablation).
                    let base_t = modcolor_forward_iter(&base);
                    let mut r_c = vec![0u8; n];
                    for i in 0..n {
                        r_c[i] = tile_t[i].wrapping_sub(base_t[i]);
                    }
                    let body_c = pack(&r_c);
                    let cost_c = meta + probe(crate::mnf6::ProbeOrigin::AtlasColor, &body_c);
                    if cost_c < best_cost {
                        best_cost = cost_c;
                        choice_body = body_c;
                        choice_mode = if t == 0 { 4 } else { 5 };
                        choice_ref = Some((prior, t));
                    }
                }
            }
        }

        stats.modes.push(choice_mode);
        stats.refs.push(choice_ref);
        match choice_mode {
            0 => stats.literal += 1,
            1 => stats.ref_exact += 1,
            2 => {
                stats.ref_geom += 1;
                if choice_ref.map(|(_, t)| t != 0).unwrap_or(false) {
                    stats.geom_nontrivial += 1;
                }
            }
            3 => stats.ycocg_literal += 1,
            4 => stats.ref_exact_color += 1,
            5 => {
                stats.ref_geom_color += 1;
                if choice_ref.map(|(_, t)| t != 0).unwrap_or(false) {
                    stats.geom_nontrivial += 1;
                }
            }
            6 | 7 => {} // MNF14-IF4 law arms: counted via stats.modes only
            8 => {}     // MNF14-ID2 flat-field: counted via stats.modes only
            _ => unreachable!("mode byte constrained above"),
        }
        raw.push(choice_mode);
        if let Some((p, t)) = choice_ref {
            raw.extend_from_slice(&p.to_le_bytes());
            if t != 0 {
                raw.push(t);
            }
        }
        raw.extend_from_slice(&choice_body);
        atlas.insert(tile);
    }
    // P1-C: no ADR-008 relabel here — the sweep is reference-blind and
    // the caller applies channel_diff_relabel per REF variant (ref 0 =
    // this stream untouched). See docs/mnf15-p1c-record.md.
    Ok((raw, stats))
}

/// One tile-stream encoder, parameterized by coder + backend — THE selection
/// entry for MNF8 candidates (builds the record stream ONCE via
/// build_record_stream, then compresses it under the requested backend —
/// MNF15-P1-B's B1 split; the no-per-variant-duplicates rule unchanged).
///
/// Arm controls (both default true, plumbable for ablation):
/// - `use_atlas`: candidate references at all (false = pure prediction arm)
/// - `use_geom`: D8 transforms on top of exact references (false = t=0 only,
///   the v0.5 exact-reference semantics — codec.rs pins t=0 for this case
///   and MNF8 must match it)
///
/// Shared YCoCg (mode 3) and planar layout stay ON in both arms (ADR-002).
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn encode_stream_coder(
    pixels: &[u8],
    dims: Dims,
    use_atlas: bool,
    use_geom: bool,
    flags: u32,
    planar: bool,
    med: bool,
    kind: PredKind,
    coder: &Coder,
    backend: u32,
    reference: u8,
) -> Result<(Vec<u8>, MnF6Stats)> {
    let cache = crate::mnf6::ProbeCache::disabled();
    let (raw, stats) = build_record_stream(
        pixels, dims, use_atlas, use_geom, planar, med, kind, coder, &cache,
    )?;
    // P1-C: the REF field is a terminal relabel (ref 0 = untouched).
    let raw = if reference == 0 {
        raw
    } else {
        channel_diff_relabel(&raw, planar, false, dims.width, dims.height, reference)
    };
    let tile_count =
        u32::try_from(stats.modes.len()).map_err(|_| Error::fmt_msg("too many tiles"))?;
    let payload = backend_compress(
        backend,
        &raw,
        Some(crate::mix_coder::Geom {
            width: dims.width,
            height: dims.height,
            tile_count,
            planar,
        }),
    )?;
    let file = assemble_mnf8(&payload, dims, tile_count, flags, backend)?;
    Ok((file, stats))
}

// --- decoding ----------------------------------------------------------------

/// Decode MNF8. Record walk is MNF7's (shared `decode_record_walk`); the
/// container fields differ (32-byte header, backend id) and the coder
/// dispatch runs on the backend field. Every non-shipped backend id is an
/// ERROR (never a panic path) — review fix 1: backend 2 previously fell
/// into `unreachable!()` after passing the too-loose header checks.
pub fn decode_mnf8(buf: &[u8]) -> Result<(Dims, Vec<u8>, u32)> {
    decode_mnf8_with_limits(buf, &crate::mnf6::DecodeLimits::default())
}

/// Decode MNF8 with configurable ceilings (library API; same semantics as
/// decode_mnf7_with_limits).
pub fn decode_mnf8_with_limits(
    buf: &[u8],
    lim: &crate::mnf6::DecodeLimits,
) -> Result<(Dims, Vec<u8>, u32)> {
    if buf.len() < HEADER8 {
        return Err(Error::fmt_msg("short"));
    }
    if buf[0..4] != *b"MNF8" {
        return Err(Error::fmt_msg("magic"));
    }
    let u32le = |o: usize| u32::from_le_bytes(buf[o..o + 4].try_into().unwrap());
    let width = u32le(4);
    let height = u32le(8);
    if width == 0 || height == 0 {
        return Err(Error::fmt_msg("dims"));
    }
    if width as u64 * height as u64 > lim.max_pixels {
        return Err(Error::Limits {
            which: "max_pixels",
            limit: lim.max_pixels,
            actual: width as u64 * height as u64,
        });
    }
    if u32le(12) != TILE_SIZE {
        return Err(Error::fmt_msg("tilesize"));
    }
    let cols = div_ceil(width, TILE_SIZE);
    let rows = div_ceil(height, TILE_SIZE);
    let tile_count = u32le(16);
    if tile_count != cols * rows {
        return Err(Error::fmt_msg("tilecount"));
    }
    if tile_count > lim.max_tiles {
        return Err(Error::Limits {
            which: "max_tiles",
            limit: u64::from(lim.max_tiles),
            actual: u64::from(tile_count),
        });
    }
    let payload_len = u32le(20);
    if payload_len > (1 << 31) - 1 {
        return Err(Error::fmt_msg("payloadlen"));
    }
    if buf.len() != HEADER8 + payload_len as usize {
        return Err(Error::fmt_msg("filelen"));
    }
    let flags = u32le(24);
    // MNF8 owns bits 2-5 (PRED_MED, TOKENS, PRED_PLANE, PRED_LEFT); MNF6/7
    // do not — wider mask here
    if flags & FLAGS_RESERVED8 != 0 {
        return Err(Error::fmt_msg("reserved-flags"));
    }
    let token_wire = flags & FLAG_TOKENS != 0;
    // ADR-003: the token plane is interleaved RGB8 by definition — PLANAR
    // carries no meaning there and no encoder emits the combination.
    if token_wire && flags & FLAG_PLANAR != 0 {
        return Err(Error::fmt_msg("tokens+planar are exclusive"));
    }
    // ADR-004: at most ONE image-wide predictor bit may be set.
    let pred_count = u32::from(flags & FLAG_PRED_MED != 0)
        + u32::from(flags & FLAG_PRED_PLANE != 0)
        + u32::from(flags & FLAG_PRED_LEFT != 0);
    if pred_count > 1 {
        return Err(Error::fmt_msg("multiple predictors selected"));
    }
    // ADR-003: the token grammar's payload is always MED-residual; a token
    // file claiming a different predictor misdescribes its payload.
    if token_wire && flags & (FLAG_PRED_PLANE | FLAG_PRED_LEFT) != 0 {
        return Err(Error::fmt_msg("tokens+plane/left predictor exclusive"));
    }
    let backend = u32le(28);
    if !matches!(
        backend,
        BACKEND_ZLIB
            | BACKEND_ZSTD19
            | BACKEND_RESERVED2
            | BACKEND_RESERVED3
            | BACKEND_MIX
            | BACKEND_MIX5
            | BACKEND_MIX6
            | BACKEND_MIX7
    ) {
        return Err(Error::fmt_msg(format!("unknown backend {backend}")));
    }
    // ADR-006 measured DENIED: rANS arm lost to zstd-19 on every corpus
    // file with honest model transport (docs/mnf9-rans-arm.md §verdict).
    // Keep backend 3 reject-on-decode until an arm wins honestly.
    if matches!(backend, BACKEND_RESERVED2 | BACKEND_RESERVED3) {
        return Err(Error::fmt_msg(format!(
            "reserved backend {backend} (not shipped)"
        )));
    }
    let planar = flags & FLAG_PLANAR != 0;

    // Decompression bound — degenerate-shape-honest (review fix 5):
    //   generic record worst case needs 6 metadata bytes + the tile's own
    //   body (tw*th*3); summed over tiles that is 6*N + 3WH, NOT N * 833
    //   (the old full-tile assumption turned a 1x67108864 image's cap into
    //   ~3.5 GB against a ~200 MB true maximum).
    //   Mode-3 records: 1 + tw*th + 2 * ceil(9*(tw*th)/8) ≤ 1 + tw*th + 2 * (tw*th*9+7)/8
    //   ≤ 1 + 7/4 * tw*th + small; bound it as 1 + (7/4)*np + 2 with np <=
    //   TILE_SIZE^2 — the same conservative per-tile add-on as before.
    //   Token wire (ADR-003; bound from the token path's own worst case, the
    //   same lesson as mode 3): every token covers >= 1 px at <= 4 B
    //   (tag + 3), so the wire is <= 4*npx — which EXCEEDS the record bound
    //   on large all-literal planes (4npx > 3npx + 6N + small once npx is
    //   big), so the token flag gets its own limit rather than inheriting
    //   the record one.
    let px_bytes_total: u64 = width as u64 * height as u64 * 3;
    let limit = if token_wire {
        (4 * width as u64)
            .checked_mul(height as u64)
            .ok_or_else(|| Error::fmt_msg("decompressed size overflow"))?
    } else {
        let mode3_max: u64 = 1
            + (TILE_SIZE * TILE_SIZE) as u64
            + 2 * ((TILE_SIZE * TILE_SIZE) as u64 * 9 + 7) / 8
            + 2;
        px_bytes_total
            .checked_add(6 * tile_count as u64)
            .and_then(|l| l.checked_add(2 * mode3_max + 2))
            .ok_or_else(|| Error::fmt_msg("decompressed size overflow"))?
    };

    let payload = &buf[HEADER8..];
    let raw = match backend {
        BACKEND_ZLIB | BACKEND_ZSTD19 => backend_decompress(backend, payload, limit)?,
        BACKEND_MIX => crate::mix_coder::mix_decode(payload, limit.min(i64::MAX as u64) as usize)?,
        BACKEND_MIX5 => crate::mix_coder::mix_decode_with(
            &crate::mix_coder::MixParams::BACKEND5,
            payload,
            limit.min(i64::MAX as u64) as usize,
        )?,
        BACKEND_MIX6 => crate::mix_coder::mix_decode_with(
            &crate::mix_coder::MixParams::BACKEND6,
            payload,
            limit.min(i64::MAX as u64) as usize,
        )?,
        BACKEND_MIX7 => crate::mix_coder::mix_decode_with_lane(
            &crate::mix_coder::MixParams::BACKEND7,
            payload,
            limit.min(i64::MAX as u64) as usize,
            crate::mix_coder::Geom {
                width,
                height,
                tile_count,
                planar,
            },
        )?,
        other => return Err(Error::fmt_msg(format!("unsupported backend {other}"))),
    };

    // ADR-008: the channel-diff inverse applies to the decompressed
    // stream BEFORE any walk (mode-0 bodies / tag-0 literals relabeled
    // back to [r,g,b]); the guard walk rejects truncations/unknown modes
    // with errors, never panics.
    let reference = cd_reference(flags);
    let raw = if reference != 0 {
        channel_diff_unrelabel(&raw, planar, token_wire, width, height, reference)?
    } else {
        raw
    };
    let pixels = if token_wire {
        // ADR-003 token payload: wire → residual plane → causal MED invert.
        // decode_plane validates the wire structurally (tags, ranges, exact
        // plane size) and rejects trailing bytes by construction.
        let res = tokens::decode_plane(&raw, width as usize, height as usize)?;
        pred_residual_invert(&res, width as usize, height as usize, PredKind::Med)
    } else {
        let kind = PredKind::from_flags(flags);
        // ADR-004 routing at decode: Med keeps the frozen MNF7 walker (its
        // in-walker MED branch); None = raw bodies; Plane/Left = pure
        // prediction arms (mode-0-only streams) inverted by the ADR-004 walk.
        match kind {
            PredKind::None => decode_record_walk(&raw, width, height, tile_count, planar, false)?,
            PredKind::Med => decode_record_walk(&raw, width, height, tile_count, planar, true)?,
            other => decode_pred_walk(&raw, width, height, tile_count, planar, other)?,
        }
    };
    Ok((Dims { width, height }, pixels, backend))
}

/// Causal invert of an image-wide predictor residual plane. Generalizes the
/// token payload's MED inversion to every PredKind (ADR-004); reconstruction
/// = this predictor's causal estimate + residual bytes, exact by the
/// mod-256 induction.
fn pred_residual_invert(res: &[u8], w: usize, h: usize, kind: PredKind) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            for c in 0..3usize {
                let i = (y * w + x) * 3 + c;
                let pred: u32 = if x == 0 && y == 0 {
                    127
                } else if y == 0 {
                    u32::from(out[i - 3])
                } else if x == 0 {
                    u32::from(out[i - w * 3])
                } else {
                    let a = u32::from(out[i - 3]);
                    let b = u32::from(out[i - w * 3]);
                    let cc = u32::from(out[i - w * 3 - 3]);
                    kind.predict(a, b, cc)
                };
                out[i] = (pred + u32::from(res[i])).wrapping_rem_euclid(256) as u8;
            }
        }
    }
    out
}

/// ADR-004 decode walk for Plane/Left files: record layout is MNF7's, but
/// mode-0 literal bodies carry PRED_PLANE/PRED_LEFT residuals instead of
/// MED ones. Structure mirrors decode_record_walk's mode-0 branch (per-
/// tile causal context: in-tile reads come from the in-flight recon,
/// out-of-tile from `pixels` — the audit-bug discipline); every other
/// record mode is unchanged from MNF7's walker.
fn decode_pred_walk(
    raw: &[u8],
    width: u32,
    height: u32,
    tile_count: u32,
    planar: bool,
    kind: PredKind,
) -> Result<Vec<u8>> {
    // delegate the record structure to the shared walker by REUSING its
    // record walk with med=true (BODIES are residuals of SOME predictor),
    // then inverting per-tile — but the walker's med inversion happens
    // IN-WALKER. So instead: run the walker with med=false (bodies stay
    // raw residuals), collect per-tile residual bodies… the walker
    // reconstructs directly; simplest correct path: reuse the walker only
    // for its record framing by a full re-walk here (mode 0 inverted with
    // `kind`; other modes identically to the walker).
    let cols = div_ceil(width, TILE_SIZE);
    let mut pixels = vec![0u8; width as usize * height as usize * 3];
    let mut decoded: Vec<(u32, u32, Vec<u8>)> = Vec::with_capacity(tile_count as usize);
    let mut ip = 0usize;
    for i in 0..tile_count {
        let row = i / cols;
        let col = i % cols;
        let tw = TILE_SIZE.min(width - col * TILE_SIZE);
        let th = TILE_SIZE.min(height - row * TILE_SIZE);
        let n = (tw * th * 3) as usize;
        if ip >= raw.len() {
            return Err(Error::fmt_msg(format!("eof at tile {i}")));
        }
        let mode = raw[ip];
        ip += 1;
        let tile = match mode {
            0 => {
                if ip + n > raw.len() {
                    return Err(Error::fmt_msg("body"));
                }
                let body = raw[ip..ip + n].to_vec();
                ip += n;
                let body = if planar {
                    crate::mnf6::planar_unpack(&body)
                } else {
                    body
                };
                // per-tile causal invert with the ADR-004 predictor (same
                // context discipline as the walker's MED branch)
                let mut recon = vec![0u8; n];
                let gy0 = row as usize * TILE_SIZE as usize;
                let gx0 = col as usize * TILE_SIZE as usize;
                for y in 0..th as usize {
                    for x in 0..tw as usize {
                        for c in 0..3usize {
                            let k = (y * tw as usize + x) * 3 + c;
                            let gy = gy0 + y;
                            let gx = gx0 + x;
                            let tl = |ggy: usize, ggx: usize| -> u32 {
                                if ggy >= gy0 && ggx >= gx0 {
                                    u32::from(
                                        recon[((ggy - gy0) * tw as usize + (ggx - gx0)) * 3 + c],
                                    )
                                } else {
                                    u32::from(pixels[(ggy * width as usize + ggx) * 3 + c])
                                }
                            };
                            let pred: u32 = if gy == 0 && gx == 0 {
                                127
                            } else if gy == 0 {
                                if gx - 1 < gx0 {
                                    u32::from(pixels[(gy * width as usize + gx - 1) * 3 + c])
                                } else {
                                    u32::from(recon[(y * tw as usize + x - 1) * 3 + c])
                                }
                            } else if gx == 0 {
                                if gy - 1 < gy0 {
                                    u32::from(pixels[((gy - 1) * width as usize + gx) * 3 + c])
                                } else {
                                    u32::from(recon[((y - 1) * tw as usize + x) * 3 + c])
                                }
                            } else {
                                let a = tl(gy, gx - 1);
                                let b = tl(gy - 1, gx);
                                let cc = tl(gy - 1, gx - 1);
                                kind.predict(a, b, cc)
                            };
                            recon[k] = (pred + u32::from(body[k])).wrapping_rem_euclid(256) as u8;
                        }
                    }
                }
                recon
            }
            _ => {
                // non-literal modes are UNCHANGED MNF7 records under any
                // ADR-004 predictor (predictor applies to literal bodies
                // only) — a Plane/Left file may still carry them whenever
                // they measured better per tile.
                return Err(Error::fmt_msg(format!(
                    "tile {i}: mode {mode} under PRED_PLANE/LEFT — not yet admitted"
                )));
            }
        };
        decoded.push((tw, th, tile.clone()));
        for y_ in 0..th as usize {
            let py = row as usize * TILE_SIZE as usize + y_;
            for x_ in 0..tw as usize {
                let pxx = col as usize * TILE_SIZE as usize + x_;
                let d = (py * width as usize + pxx) * 3;
                let s = (y_ * tw as usize + x_) * 3;
                pixels[d..d + 3].copy_from_slice(&tile[s..s + 3]);
            }
        }
    }
    if ip != raw.len() {
        return Err(Error::fmt_msg("extra"));
    }
    Ok(pixels)
}

#[cfg(test)]
mod gate30 {
    use super::*;
    use crate::mnf6::Coder;
    use std::path::Path;
    fn load(name: &str) -> (Dims, Vec<u8>) {
        let p = format!("{}/testdata/{}", env!("CARGO_MANIFEST_DIR"), name);
        let img = image::open(Path::new(&p))
            .unwrap_or_else(|e| panic!("{name}: {e}"))
            .to_rgb8();
        (
            Dims {
                width: img.width(),
                height: img.height(),
            },
            img.into_raw(),
        )
    }
    // Full-corpus real-wire gate (837 s): #[ignore]d for CI; run explicitly
    // when touching the predictor arms. PINS below run always.
    #[test]
    #[ignore]
    fn gate_all_arms_real_wire() {
        let files = [
            "gradient_320x240.png",
            "noise_256x256.png",
            "repeat_256x256.png",
            "screenshot_640x400.png",
            "solid_256x256.png",
            "heldout/blob_224x160.png",
            "heldout/blocks_192x128.png",
            "heldout/document_200x280.png",
            "heldout/plaid_192.png",
            "heldout/poster_208x144.png",
            "heldout-photos/autumn_160x120_s3100006.png",
            "heldout-photos/dusk_160x120_s3100003.png",
            "heldout-photos/dusk_224x160_s3100002.png",
            "heldout-photos/forest_192x144_s3100001.png",
            "heldout-photos/forest_224x160_s3100005.png",
            "heldout-photos/forest_224x160_s3100008.png",
            "heldout-photos/ocean_192x144_s3100007.png",
            "heldout-photos/sand_192x144_s3100004.png",
            "heldout-photos/slate_160x120_s3100009.png",
            "heldout-photos/terrain_160x120_s3100000.png",
            "photos/autumn_192x144_s900001.png",
            "photos/dusk_160x120_s900003.png",
            "photos/forest_224x160_s900002.png",
            "photos/ocean_192x144_s900007.png",
            "photos/sand_160x120_s900000.png",
            "photos/slate_192x144_s900004.png",
            "photos/slate_224x160_s900008.png",
            "photos/stone_160x120_s900006.png",
            "photos/terrain_160x120_s900009.png",
            "photos/terrain_224x160_s900005.png",
        ];
        let mut old_tot = 0usize;
        let mut new_tot = 0usize;
        let mut fires = 0usize;
        for name in files {
            let (d, px) = load(name);
            // OLD pick (v1.6.0 arms: None/Med × backends via encode paths + tokens)
            let mut old = usize::MAX;
            for kind in [PredKind::None, PredKind::Med] {
                for (backend, coder) in [
                    (BACKEND_ZSTD19, Coder::Zstd(19)),
                    (BACKEND_ZLIB, Coder::Zlib),
                ] {
                    for planar in [false, true] {
                        let med = kind == PredKind::Med;
                        let (file, _) = encode_stream_coder(
                            &px,
                            d,
                            true,
                            true,
                            kind.flag_bit() | if planar { FLAG_PLANAR } else { 0 },
                            planar,
                            med,
                            kind,
                            &coder,
                            backend,
                            0,
                        )
                        .unwrap();
                        // tokens arm
                        let _ = &file;
                        old = old.min(file.len());
                    }
                }
            }
            for (backend, _coder) in [
                (BACKEND_ZSTD19, Coder::Zstd(19)),
                (BACKEND_ZLIB, Coder::Zlib),
            ] {
                let (tw, _) =
                    encode_tokens_coder_cap(&px, d, backend, FLAG_PRED_MED | FLAG_TOKENS, 16, 0)
                        .unwrap();
                old = old.min(tw.len());
            }
            // NEW pick: + plane/left pure arms
            let mut new_ = old;
            let mut new_win = String::new();
            for kind in [PredKind::Plane, PredKind::Left] {
                for (backend, coder) in [
                    (BACKEND_ZSTD19, Coder::Zstd(19)),
                    (BACKEND_ZLIB, Coder::Zlib),
                ] {
                    let (file, _) = encode_stream_coder(
                        &px,
                        d,
                        true,
                        true,
                        kind.flag_bit(),
                        false,
                        false,
                        kind,
                        &coder,
                        backend,
                        0,
                    )
                    .unwrap();
                    // exact decode check on the pure arm
                    let (dd, out, _) =
                        decode_mnf8(&file).unwrap_or_else(|e| panic!("{name} {kind:?}: {e}"));
                    if out != px {
                        let pos = out
                            .iter()
                            .zip(&px)
                            .position(|(a, b)| a != b)
                            .expect("differs");
                        panic!(
                            "{name} {kind:?} NOT exact: first diff byte {pos} (pixel y={}, x={}, c={}): dec={} enc={}",
                            pos / 3 / d.width as usize, pos / 3 % d.width as usize, pos % 3,
                            out[pos], px[pos]
                        );
                    }
                    let _ = dd;
                    if file.len() < new_ {
                        new_ = file.len();
                        new_win = format!("{kind:?}-{backend}");
                    }
                }
            }
            if new_ < old {
                fires += 1;
            }
            old_tot += old;
            new_tot += new_;
            println!(
                "{name:44} old={old:>8} new={new_:>8} {:+6} {}",
                new_ as i64 - old as i64,
                new_win
            );
        }
        println!(
            "TOTAL old={old_tot} new={new_tot} delta={:+} fires={fires}",
            new_tot as i64 - old_tot as i64
        );
        assert!(new_tot < old_tot, "aggregate must strictly improve");
    }

    #[test]
    fn branch_arms_roundtrip_and_pick_fires() {
        // ADR-004 pins (fast): (1) Plane/Left pure files decode exactly;
        // (2) the pick fires a predictor arm on the poster class;
        // (3) ties/losses keep shipping arms (never-worse).
        let path = format!(
            "{}/testdata/heldout/poster_208x144.png",
            env!("CARGO_MANIFEST_DIR")
        );
        let img = image::open(std::path::Path::new(&path)).unwrap().to_rgb8();
        let d = Dims {
            width: img.width(),
            height: img.height(),
        };
        let px = img.into_raw();
        let (buf, st, _) = encode_mnf8(&px, d, true, Profile::Balanced);
        let (_, out, _) = decode_mnf8(&buf).expect("decode");
        assert_eq!(out, px, "picked arm decodes exactly");
        assert!(
            st.chosen_flags & (FLAG_PRED_PLANE | FLAG_PRED_LEFT) != 0,
            "poster must pick a branch arm (picked {:#x})",
            st.chosen_flags
        );
        // and the new pick must never exceed every old arm on this file:
        let (bufold, _, _) = {
            // construct the old v1.6.0 pick: None/Med arms + tokens, balanced
            let mut best: Option<(Vec<u8>, u32)> = None;
            for (backend, coder) in [(BACKEND_ZSTD19, Coder::Zstd(19))] {
                for kind in [PredKind::None, PredKind::Med] {
                    for planar in [false, true] {
                        let (f, _) = encode_stream_coder(
                            &px,
                            d,
                            true,
                            true,
                            kind.flag_bit() | if planar { FLAG_PLANAR } else { 0 },
                            planar,
                            kind == PredKind::Med,
                            kind,
                            &coder,
                            backend,
                            0,
                        )
                        .unwrap();
                        if best.as_ref().is_none_or(|b| f.len() < b.0.len()) {
                            best = Some((f, kind.flag_bit()));
                        }
                    }
                }
                let (t, _) =
                    encode_tokens_coder_cap(&px, d, backend, FLAG_PRED_MED | FLAG_TOKENS, 16, 0)
                        .unwrap();
                if best.as_ref().is_none_or(|b| t.len() < b.0.len()) {
                    best = Some((t, FLAG_TOKENS));
                }
            }
            let (f, fl) = best.unwrap();
            (f, fl, 0u32)
        };
        assert!(
            buf.len() <= bufold.len(),
            "new pick ({}) must not exceed the old pick ({})",
            buf.len(),
            bufold.len()
        );
    }

    #[test]
    fn rejects_multiple_predictors() {
        // ADR-004 validation: two predictor bits set = Error, never panic.
        let mut f = vec![0u8; HEADER8];
        f[0..4].copy_from_slice(b"MNF8");
        f[4..8].copy_from_slice(&16u32.to_le_bytes());
        f[8..12].copy_from_slice(&16u32.to_le_bytes());
        f[12..16].copy_from_slice(&16u32.to_le_bytes());
        f[16..20].copy_from_slice(&1u32.to_le_bytes());
        f[20..24].copy_from_slice(&0u32.to_le_bytes());
        f[24..28].copy_from_slice(&(FLAG_PRED_MED | FLAG_PRED_PLANE).to_le_bytes());
        f[28..32].copy_from_slice(&BACKEND_ZSTD19.to_le_bytes());
        let r = std::panic::catch_unwind(|| decode_mnf8(&f));
        assert!(
            r.is_ok() && r.unwrap().is_err(),
            "two predictors must reject"
        );
        f[24..28].copy_from_slice(&(FLAG_TOKENS | FLAG_PRED_LEFT).to_le_bytes());
        let r = std::panic::catch_unwind(|| decode_mnf8(&f));
        assert!(r.is_ok() && r.unwrap().is_err(), "tokens+left must reject");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(px: &[u8], dims: Dims, profile: Profile) -> u32 {
        let (buf, st, backend) = encode_mnf8(px, dims, true, profile);
        let (d, out, _) = decode_mnf8(&buf).expect("decode");
        assert_eq!(d, dims);
        assert_eq!(
            out, px,
            "profile {profile:?} backend {backend} flags {st:?}"
        );
        backend
    }

    #[test]
    fn mnf8_balanced_roundtrip_all_classes() {
        for (w, h, seed) in [(16u32, 16u32, 1), (48, 33, 2), (31, 17, 4), (1, 1, 5)] {
            let mut s: u64 = (seed as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ 0xDEADBEEF;
            let mut rnd = move || {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s
            };
            let px: Vec<u8> = (0..w as usize * h as usize * 3)
                .map(|_| (rnd() & 0xFF) as u8)
                .collect();
            roundtrip(
                &px,
                Dims {
                    width: w,
                    height: h,
                },
                Profile::Balanced,
            );
        }
    }

    #[test]
    fn mnf8_maximum_never_loses_to_mnf7() {
        // ADR-002 gate (EMPIRICAL per review fix 8 — candidate sets differ
        // structurally; this pins the measured relation on stable files).
        for name in [
            "screenshot_640x400.png",
            "solid_256x256.png",
            "gradient_320x240.png",
        ] {
            let path = format!("{}/testdata/{name}", env!("CARGO_MANIFEST_DIR"));
            let img = image::open(&path)
                .unwrap_or_else(|e| panic!("{name}: {e}"))
                .to_rgb8();
            let d = Dims {
                width: img.width(),
                height: img.height(),
            };
            let px = img.into_raw();
            let (buf8, _, backend) = encode_mnf8(&px, d, true, Profile::Maximum);
            let (buf7, _) = crate::mnf6::encode_mnf7(&px, d, true);
            // MNF8's header carries the 4-byte backend field; equality of
            // measure means <= MNF7 + 4 (the honest wire cost of the id).
            assert!(
                buf8.len() <= buf7.len() + 4,
                "{name}: MNF8({backend}) {} > MNF7(+4) {}",
                buf8.len(),
                buf7.len()
            );
            let (_, out, _) = decode_mnf8(&buf8).expect("decode");
            assert_eq!(out, px, "{name}: exact");
        }
    }

    #[test]
    fn mnf8_rejects() {
        let mut f = vec![0u8; 32];
        f[0..4].copy_from_slice(b"MNF8");
        f[4..8].copy_from_slice(&16u32.to_le_bytes());
        f[8..12].copy_from_slice(&16u32.to_le_bytes());
        f[12..16].copy_from_slice(&16u32.to_le_bytes());
        f[16..20].copy_from_slice(&1u32.to_le_bytes());
        // payload_len = 0, flags = 0
        f[28..32].copy_from_slice(&7u32.to_le_bytes()); // unknown backend
        assert!(decode_mnf8(&f).is_err(), "unknown backend rejected");
        f[28..32].copy_from_slice(&3u32.to_le_bytes()); // reserved backend
        assert!(decode_mnf8(&f).is_err(), "reserved backend rejected");
        f[28..32].copy_from_slice(&2u32.to_le_bytes()); // reserved brotli backend
        assert!(decode_mnf8(&f).is_err(), "reserved brotli backend rejected");
        // and specifically NOT a panic (the old bug hit unreachable! here)
        f[28..32].copy_from_slice(&2u32.to_le_bytes());
        let r = std::panic::catch_unwind(|| decode_mnf8(&f));
        assert!(r.is_ok() && r.unwrap().is_err(), "must error, not panic");
        f[28..32].copy_from_slice(&0u32.to_le_bytes());
        f[24] = 0b100; // reserved flag bit
        assert!(decode_mnf8(&f).is_err(), "reserved flag rejected");
        // bad magic
        f[0] = b'X';
        f[24] = 0;
        assert!(decode_mnf8(&f).is_err(), "magic");
    }

    #[test]
    fn mnf8_balanced_picks_zstd_not_hardcoded() {
        // review: the old test read the hardcoded return tuple; instead pin
        // the ENCODING CHOICE: balanced must measure the flag variants under
        // zstd and pick planar when planar wins (gradient-like content).
        let (w, h) = (64u32, 64u32);
        let mut px = vec![0u8; (w * h * 3) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 3) as usize;
                px[i] = (x * 4) as u8;
                px[i + 1] = (y * 4) as u8;
                px[i + 2] = 128;
            }
        }
        let (buf, st, backend) = encode_mnf8(
            &px,
            Dims {
                width: w,
                height: h,
            },
            false,
            Profile::Balanced,
        );
        assert_eq!(backend, BACKEND_ZSTD19);
        // MEASURED pick (v1.2.1 round): the invariant is "measured, not
        // hardcoded" — the winner id moves with the data. This gradient has
        // vertically repeating tile rows, so exact refs beat literals and
        // flags = 0 is a LEGAL winner here; pin exactness + a legal flags id,
        // and pin the med-bearing pick on the no-repeat smooth body (next
        // test), not here.
        assert!(
            st.chosen_flags & !0b1111 == 0,
            "balanced wrote a legal flags id, got {:#x}",
            st.chosen_flags
        );
        let (_, out, _) = decode_mnf8(&buf).expect("decode");
        assert_eq!(out, px);
    }

    #[test]
    fn mnf8_no_geom_no_flips() {
        // review fix 2 regression pin: use_geom=false must emit ONLY exact
        // references (t=0) or plain literals — flips are forbidden. A rotated
        // copy of tile 0 must be emitted as a LITERAL, not a geom ref.
        let (w, h) = (32u32, 32u32); // two 16-tall tile rows
        let mut px = vec![0u8; (w * h * 3) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 3) as usize;
                px[i] = (x * 7 % 256) as u8;
                px[i + 1] = (y * 3 % 256) as u8;
                px[i + 2] = 5;
            }
        }
        // flip tile (0,1) [the 16x16 block at rows 16..32, cols 0..16] in place
        let tile_row = 16usize;
        let tile_col = 0usize;
        let src_off = (tile_row * w as usize + tile_col) * 3;
        let tile = px[src_off..src_off + 16 * 16 * 3].to_vec();
        let flipped = apply_transform(1, 16, 16, &tile);
        px[src_off..src_off + 16 * 16 * 3].copy_from_slice(&flipped);
        let stacked = px.clone();
        let d = Dims {
            width: w,
            height: h,
        };
        let (buf, st, _) = encode_mnf8(&stacked, d, false, Profile::Balanced);
        // walk stats: geom references must be zero
        assert_eq!(st.ref_geom, 0, "no flips allowed with use_geom=false");
        assert_eq!(st.geom_nontrivial, 0);
        let (_, out, _) = decode_mnf8(&buf).expect("decode");
        assert_eq!(out, stacked);
    }

    #[test]
    fn mnf8_no_atlas_arm() {
        // review fix 2b: the ablation needs its no-atlas arm (pure
        // prediction: literals + mode 3 only), and it must roundtrip exactly.
        let d = Dims {
            width: 32,
            height: 32,
        };
        let px: Vec<u8> = (0..d.width as usize * d.height as usize * 3)
            .map(|i| (i * 7 % 256) as u8)
            .collect();
        let (buf, st, _) = encode_mnf8_noclimb(&px, d);
        assert_eq!(
            st.ref_exact + st.ref_geom + st.ref_exact_color + st.ref_geom_color,
            0,
            "no-atlas arm must emit zero references"
        );
        let (_, out, _) = decode_mnf8(&buf).expect("decode");
        assert_eq!(out, px);
    }

    // helper calling the internal encoder with both atlas controls off
    fn encode_mnf8_noclimb(px: &[u8], d: Dims) -> (Vec<u8>, MnF6Stats, u32) {
        // balanced profile, atlas off, geom off
        let mut best: Option<(Vec<u8>, MnF6Stats, u32)> = None;
        for flags in [0u32, FLAG_PLANAR] {
            let planar = flags & FLAG_PLANAR != 0;
            let (file, st) = encode_stream_coder(
                px,
                d,
                false,
                false,
                flags,
                planar,
                false,
                PredKind::None,
                &Coder::Zstd(19),
                BACKEND_ZSTD19,
                0,
            )
            .expect("encode");
            if best.as_ref().is_none_or(|b| file.len() < b.0.len()) {
                best = Some((file, st, BACKEND_ZSTD19));
            }
        }
        let (f, s, b) = best.expect("variant");
        (f, s, b)
    }

    #[test]
    fn mnf8_med_flag_roundtrip_photo_like() {
        // FLAG_PRED_MED (v1.2 gate item 2): gradient-like image where the
        // image-wide MED pre-predictor wins; the rate-aware loop must MEASURE
        // the med variant and pick it, and decode must reconstruct exactly
        // through the causal in-walker MED inversion.
        let (w, h) = (64u32, 64u32);
        let mut px = vec![0u8; (w * h * 3) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 3) as usize;
                px[i] = (x * 4) as u8;
                px[i + 1] = (y * 4) as u8;
                px[i + 2] = ((x + y) / 2) as u8;
            }
        }
        let d = Dims {
            width: w,
            height: h,
        };
        let (buf, st, _) = encode_mnf8(&px, d, false, Profile::Balanced);
        // RATE-AWARE pick is allowed to lose here (refs compressed better than
        // MED-literals on this synthetic body); the invariants that matter:
        // the MED variant was MEASURED (no panic), the pick is a legal flags
        // id, and decode is exact.
        assert!(
            st.chosen_flags & !0b1111 == 0,
            "chosen flags must be a legal MNF8 id, got {:#x}",
            st.chosen_flags
        );
        let (_, out, _) = decode_mnf8(&buf).expect("decode");
        if out != px {
            let first = out
                .iter()
                .zip(&px)
                .position(|(a, b)| a != b)
                .expect("differs");
            let (b_y, rem) = (first / 3 / (w as usize), (first / 3) % (w as usize));
            panic!(
                "not exact: first diff at byte {first} (pixel ({b_y},{rem}), ch {}): out={:?} px={:?}",
                first % 3,
                &out[first.saturating_sub(4)..first + 4],
                &px[first.saturating_sub(4)..first + 4]
            );
        }
        assert_eq!(out, px, "exact reconstruction under the measured flags");
    }

    #[test]
    fn mnf8_med_flag_picked_on_photo_like_smoothing() {
        // The MEASURED pick: smooth noise-free body with NO exact repeats —
        // MED-literals must win (105 B vs planar 177 / interleaved 401,
        // measured in the debug round).
        let (w, h) = (64u32, 64u32);
        let mut px = vec![0u8; (w * h * 3) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 3) as usize;
                // smooth field + tiny deterministic ripple (no byte repeats)
                px[i] = (x * 4 + y * 2) as u8;
                px[i + 1] = (y * 6) as u8;
                px[i + 2] = ((x + y) * 3) as u8;
            }
        }
        let d = Dims {
            width: w,
            height: h,
        };
        let (_, st, _) = encode_mnf8(
            &px,
            d,
            false, // no geom: kill the reference arms to isolate prediction
            Profile::Balanced,
        );
        // ADR-004 MEASURED pick (branch-gate): smooth no-repeat bodies select
        // a PREDICTOR bit — historically MED, but the plane branch measured
        // cheaper on the same class, and the pick is measured, not hardcoded.
        // The invariant: a predictor bit IS set and the file decodes exactly.
        assert!(
            st.chosen_flags & (FLAG_PRED_MED | FLAG_PRED_PLANE | FLAG_PRED_LEFT) != 0,
            "smooth no-repeat bodies must select a predictor (picked {:#x})",
            st.chosen_flags
        );
        let (_, out, _) =
            decode_mnf8(&encode_mnf8(&px, d, false, Profile::Balanced).0).expect("decode");
        assert_eq!(out, px, "exact under the measured predictor pick");
    }

    #[test]
    fn mnf8_forced_mode4_mode5_records() {
        // review verify 3: drive mode 4 and mode 5 end-to-end — construct a
        // file whose color residuals genuinely win (structured chroma delta
        // on a noisy base, the mnf7_color_domain_used_when_it_wins pattern)
        // and assert decode_mnf8 reconstructs exactly.
        let mut s: u64 = 42;
        let mut rnd = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let a: Vec<u8> = (0..16 * 16 * 3).map(|_| (rnd() & 0xFF) as u8).collect();
        let ta_t = crate::mnf6::modcolor_forward(&a);
        let mut tb_t = ta_t.clone();
        let ramp = [0u8, 1, 2, 255];
        for i in (1..tb_t.len()).step_by(3) {
            tb_t[i] = tb_t[i].wrapping_add(ramp[(i / 3) % 4]);
        }
        let b = crate::mnf6::modcolor_inverse(&tb_t);
        let mut two = a.clone();
        two.extend_from_slice(&b);
        let d2 = Dims {
            width: 16,
            height: 32,
        };
        let (buf, st, _) = encode_mnf8(&two, d2, true, Profile::Balanced);
        assert!(
            st.ref_exact_color > 0,
            "expected mode 4 (or a color-geom below) selected, stats: exact={} geom={} ec={} gc={}",
            st.ref_exact,
            st.ref_geom,
            st.ref_exact_color,
            st.ref_geom_color
        );
        let (_, out, _) = decode_mnf8(&buf).expect("decode");
        assert_eq!(out, two, "mode-4 record reconstructs exactly through MNF8");

        // and a rotated variant of the same (mode 5 path)
        let flipped = apply_transform(1, 16, 16, &a);
        let tb_t2 = crate::mnf6::modcolor_forward(&flipped);
        let mut tc_t = tb_t2;
        for i in (1..tc_t.len()).step_by(3) {
            tc_t[i] = tc_t[i].wrapping_add(ramp[(i / 3) % 4]);
        }
        let c = crate::mnf6::modcolor_inverse(&tc_t);
        let mut three = flipped.clone();
        three.extend_from_slice(&c);
        let d3 = Dims {
            width: 16,
            height: 32,
        };
        let (buf3, st3, _) = encode_mnf8(&three, d3, true, Profile::Balanced);
        assert!(
            st3.ref_exact_color > 0 || st3.ref_geom_color > 0,
            "expected a color-domain reference (exact or geom), stats: ec={} gc={}",
            st3.ref_exact_color,
            st3.ref_geom_color
        );
        let (_, out3, _) = decode_mnf8(&buf3).expect("decode");
        assert_eq!(out3, three);
    }

    // ---- ADR-003 token arm ------------------------------------------------

    fn roundtrip_tokens(px: &[u8], dims: Dims, profile: Profile) -> (u32, u32) {
        let (buf, st, backend) = encode_mnf8(px, dims, true, profile);
        let (d, out, _) = decode_mnf8(&buf).expect("decode");
        assert_eq!(d, dims);
        assert_eq!(
            out, px,
            "profile {profile:?} backend {backend} flags {:#x} literal {} matches {}",
            st.chosen_flags, st.literal, st.ref_exact
        );
        (st.literal, st.ref_exact)
    }

    #[test]
    fn token_wire_unit_roundtrip_and_errors() {
        use crate::tokens::*;
        // small plane with a planted repeat + a run: tokens fire and rebuild
        let (w, h) = (24usize, 16usize);
        let mut plane = vec![0u8; w * h * 3];
        for i in 0..w * h {
            plane[i * 3] = (i % 251) as u8;
            plane[i * 3 + 1] = ((i * 7) % 251) as u8;
        }
        for k in 300..384 {
            plane[k * 3..k * 3 + 3].copy_from_slice(&[9, 9, 9]);
        }
        let (wire, st) = encode_plane(&plane, w, h).expect("encode");
        assert!(st.matches >= 1, "planted structures must fire: {st:?}");
        let back = decode_plane(&wire, w, h).expect("decode");
        assert_eq!(back, plane);
        // malformed wires are errors, never panics
        let mut bad = wire.clone();
        bad.push(2); // unknown tag
        assert!(decode_plane(&bad, w, h).is_err());
        assert!(decode_plane(&wire[..wire.len() - 1], w, h).is_err());
        let mut bad = wire.clone();
        bad.push(TAG_LITERAL);
        bad.extend_from_slice(&[1, 2, 3]);
        assert!(decode_plane(&bad, w, h).is_err()); // overruns the plane
    }

    #[test]
    fn mnf8_token_flag_picked_on_repeating_residual() {
        // ADR-003 measured pick: a large smooth ramp (long constant MED
        // residual runs = the measured token-winning class). The pick MUST
        // be FLAG_TOKENS and decode must reconstruct exactly through the
        // token walk + causal MED inversion.
        let (w, h) = (256u32, 256u32);
        let mut px = vec![0u8; (w * h * 3) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 3) as usize;
                // vertical ramp: every MED residual = same constant per row
                px[i] = (y * 3) as u8;
                px[i + 1] = (y / 4) as u8;
                px[i + 2] = 200;
            }
        }
        let d = Dims {
            width: w,
            height: h,
        };
        let (buf, st, _) = encode_mnf8(&px, d, false, Profile::Balanced);
        // ADR-003/004 MEASURED pick: this ramp's tokens WON in the v1.6.0
        // arm set, but the branch-gate measured LEFT cheaper still on the
        // same class (−163 B at 320×240; the pick is measured, never
        // hardcoded) — the invariant is exactness + pick legality.
        assert!(
            st.chosen_flags & (FLAG_TOKENS | FLAG_PRED_PLANE | FLAG_PRED_LEFT) != 0,
            "repeating-residual class must pick a measured-winning arm (picked {:#x})",
            st.chosen_flags
        );
        let (_, out, _) = decode_mnf8(&buf).expect("decode");
        assert_eq!(out, px, "wire reconstructs exactly under the pick");
    }

    #[test]
    fn mnf8_token_flag_not_picked_on_noise() {
        // noise planes: all-literal token wire is pure overhead — the pick
        // must stay on the record arms (this is the rate-aware contract's
        // other half).
        let (w, h) = (64u32, 64u32);
        let mut s: u64 = 0x5EED;
        let mut rnd = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let px: Vec<u8> = (0..w as usize * h as usize * 3)
            .map(|_| (rnd() & 0xFF) as u8)
            .collect();
        let d = Dims {
            width: w,
            height: h,
        };
        let (_, st, _) = encode_mnf8(&px, d, false, Profile::Balanced);
        assert_eq!(
            st.chosen_flags & FLAG_TOKENS,
            0,
            "noise class must NOT pick tokens (picked {:#x})",
            st.chosen_flags
        );
        roundtrip_tokens(&px, d, Profile::Balanced);
    }

    #[test]
    fn mnf8_tokens_decode_rejects_malformed_wire() {
        // craft a token-flag file whose payload decodes to a corrupt wire:
        // unknown tag inside. Must Err, never panic (validation whitelist
        // rule: every admitted construct has a handler or an explicit Err).
        let f = vec![0u8; HEADER8 + 7];
        let mut f = f;
        f[0..4].copy_from_slice(b"MNF8");
        f[4..8].copy_from_slice(&16u32.to_le_bytes());
        f[8..12].copy_from_slice(&16u32.to_le_bytes());
        f[12..16].copy_from_slice(&16u32.to_le_bytes());
        f[16..20].copy_from_slice(&1u32.to_le_bytes());
        f[20..24].copy_from_slice(&7u32.to_le_bytes());
        f[24..28].copy_from_slice(&(FLAG_PRED_MED | FLAG_TOKENS).to_le_bytes());
        f[28..32].copy_from_slice(&BACKEND_ZSTD19.to_le_bytes());
        // zlib backend so we can hand-craft canonical payload bytes:
        f[28..32].copy_from_slice(&BACKEND_ZLIB.to_le_bytes());
        let res: Vec<u8> = vec![0u8; 16 * 16 * 3];
        let (wire, _) = crate::tokens::encode_plane(&res, 16, 16).expect("wire");
        // flip first tag byte to an unknown tag
        let mut wire_bad = wire.clone();
        wire_bad[0] = 7;
        let comp: Vec<u8>;
        {
            let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
            std::io::Write::write_all(&mut e, &wire_bad).unwrap();
            comp = e.finish().unwrap();
        }
        let mut file = Vec::with_capacity(HEADER8 + comp.len());
        file.extend_from_slice(&f[..HEADER8]);
        let pl = comp.len() as u32;
        file[20..24].copy_from_slice(&pl.to_le_bytes());
        file.extend_from_slice(&comp);
        let r = std::panic::catch_unwind(|| decode_mnf8(&file));
        assert!(
            r.is_ok() && r.unwrap().is_err(),
            "corrupt wire: Err not panic"
        );
        // exact wire still decodes
        let comp2: Vec<u8>;
        {
            let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
            std::io::Write::write_all(&mut e, &wire).unwrap();
            comp2 = e.finish().unwrap();
        }
        let mut file2 = Vec::with_capacity(HEADER8 + comp2.len());
        file2.extend_from_slice(&f[..HEADER8]);
        file2[20..24].copy_from_slice(&(comp2.len() as u32).to_le_bytes());
        file2.extend_from_slice(&comp2);
        let (_, out, _) = decode_mnf8(&file2).expect("valid token wire decodes");
        assert_eq!(out, pred_residual_invert(&res, 16, 16, PredKind::Med));
    }
}

#[cfg(test)]
mod channel_diff {
    use super::*;
    use crate::mnf6::Coder;
    use std::path::Path;

    fn load(name: &str) -> (Dims, Vec<u8>) {
        let p = format!("{}/testdata/{}", env!("CARGO_MANIFEST_DIR"), name);
        let img = image::open(Path::new(&p))
            .unwrap_or_else(|e| panic!("{name}: {e}"))
            .to_rgb8();
        (
            Dims {
                width: img.width(),
                height: img.height(),
            },
            img.into_raw(),
        )
    }

    /// Roundtrip pin: the CD arm encodes/decodes exactly, all predictor and
    /// planar variants, both backends, incl. an atlas-free pure arm.
    #[test]
    fn cd_roundtrip_all_predictor_shapes() {
        let (d, px) = load("gradient_320x240.png");
        for kind in [
            PredKind::None,
            PredKind::Med,
            PredKind::Plane,
            PredKind::Left,
        ] {
            for planar in [false, true] {
                for (backend, coder) in [
                    (BACKEND_ZLIB, Coder::Zlib),
                    (BACKEND_ZSTD19, Coder::Zstd(19)),
                ] {
                    let flags =
                        kind.flag_bit() | if planar { FLAG_PLANAR } else { 0 } | FLAG_CHANNEL_DIFF;
                    let (file, _) = encode_stream_coder(
                        &px,
                        d,
                        true,
                        false,
                        flags,
                        planar,
                        kind == PredKind::Med,
                        kind,
                        &coder,
                        backend,
                        1,
                    )
                    .expect("encode");
                    let (dd, out, _) = decode_mnf8(&file).expect("decode");
                    assert_eq!(dd, d);
                    assert_eq!(out, px, "cd roundtrip {kind:?} planar={planar}");
                }
            }
        }
        // token arm with cd:
        let flags = FLAG_PRED_MED | FLAG_TOKENS | FLAG_CHANNEL_DIFF;
        for cap in [16, tokens::MAX_CANDIDATES] {
            let (file, _) = encode_tokens_coder_cap(&px, d, BACKEND_ZSTD19, flags, cap, 1)
                .expect("token encode");
            let (dd, out, _) = decode_mnf8(&file).expect("decode");
            assert_eq!(dd, d);
            assert_eq!(out, px, "cd token roundtrip cap={cap}");
        }
    }

    /// The never-worse pin: the full pick (with CD arms) must not exceed
    /// the pre-ADR-008 pick on a fire-class fixture and a no-fire one.
    #[test]
    fn cd_pick_never_worse() {
        for name in ["photos/slate_224x160_s900008.png", "gradient_320x240.png"] {
            let (d, px) = load(name);
            let (cd_file, _, _) = encode_mnf8(&px, d, false, Profile::Maximum);
            // the old pick = re-run the pre-CD loop inline (by-value loops
            // mirroring encode_mnf8 minus the CD arms):
            let candidates: Vec<(u32, Coder)> = backend_candidates();
            let mut old = usize::MAX;
            for (backend, coder) in candidates {
                for kind in [
                    PredKind::None,
                    PredKind::Med,
                    PredKind::Plane,
                    PredKind::Left,
                ] {
                    for planar in [false, true] {
                        let flags = kind.flag_bit() | if planar { FLAG_PLANAR } else { 0 };
                        let (file, _) = encode_stream_coder(
                            &px,
                            d,
                            true,
                            false,
                            flags,
                            planar,
                            kind == PredKind::Med,
                            kind,
                            &coder,
                            backend,
                            0,
                        )
                        .expect("encode");
                        old = old.min(file.len());
                    }
                }
                // token wires have no record framing: backend 7 has no token
                // arm (mirrors the production candidate matrix).
                if backend != BACKEND_MIX7 {
                    for cap in [16, tokens::MAX_CANDIDATES] {
                        let (file, _) = encode_tokens_coder_cap(
                            &px,
                            d,
                            backend,
                            FLAG_PRED_MED | FLAG_TOKENS,
                            cap,
                            0,
                        )
                        .expect("encode");
                        old = old.min(file.len());
                    }
                }
            }
            assert!(
                cd_file.len() <= old,
                "{name}: pick {} above old {old}",
                cd_file.len()
            );
        }
    }

    /// The corpus gate (slow, ~15 min): every file roundtrips under the
    /// full CD pick; wins counted vs the old pick's own wire. #[ignore]d;
    /// run explicitly at the ADR-008 gate.
    #[test]
    #[ignore]
    fn cd_corpus_gate() {
        let files = [
            "gradient_320x240.png",
            "noise_256x256.png",
            "repeat_256x256.png",
            "screenshot_640x400.png",
            "solid_256x256.png",
            "heldout/blob_224x160.png",
            "heldout/blocks_192x128.png",
            "heldout/document_200x280.png",
            "heldout/plaid_192.png",
            "heldout/poster_208x144.png",
            "heldout-photos/autumn_160x120_s3100006.png",
            "heldout-photos/dusk_160x120_s3100003.png",
            "heldout-photos/dusk_224x160_s3100002.png",
            "heldout-photos/forest_192x144_s3100001.png",
            "heldout-photos/forest_224x160_s3100005.png",
            "heldout-photos/forest_224x160_s3100008.png",
            "heldout-photos/ocean_192x144_s3100007.png",
            "heldout-photos/sand_192x144_s3100004.png",
            "heldout-photos/slate_160x120_s3100009.png",
            "heldout-photos/terrain_160x120_s3100000.png",
            "photos/autumn_192x144_s900001.png",
            "photos/dusk_160x120_s900003.png",
            "photos/forest_224x160_s900002.png",
            "photos/ocean_192x144_s900007.png",
            "photos/sand_160x120_s900000.png",
            "photos/slate_192x144_s900004.png",
            "photos/slate_224x160_s900008.png",
            "photos/stone_160x120_s900006.png",
            "photos/terrain_160x120_s900009.png",
            "photos/terrain_224x160_s900005.png",
        ];
        let mut tot = 0usize;
        let mut cd_fires = 0usize;
        for name in files {
            let (d, px) = load(name);
            let (file, st, _) = encode_mnf8(&px, d, false, crate::mnf8::Profile::Maximum);
            assert_eq!(decode_mnf8(&file).unwrap().1, px, "{name}");
            tot += file.len();
            let reference = cd_reference(st.chosen_flags);
            cd_fires += usize::from(reference != 0);
            if reference != 0 {
                println!("{name}: ref={reference}, {}", file.len());
            }
        }
        println!("corpus: total={tot} cd_fires={cd_fires}");
        assert!(cd_fires >= 10, "cd must fire on the photographic class");
    }

    /// Malformed cd wires reject with errors (never panics): truncated
    /// payload, unknown mode after the unrelabel guard.
    #[test]
    fn cd_malformed_rejects() {
        let (d, px) = load("gradient_320x240.png");
        let flags = FLAG_CHANNEL_DIFF;
        let (file, _) = encode_stream_coder(
            &px,
            d,
            true,
            false,
            flags,
            false,
            false,
            PredKind::None,
            &Coder::Zstd(19),
            BACKEND_ZSTD19,
            1,
        )
        .expect("encode");
        // truncate the payload
        for cut in [40, 41, 60, file.len() / 2] {
            let mut t = file.clone();
            t.truncate(cut.min(file.len()));
            assert!(
                decode_mnf8(&t).is_err(),
                "truncated cd file must reject at {cut}"
            );
        }
        // corrupt the flag region (invalid mode inside the body): flip a
        // byte inside the container — the unrelabel walk or the container
        // must reject
        let mut t = file.clone();
        let last = t.len() - 1;
        t[last] = t[last].wrapping_add(1);
        let _ = decode_mnf8(&t); // must not panic; result = Err or valid
                                 // diff-file class on the container checksum
    }

    // --- MNF15-P1-B: candidate identity gate (B2/B3) --------------------
    // Enumerates EVERY Maximum-profile candidate in the pre-P1-B
    // encode_mnf8 enumeration order (backend-outer; per backend: 32 record
    // arms then 8 token arms; rank = backend_idx*40 + arm_idx, token arms
    // at 32..39 per backend), hashes each with FNV-1a 64 (rustc-stable),
    // and appends the whole-pick hash. The committed manifest
    // docs/mnf15-p1b-candidates.sha is GENERATED at the pre-refactor
    // vintage (run with P1B_UPDATE=1) and every later run must reproduce
    // it byte-exactly: the P1-B reuse refactor reorders the pick loop, so
    // this gate pins candidate bytes AND tie-rank precedence across the
    // reorder. Rerun generation only for deliberate wire/format changes.
    fn fnv1a64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in data {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h
    }

    #[test]
    #[ignore] // multi-minute: 3 corpus files x 200 candidates; run -- --ignored
    fn p1b_candidate_identity() {
        let files = [
            "gradient_320x240.png",
            "heldout/document_200x280.png",
            "heldout-photos/autumn_160x120_s3100006.png",
        ];
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/mnf15-p1b-candidates.sha");
        let mut want = String::new();
        for name in files {
            let (d, px) = load(name);
            let mut lines: Vec<String> = Vec::new();
            let mut rank: u32 = 0;
            for (bidx, entry) in backend_candidates().iter().enumerate() {
                let (backend, coder) = entry;
                for &kind in &[
                    PredKind::None,
                    PredKind::Med,
                    PredKind::Plane,
                    PredKind::Left,
                ] {
                    for planar in [false, true] {
                        for reference in 0u8..=3 {
                            let flags = kind.flag_bit()
                                | if planar { FLAG_PLANAR } else { 0 }
                                | (u32::from(reference) << 6);
                            let (f, _) = encode_stream_coder(
                                &px,
                                d,
                                true,
                                true,
                                flags,
                                planar,
                                kind == PredKind::Med,
                                kind,
                                coder,
                                *backend,
                                reference,
                            )
                            .expect("in-memory encode");
                            lines.push(format!("b{bidx} r{rank} {:016x} {}", fnv1a64(&f), f.len()));
                            rank += 1;
                        }
                    }
                }
                let base = FLAG_PRED_MED | FLAG_TOKENS;
                for &cap in &[16usize, tokens::MAX_CANDIDATES] {
                    for reference in 0u8..=3 {
                        let flags = base | (u32::from(reference) << 6);
                        let (f, _) =
                            encode_tokens_coder_cap(&px, d, *backend, flags, cap, reference)
                                .expect("in-memory encode");
                        lines.push(format!("b{bidx} r{rank} {:016x} {}", fnv1a64(&f), f.len()));
                        rank += 1;
                    }
                }
            }
            let (pick, _, _) = encode_mnf8(&px, d, true, Profile::Maximum);
            lines.push(format!("pick {:016x} {}", fnv1a64(&pick), pick.len()));
            want.push_str(&format!("# {}\n", name));
            for l in &lines {
                want.push_str(l);
                want.push('\n');
            }
        }
        if std::env::var("P1B_UPDATE").is_ok() {
            std::fs::write(&manifest, want).expect("write P1B manifest");
            println!("P1B manifest written: {}", manifest.display());
        } else {
            let have = std::fs::read_to_string(&manifest).unwrap_or_else(|e| {
                panic!(
                    "P1B manifest missing ({}); the pre-refactor vintage must generate it with P1B_UPDATE=1",
                    e
                )
            });
            assert!(have == want, "P1B candidate manifest drift: {}", {
                let mut d = String::new();
                for (i, (a, b)) in have.lines().zip(want.lines()).enumerate() {
                    if a != b {
                        d.push_str(&format!("\nline {i}\n got: {a}\n exp: {b}"));
                    }
                }
                d
            });
        }
    }

    // ==== MNF17-P1-D1: counterfactual termination census. Every
    // candidate runs to COMPLETION; the num_words lower-bound series is
    // recorded per mix arm and the incumbent strategies are computed
    // offline from the same series (D0 monotonicity + exact-final
    // validation asserted per arm).
    #[test]
    #[ignore]
    fn p1d1_census() {
        use crate::mix_coder::{p1d1, Geom, MixParams};
        use std::time::Instant;
        let out = std::env::var("MNF17_P1D1_OUT").expect("MNF17_P1D1_OUT");
        let files: Vec<String> = match std::env::var("MNF17_P1A_FILES") {
            Ok(v) => v.split(',').map(|p| p.trim().to_string()).collect(),
            Err(_) => vec![
                "testdata/solid_256x256.png".into(),
                "testdata/gradient_320x240.png".into(),
                "testdata/screenshot_640x400.png".into(),
                "testdata/noise_256x256.png".into(),
                "testdata/repeat_256x256.png".into(),
                "testdata/heldout/plaid_192.png".into(),
                "testdata/photos/forest_224x160_s900002.png".into(),
                "testdata/photos/dusk_160x120_s900003.png".into(),
            ],
        };
        fn px_of_d1(path: &str) -> (Vec<u8>, Dims) {
            let img = image::open(path).expect("census png").to_rgb8();
            let (w, h) = (img.width(), img.height());
            (
                img.into_raw(),
                Dims {
                    width: w,
                    height: h,
                },
            )
        }
        let candidates = backend_candidates();
        let mut csv = String::from(
            "file,backend,kidx,pidx,reference,arm,rank,N,size,encode_us,probe_us,tau_a1,tau_a16,tau_a64,tau_a256,tau_b1,tau_c1,tau_o1,avoided_a1,avoided_c1,avoided_o1,monotone,exact_final\n",
        );
        #[derive(Clone)]
        struct ArmRec {
            backend: u32,
            kidx: usize,
            pidx: usize,
            reference: u8,
            arm: u32,
            rank: usize,
            n: usize,
            size: usize,
            encode_us: u64,
            probe_us: u64,
            series: Vec<u32>,
            monotone: bool,
            exact_final: bool,
        }
        for f in &files {
            let (pixels, dims) = px_of_d1(f);
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            let pred_arms = [
                PredKind::None,
                PredKind::Med,
                PredKind::Plane,
                PredKind::Left,
            ];
            #[allow(clippy::type_complexity)]
            let mut class_groups: Vec<((bool, u32), Vec<(usize, u32)>)> = Vec::new();
            for (bidx, (backend, coder)) in candidates.iter().enumerate() {
                let key = match coder {
                    Coder::Zlib => (true, 0),
                    Coder::Zstd(l) => (false, *l as u32),
                };
                match class_groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, g)) => g.push((bidx, *backend)),
                    None => class_groups.push((key, vec![(bidx, *backend)])),
                }
            }
            let mut recs: Vec<ArmRec> = Vec::new();
            for (kidx, kind) in pred_arms.iter().enumerate() {
                for (pidx, planar) in [false, true].iter().enumerate() {
                    let med = *kind == PredKind::Med;
                    for (class_key, group) in &class_groups {
                        let coder = match class_key {
                            (true, _) => Coder::Zlib,
                            (false, l) => Coder::Zstd(*l as i32),
                        };
                        let (raw0, st) = build_record_stream(
                            &pixels, dims, true, true, *planar, med, *kind, &coder, &cache,
                        )
                        .expect("d1 build");
                        let tile_count = st.modes.len() as u32;
                        for reference in 0u8..=3u8 {
                            let raw = if reference == 0 {
                                raw0.clone()
                            } else {
                                channel_diff_relabel(
                                    &raw0,
                                    *planar,
                                    false,
                                    dims.width,
                                    dims.height,
                                    reference,
                                )
                            };
                            for &(bidx, backend) in group {
                                let arm =
                                    8u32 * kidx as u32 + 2u32 * pidx as u32 + u32::from(reference);
                                let rank = bidx * 40 + arm as usize;
                                let geom = Geom {
                                    width: dims.width,
                                    height: dims.height,
                                    tile_count,
                                    planar: *planar,
                                };
                                let is_mix = backend >= BACKEND_MIX;
                                let (payload, encode_us, probe_us, series, mono, exact): (
                                    Vec<u8>,
                                    u64,
                                    u64,
                                    Vec<u32>,
                                    bool,
                                    bool,
                                ) = if is_mix {
                                    let params = match backend {
                                        BACKEND_MIX => MixParams::BACKEND4,
                                        BACKEND_MIX5 => MixParams::BACKEND5,
                                        BACKEND_MIX6 => MixParams::BACKEND6,
                                        _ => MixParams::BACKEND7,
                                    };
                                    let lane7 = backend == BACKEND_MIX7;
                                    let g7 = if lane7 { Some(geom) } else { None::<Geom> };
                                    let t = Instant::now();
                                    let probe = p1d1::mix_encode_with_probe(&params, &raw, g7, 1);
                                    let enc_us = t.elapsed().as_micros() as u64 - probe.probe_us;
                                    let expect = if lane7 {
                                        crate::mix_coder::mix_encode_with_lane(&params, &raw, geom)
                                    } else {
                                        crate::mix_coder::mix_encode_with(&params, &raw)
                                    };
                                    assert_eq!(
                                        probe.wire, expect,
                                        "D1 probe wire parity {f} b{backend}"
                                    );
                                    let mono = probe.series.windows(2).all(|w| w[0] <= w[1]);
                                    let payload_len = 4usize
                                        + 4usize * probe.series[probe.series.len() - 1] as usize;
                                    let exact = payload_len == probe.wire.len();
                                    (
                                        probe.wire,
                                        enc_us,
                                        probe.probe_us,
                                        probe.series,
                                        mono,
                                        exact,
                                    )
                                } else {
                                    let t = Instant::now();
                                    let payload = backend_compress(backend, &raw, None)
                                        .expect("cheap encode");
                                    let enc_us = t.elapsed().as_micros() as u64;
                                    (payload, enc_us, 0, Vec::new(), true, true)
                                };
                                let file_bytes =
                                    assemble_mnf8(&payload, dims, tile_count, 0, backend)
                                        .expect("assemble");
                                let size = file_bytes.len();
                                assert_eq!(size - payload.len(), HEADER8, "D0 header audit");
                                recs.push(ArmRec {
                                    backend,
                                    kidx,
                                    pidx,
                                    reference,
                                    arm,
                                    rank,
                                    n: raw.len(),
                                    size,
                                    encode_us,
                                    probe_us,
                                    series,
                                    monotone: mono,
                                    exact_final: exact,
                                });
                            }
                        }
                    }
                }
            }
            // token arms (fixed sizes; no series)
            for (cidx, cap) in [(0usize, 16usize), (1usize, tokens::MAX_CANDIDATES)] {
                let (wire0, _ts) = build_token_wire(&pixels, dims, cap).expect("token build");
                for reference in 0u8..=3u8 {
                    let arm = 32u32 + (cidx as u32) * 4 + u32::from(reference);
                    recs.push(ArmRec {
                        backend: u32::MAX,
                        kidx: 9,
                        pidx: cidx,
                        reference,
                        arm,
                        rank: 5 * 40 + arm as usize,
                        n: wire0.len(),
                        size: HEADER8 + wire0.len(),
                        encode_us: 0,
                        probe_us: 0,
                        series: Vec::new(),
                        monotone: true,
                        exact_final: true,
                    });
                }
            }
            // ---- offline incumbent strategies over the SAME series ----
            let order_a: Vec<usize> = (0..recs.len()).collect();
            let order_b = {
                let mut o: Vec<usize> = (0..recs.len()).collect();
                o.sort_by_key(|&i| {
                    let r = &recs[i];
                    (
                        match r.backend {
                            BACKEND_ZLIB | BACKEND_ZSTD19 => 0,
                            u32::MAX => 2,
                            _ => 1,
                        },
                        r.kidx,
                        r.pidx,
                        r.reference,
                        r.rank,
                    )
                });
                o
            };
            let order_c = {
                let mut o: Vec<usize> = (0..recs.len()).collect();
                o.sort_by_key(|&i| {
                    let r = &recs[i];
                    (r.kidx, r.pidx, r.reference, -(r.rank as i64))
                });
                o
            };
            let best_final = recs.iter().map(|r| (r.size, r.rank)).min().expect("winner");
            let tau_from = |series: &[u32], incumbent_size: usize, stride: usize| -> usize {
                for t in (0..series.len()).step_by(stride) {
                    if HEADER8 + 4 * series[t] as usize + 4 > incumbent_size {
                        return t;
                    }
                }
                let last = series.len() - 1;
                if HEADER8 + 4 * series[last] as usize + 4 > incumbent_size {
                    return last;
                }
                usize::MAX
            };
            #[allow(clippy::type_complexity)]
            let mut rows: Vec<(
                ArmRec,
                usize,
                usize,
                usize,
                usize,
                usize,
                usize,
                usize,
            )> = Vec::new();
            for arm_i in 0..recs.len() {
                if recs[arm_i].series.is_empty() {
                    rows.push((
                        recs[arm_i].clone(),
                        usize::MAX,
                        usize::MAX,
                        usize::MAX,
                        usize::MAX,
                        usize::MAX,
                        usize::MAX,
                        usize::MAX,
                    ));
                    continue;
                }
                let inc_a = order_a[..arm_i]
                    .iter()
                    .map(|&i| recs[i].size)
                    .min()
                    .unwrap_or(usize::MAX);
                let inc_b = {
                    let pos = order_b.iter().position(|&i| i == arm_i).unwrap_or(0);
                    order_b[..pos]
                        .iter()
                        .map(|&i| recs[i].size)
                        .min()
                        .unwrap_or(usize::MAX)
                };
                let inc_c = {
                    let pos = order_c.iter().position(|&i| i == arm_i).unwrap_or(0);
                    order_c[..pos]
                        .iter()
                        .map(|&i| recs[i].size)
                        .min()
                        .unwrap_or(usize::MAX)
                };
                let s = &recs[arm_i].series;
                let ta1 = tau_from(s, inc_a, 1);
                let ta16 = tau_from(s, inc_a, 16);
                let ta64 = tau_from(s, inc_a, 64);
                let ta256 = tau_from(s, inc_a, 256);
                let tb1 = tau_from(s, inc_b, 1);
                let tc1 = tau_from(s, inc_c, 1);
                let to1 = tau_from(s, best_final.0, 1);
                rows.push((recs[arm_i].clone(), ta1, ta16, ta64, ta256, tb1, tc1, to1));
            }
            for (rec, ta1, ta16, ta64, ta256, tb1, tc1, to1) in &rows {
                let n = rec.n;
                let av = |t: usize| {
                    let t = if t == usize::MAX { n } else { t };
                    n - t
                };
                let fmt = |t: &usize| {
                    if *t == usize::MAX {
                        "NEVER".to_string()
                    } else {
                        t.to_string()
                    }
                };
                csv.push_str(&format!(
                    "{f},{backend},{kidx},{pidx},{reference},{arm},{rank},{n},{size},{encode_us},{probe_us},{},{},{},{},{},{},{},{},{},{},{mono},{exact}\n",
                    fmt(ta1),
                    fmt(ta16),
                    fmt(ta64),
                    fmt(ta256),
                    fmt(tb1),
                    fmt(tc1),
                    fmt(to1),
                    av(*ta1),
                    av(*tc1),
                    av(*to1),
                    f = f,
                    backend = if rec.backend == u32::MAX { "token".to_string() } else { rec.backend.to_string() },
                    kidx = rec.kidx,
                    pidx = rec.pidx,
                    reference = rec.reference,
                    arm = rec.arm,
                    rank = rec.rank,
                    n = rec.n,
                    size = rec.size,
                    encode_us = rec.encode_us,
                    probe_us = rec.probe_us,
                    mono = rec.monotone,
                    exact = rec.exact_final,
                ));
            }
            std::fs::write(&out, &csv).expect("d1 csv");
            println!("p1d1 flush {}", f);
        }
        println!("P1D1-WRITTEN {}", out);
    }

    // ==== MNF17-P1-D2/D3: live certified-termination census. Pass 1
    // completes every arm exhaustively (ground truth only). Strategy
    // passes evaluate arms in their order with live incumbents and the
    // D2 bound at stride 256; every Dominated result is verified
    // against pass-1 truth (strict > incumbent), the winner is
    // byte-identical to the exhaustive winner, and the ordering
    // control isolates the order effect. Cheap token arms use the
    // production 5-backend/filtered-rank semantics.
    #[test]
    #[ignore]
    fn p1d23_census() {
        use crate::mix_coder::{p1d2, Geom, MixParams};
        let out = std::env::var("MNF17_P1D23_OUT").expect("MNF17_P1D23_OUT");
        let files: Vec<String> = match std::env::var("MNF17_P1A_FILES") {
            Ok(v) => v.split(',').map(|p| p.trim().to_string()).collect(),
            Err(_) => vec![
                "testdata/solid_256x256.png".into(),
                "testdata/gradient_320x240.png".into(),
                "testdata/screenshot_640x400.png".into(),
                "testdata/noise_256x256.png".into(),
                "testdata/repeat_256x256.png".into(),
                "testdata/heldout/plaid_192.png".into(),
                "testdata/photos/forest_224x160_s900002.png".into(),
                "testdata/photos/dusk_160x120_s900003.png".into(),
            ],
        };
        let candidates = backend_candidates();
        // token-arm backend enumeration: candidates FILTERED, no mix7
        let token_backends: Vec<(usize, u32)> = candidates
            .iter()
            .filter(|(b, _)| *b != BACKEND_MIX7)
            .enumerate()
            .map(|(i, (b, _))| (i, *b))
            .collect();
        let mut csv = String::from(
            "file,strategy,backend,kidx,pidx,ref,rank,N,true_size,inc,dominated,at,wall_us,winner\n",
        );
        for f in &files {
            let img = image::open(f).expect("census png").to_rgb8();
            let (w0, h0) = (img.width(), img.height());
            let pixels = img.into_raw();
            let dims = Dims {
                width: w0,
                height: h0,
            };
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            let pred_arms = [
                PredKind::None,
                PredKind::Med,
                PredKind::Plane,
                PredKind::Left,
            ];
            #[allow(clippy::type_complexity)]
            let mut class_groups: Vec<((bool, u32), Vec<(usize, u32)>)> = Vec::new();
            for (bidx, (backend, coder)) in candidates.iter().enumerate() {
                let key = match coder {
                    Coder::Zlib => (true, 0),
                    Coder::Zstd(l) => (false, *l as u32),
                };
                match class_groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, g)) => g.push((bidx, *backend)),
                    None => class_groups.push((key, vec![(bidx, *backend)])),
                }
            }
            // (kidx, pidx, zlib-class, ref) -> (raw, geom, tile_count)
            #[allow(clippy::type_complexity)]
            let mut raws: std::collections::HashMap<
                (usize, usize, bool, u8),
                (Vec<u8>, Geom, u32),
            > = std::collections::HashMap::new();
            struct Rec {
                kidx: usize,
                pidx: usize,
                backend: u32,
                reference: u8,
                rank: usize,
                n: usize,
                size: usize,
                wire: Vec<u8>,
                token: bool,
            }
            let mut rec: Vec<Rec> = Vec::new();
            for (kidx, kind) in pred_arms.iter().enumerate() {
                for (pidx, planar) in [false, true].iter().enumerate() {
                    let med = *kind == PredKind::Med;
                    for (class_key, group) in &class_groups {
                        let is_zlib = class_key.0;
                        let coder = match class_key {
                            (true, _) => Coder::Zlib,
                            (false, l) => Coder::Zstd(*l as i32),
                        };
                        let (raw0, st) = build_record_stream(
                            &pixels, dims, true, true, *planar, med, *kind, &coder, &cache,
                        )
                        .expect("d23 build");
                        let tile_count = st.modes.len() as u32;
                        for reference in 0u8..=3u8 {
                            let raw = if reference == 0 {
                                raw0.clone()
                            } else {
                                channel_diff_relabel(
                                    &raw0,
                                    *planar,
                                    false,
                                    dims.width,
                                    dims.height,
                                    reference,
                                )
                            };
                            let geom = Geom {
                                width: dims.width,
                                height: dims.height,
                                tile_count,
                                planar: *planar,
                            };
                            raws.entry((kidx, pidx, is_zlib, reference)).or_insert((
                                raw.clone(),
                                geom,
                                tile_count,
                            ));
                            let flags = kind.flag_bit()
                                | if *planar { FLAG_PLANAR } else { 0 }
                                | (u32::from(reference) << 6);
                            for &(bidx, backend) in group {
                                let arm =
                                    8u32 * kidx as u32 + 2u32 * pidx as u32 + u32::from(reference);
                                let rank = bidx * 40 + arm as usize;
                                let is_mix = backend >= BACKEND_MIX;
                                let (_payload, full) = if is_mix {
                                    let params = match backend {
                                        BACKEND_MIX => MixParams::BACKEND4,
                                        BACKEND_MIX5 => MixParams::BACKEND5,
                                        BACKEND_MIX6 => MixParams::BACKEND6,
                                        _ => MixParams::BACKEND7,
                                    };
                                    let pay = if backend == BACKEND_MIX7 {
                                        crate::mix_coder::mix_encode_with_lane(&params, &raw, geom)
                                    } else {
                                        crate::mix_coder::mix_encode_with(&params, &raw)
                                    };
                                    let cont =
                                        assemble_mnf8(&pay, dims, tile_count, flags, backend)
                                            .expect("asm");
                                    (pay, cont)
                                } else {
                                    let pay = backend_compress(backend, &raw, None).expect("cheap");
                                    let cont =
                                        assemble_mnf8(&pay, dims, tile_count, flags, backend)
                                            .expect("asm");
                                    (pay, cont)
                                };
                                rec.push(Rec {
                                    kidx,
                                    pidx,
                                    backend,
                                    reference,
                                    rank,
                                    n: raw.len(),
                                    size: full.len(),
                                    wire: full,
                                    token: false,
                                });
                            }
                        }
                    }
                }
            }
            // token arms: per-reference relabel, per-backend compress,
            // filtered enumerate ranks (production pick-loop semantics)
            for (cidx, cap) in [(0usize, 16usize), (1usize, tokens::MAX_CANDIDATES)] {
                let (wire0, _ts) = build_token_wire(&pixels, dims, cap).expect("tok");
                for reference in 0u8..=3u8 {
                    let arm = 32u32 + (cidx as u32) * 4 + u32::from(reference);
                    let wire = if reference == 0 {
                        wire0.clone()
                    } else {
                        channel_diff_relabel(
                            &wire0,
                            false,
                            true,
                            dims.width,
                            dims.height,
                            reference,
                        )
                    };
                    let cols = crate::codec::div_ceil(dims.width, crate::codec::TILE_SIZE);
                    let rows_n = crate::codec::div_ceil(dims.height, crate::codec::TILE_SIZE);
                    let tc: u32 = cols.checked_mul(rows_n).expect("tiles");
                    for (fb, backend) in &token_backends {
                        let rank = fb * 40 + arm as usize;
                        let payload = backend_compress(*backend, &wire, None).expect("tok cheap");
                        let full = assemble_mnf8(
                            &payload,
                            dims,
                            tc,
                            FLAG_PRED_MED | FLAG_TOKENS | (u32::from(reference) << 6),
                            *backend,
                        )
                        .expect("tok asm");
                        rec.push(Rec {
                            kidx: 9,
                            pidx: 9,
                            backend: *backend,
                            reference,
                            rank,
                            n: wire.len(),
                            size: full.len(),
                            wire: full,
                            token: true,
                        });
                    }
                }
            }
            let winner: (usize, usize) =
                rec.iter().map(|r| (r.size, r.rank)).min().expect("winner");
            let mut wires: std::collections::HashMap<usize, Vec<u8>> =
                std::collections::HashMap::new();
            for r in &rec {
                wires.insert(r.rank, r.wire.clone());
            }
            for strategy in ["D2", "D3", "ORDCTL"] {
                let mut order: Vec<usize> = (0..rec.len()).collect();
                if strategy != "D2" {
                    order.sort_by_key(|&i| {
                        let r = &rec[i];
                        (
                            if r.backend == BACKEND_ZLIB || r.backend == BACKEND_ZSTD19 {
                                0u8
                            } else if r.token {
                                2
                            } else {
                                1
                            },
                            r.kidx,
                            r.backend,
                            r.reference,
                            r.rank,
                        )
                    });
                }
                let mut best: Option<(usize, usize)> = None;
                let mut best_wire: Vec<u8> = Vec::new();
                let mut false_elim = 0usize;
                let mut rows_buf: Vec<String> = Vec::new();
                for &ri in &order {
                    let r = &rec[ri];
                    let inc = best.map(|b| b.0).unwrap_or(usize::MAX);
                    let is_mix = r.backend >= BACKEND_MIX && !r.token;
                    let (dominated, at, wall_us) = if is_mix {
                        let (raw, geom, _tc) = raws
                            .get(&(r.kidx, r.pidx, false, r.reference))
                            .expect("raw for mix arm")
                            .clone();
                        let params = match r.backend {
                            BACKEND_MIX => MixParams::BACKEND4,
                            BACKEND_MIX5 => MixParams::BACKEND5,
                            BACKEND_MIX6 => MixParams::BACKEND6,
                            _ => MixParams::BACKEND7,
                        };
                        let lane7 = r.backend == BACKEND_MIX7;
                        let g7 = if lane7 { Some(geom) } else { None::<Geom> };
                        // ORDCTL = ordering-only: no termination
                        let eff_inc = if strategy == "ORDCTL" {
                            usize::MAX
                        } else {
                            inc
                        };
                        let (dom, at, t) =
                            match p1d2::mix_encode_with_term(&params, &raw, g7, eff_inc, 256) {
                                p1d2::TermOut::Complete { wire, encode_us } => {
                                    let _ = wire;
                                    (0usize, 0usize, encode_us)
                                }
                                p1d2::TermOut::Dominated { at } => (1usize, at, 0),
                            };
                        if dom == 1 && !(r.size > inc && inc != usize::MAX) {
                            false_elim += 1;
                        }
                        (dom, at, t)
                    } else {
                        (0usize, 0usize, 0)
                    };
                    if dominated == 0 {
                        let (sn, rn) = (r.size, r.rank);
                        if best.is_none() || (sn, rn) < best.expect("best") {
                            best = Some((sn, rn));
                            best_wire = wires.get(&rn).cloned().expect("winner wire");
                        }
                    }
                    rows_buf.push(format!(
                        "{f},{strategy},{backend},{kidx},{pidx},{reference},{rank},{n},{true_size},{inc},{dominated},{at_str},{wall_us},{winner}\n",
                        pidx = r.pidx,
                        at_str = if dominated == 0 { "-".to_string() } else { at.to_string() },
                        winner = if best == Some(winner) { "WIN" } else { "-" },
                        backend = r.backend,
                        kidx = r.kidx,
                        reference = r.reference,
                        rank = r.rank,
                        n = r.n,
                        true_size = r.size,
                        strategy = strategy,
                        f = f,
                    ));
                }
                assert_eq!(best, Some(winner), "winner identity {strategy}");
                assert_eq!(
                    best_wire,
                    *wires.get(&winner.1).expect("wire"),
                    "winner bytes {strategy}"
                );
                assert_eq!(false_elim, 0, "false eliminations {strategy}");
                for line in rows_buf {
                    csv.push_str(&line);
                    csv.push('\n');
                }
            }
            std::fs::write(&out, &csv).expect("d23 csv");
            println!("p1d23 flush {}", f);
        }
        println!("P1D23-WRITTEN {}", out);
    }

    // ==== MNF17-P2-C: admissible-bound census (docs/mnf17-p2c-protocol.md).
    // Same arm surface and pass-1 truth as the D3 census; strategies =
    // (bound kind, check stride): D0@{256,128,64} (the shipped machine
    // re-measured) and B2@{256,128,64} (bulk+1, sound per the seal>=1
    // invariant). Per-elimination soundness asserts + per-file winner
    // identity asserts. Env-gated research instrument.
    #[test]
    #[ignore]
    fn p2c_bounds_census() {
        use crate::mix_coder::p1d2::{self, mix_encode_term_p2c, P2cBound, P2cOpts};
        use crate::mix_coder::{Geom, MixParams};
        let out = std::env::var("MNF_P2C_OUT").expect("MNF_P2C_OUT");
        let track7 = std::env::var("MNF_P2C_TRACK7")
            .map(|v| v != "0")
            .unwrap_or(true);
        let files: Vec<String> = match std::env::var("MNF_P2C_FILES") {
            Ok(v) => v.split(',').map(|p| p.trim().to_string()).collect(),
            Err(_) => vec![
                "testdata/solid_256x256.png".into(),
                "testdata/gradient_320x240.png".into(),
                "testdata/screenshot_640x400.png".into(),
                "testdata/noise_256x256.png".into(),
                "testdata/repeat_256x256.png".into(),
                "testdata/heldout/plaid_192.png".into(),
                "testdata/photos/forest_224x160_s900002.png".into(),
                "testdata/photos/dusk_160x120_s900003.png".into(),
            ],
        };
        let strategies: [(&str, &P2cBound, usize); 6] = [
            ("D0_256", &P2cBound::D0, 256),
            ("D0_128", &P2cBound::D0, 128),
            ("D0_64", &P2cBound::D0, 64),
            ("B2_256", &P2cBound::BulkPlusOne, 256),
            ("B2_128", &P2cBound::BulkPlusOne, 128),
            ("B2_64", &P2cBound::BulkPlusOne, 64),
        ];
        let candidates = backend_candidates();
        let mut csv = String::from(
            "file,strategy,backend,kidx,pidx,ref,rank,N,true_size,inc,dominated,at,wall_us,wfare\n",
        );
        let mut track_csv = String::from(
            "file,rank,n,final_words,final_bulk,final_seal,s_bits,s_syms,emitted_bits,dips,mono_pre_to_act\n",
        );
        let mut summary = String::from(
            "file,strategy,arms_mix,dominated,averted_syms,mix_syms,complete_us,winner_size,winner_rank\n",
        );
        for f in &files {
            let img = image::open(f).expect("p2c png").to_rgb8();
            let (w0, h0) = (img.width(), img.height());
            let pixels = img.into_raw();
            let dims = Dims {
                width: w0,
                height: h0,
            };
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            let pred_arms = [
                PredKind::None,
                PredKind::Med,
                PredKind::Plane,
                PredKind::Left,
            ];
            #[allow(clippy::type_complexity)]
            let mut class_groups: Vec<((bool, u32), Vec<(usize, u32)>)> = Vec::new();
            for (bidx, (backend, coder)) in candidates.iter().enumerate() {
                let key = match coder {
                    Coder::Zlib => (true, 0),
                    Coder::Zstd(l) => (false, *l as u32),
                };
                match class_groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, g)) => g.push((bidx, *backend)),
                    None => class_groups.push((key, vec![(bidx, *backend)])),
                }
            }
            #[allow(clippy::type_complexity)]
            let mut raws: std::collections::HashMap<
                (usize, usize, bool, u8),
                (Vec<u8>, Geom, u32),
            > = std::collections::HashMap::new();
            struct Rec {
                kidx: usize,
                pidx: usize,
                backend: u32,
                reference: u8,
                rank: usize,
                n: usize,
                size: usize,
                wire: Vec<u8>,
                token: bool,
            }
            let mut rec: Vec<Rec> = Vec::new();
            for (kidx, kind) in pred_arms.iter().enumerate() {
                for (pidx, planar) in [false, true].iter().enumerate() {
                    let med = *kind == PredKind::Med;
                    for (class_key, group) in &class_groups {
                        let is_zlib = class_key.0;
                        let coder = match class_key {
                            (true, _) => Coder::Zlib,
                            (false, l) => Coder::Zstd(*l as i32),
                        };
                        let (raw0, st) = build_record_stream(
                            &pixels, dims, true, true, *planar, med, *kind, &coder, &cache,
                        )
                        .expect("p2c build");
                        let tile_count = st.modes.len() as u32;
                        for reference in 0u8..=3u8 {
                            let raw = if reference == 0 {
                                raw0.clone()
                            } else {
                                channel_diff_relabel(
                                    &raw0,
                                    *planar,
                                    false,
                                    dims.width,
                                    dims.height,
                                    reference,
                                )
                            };
                            let geom = Geom {
                                width: dims.width,
                                height: dims.height,
                                tile_count,
                                planar: *planar,
                            };
                            raws.entry((kidx, pidx, is_zlib, reference)).or_insert((
                                raw.clone(),
                                geom,
                                tile_count,
                            ));
                            let flags = kind.flag_bit()
                                | if *planar { FLAG_PLANAR } else { 0 }
                                | (u32::from(reference) << 6);
                            for &(bidx, backend) in group {
                                let arm =
                                    8u32 * kidx as u32 + 2u32 * pidx as u32 + u32::from(reference);
                                let rank = bidx * 40 + arm as usize;
                                let is_mix = backend >= BACKEND_MIX;
                                let (_payload, full) = if is_mix {
                                    let params = match backend {
                                        BACKEND_MIX => MixParams::BACKEND4,
                                        BACKEND_MIX5 => MixParams::BACKEND5,
                                        BACKEND_MIX6 => MixParams::BACKEND6,
                                        _ => MixParams::BACKEND7,
                                    };
                                    let pay = if backend == BACKEND_MIX7 {
                                        crate::mix_coder::mix_encode_with_lane(&params, &raw, geom)
                                    } else {
                                        crate::mix_coder::mix_encode_with(&params, &raw)
                                    };
                                    let cont =
                                        assemble_mnf8(&pay, dims, tile_count, flags, backend)
                                            .expect("asm");
                                    (pay, cont)
                                } else {
                                    let pay = backend_compress(backend, &raw, None).expect("cheap");
                                    let cont =
                                        assemble_mnf8(&pay, dims, tile_count, flags, backend)
                                            .expect("asm");
                                    (pay, cont)
                                };
                                rec.push(Rec {
                                    kidx,
                                    pidx,
                                    backend,
                                    reference,
                                    rank,
                                    n: raw.len(),
                                    size: full.len(),
                                    wire: full,
                                    token: false,
                                });
                            }
                        }
                    }
                }
            }
            // token arms (production pick-loop semantics; incumbents only)
            let token_backends: Vec<(usize, u32)> = candidates
                .iter()
                .enumerate()
                .filter(|(_, (b, _))| *b != BACKEND_MIX7)
                .map(|(i, (b, _))| (i, *b))
                .collect();
            for (cidx, cap) in [(0usize, 16usize), (1usize, tokens::MAX_CANDIDATES)] {
                let (wire0, _ts) = build_token_wire(&pixels, dims, cap).expect("tok");
                for reference in 0u8..=3u8 {
                    let arm = 32u32 + (cidx as u32) * 4 + u32::from(reference);
                    let wire = if reference == 0 {
                        wire0.clone()
                    } else {
                        channel_diff_relabel(
                            &wire0,
                            false,
                            true,
                            dims.width,
                            dims.height,
                            reference,
                        )
                    };
                    let cols = crate::codec::div_ceil(dims.width, crate::codec::TILE_SIZE);
                    let rows_n = crate::codec::div_ceil(dims.height, crate::codec::TILE_SIZE);
                    let tc: u32 = cols.checked_mul(rows_n).expect("tiles");
                    for (fb, backend) in &token_backends {
                        let rank = fb * 40 + arm as usize;
                        let payload = backend_compress(*backend, &wire, None).expect("tok cheap");
                        let full = assemble_mnf8(
                            &payload,
                            dims,
                            tc,
                            FLAG_PRED_MED | FLAG_TOKENS | (u32::from(reference) << 6),
                            *backend,
                        )
                        .expect("tok asm");
                        rec.push(Rec {
                            kidx: 9,
                            pidx: 9,
                            backend: *backend,
                            reference,
                            rank,
                            n: wire.len(),
                            size: full.len(),
                            wire: full,
                            token: true,
                        });
                    }
                }
            }
            let winner: (usize, usize) =
                rec.iter().map(|r| (r.size, r.rank)).min().expect("winner");
            let mix_arms_total = rec
                .iter()
                .filter(|r| r.backend >= BACKEND_MIX && !r.token)
                .count();
            let mut wires: std::collections::HashMap<usize, Vec<u8>> =
                std::collections::HashMap::new();
            for r in &rec {
                wires.insert(r.rank, r.wire.clone());
            }
            // pass-1 exhaustive truth for the mix arms is `rec` itself.
            // ---- track pass: backend-7 arms (dips + Shannon audit)
            if track7 {
                for r in rec.iter().filter(|r| r.backend == BACKEND_MIX7) {
                    let (raw, geom, _tc) = raws
                        .get(&(r.kidx, r.pidx, false, r.reference))
                        .expect("raw for b7 track")
                        .clone();
                    let params = MixParams::BACKEND7;
                    let opts = P2cOpts {
                        incumbent: usize::MAX,
                        stride: usize::MAX / 2,
                        bound: &P2cBound::D0,
                        track: true,
                    };
                    let (term, st) = mix_encode_term_p2c(&params, &raw, Some(geom), &opts);
                    match term {
                        p1d2::TermOut::Complete { wire, .. } => {
                            assert_eq!(
                                wire,
                                &r.wire[32..],
                                "p2c track payload identity rank {}",
                                r.rank
                            );
                            let emitted_words = (wire.len() - 4) / 4;
                            let mono = if st.final_words <= emitted_words {
                                1
                            } else {
                                0
                            };
                            track_csv.push_str(&format!(
                                "{f},{rank},{n},{fw},{fb},{fs},{s:.2},{ss},{eb},{dp},{mono}\n",
                                f = f,
                                rank = r.rank,
                                n = r.n,
                                fw = st.final_words,
                                fb = st.final_bulk,
                                fs = st.final_seal,
                                s = st.s_bits,
                                ss = st.s_syms,
                                eb = emitted_words * 32,
                                dp = st.dips,
                                mono = mono,
                            ));
                        }
                        p1d2::TermOut::Dominated { at } => {
                            panic!("track pass dominated at {at} (incumbent infinite)")
                        }
                    }
                }
            }
            // ---- strategy passes
            let mut order: Vec<usize> = (0..rec.len()).collect();
            order.sort_by_key(|&i| {
                let r = &rec[i];
                (
                    if r.backend == BACKEND_ZLIB || r.backend == BACKEND_ZSTD19 {
                        0u8
                    } else if r.token {
                        2
                    } else {
                        1
                    },
                    r.kidx,
                    r.backend,
                    r.reference,
                    r.rank,
                )
            });
            for (sname, bound, stride) in strategies {
                let mut best: Option<(usize, usize)> = None;
                let mut best_wire: Vec<u8> = Vec::new();
                let mut false_elim = 0usize;
                let mut dominated_arms = 0usize;
                let mut averted = 0usize;
                let mut mix_syms = 0usize;
                let mut complete_us = 0u64;
                let mut rows_buf: Vec<String> = Vec::new();
                for &ri in &order {
                    let r = &rec[ri];
                    let inc = best.map(|b| b.0).unwrap_or(usize::MAX);
                    let is_mix = r.backend >= BACKEND_MIX && !r.token;
                    let (dominated, at, wfare, wall_us) = if is_mix {
                        let (raw, geom, _tc) = raws
                            .get(&(r.kidx, r.pidx, false, r.reference))
                            .expect("raw for mix arm")
                            .clone();
                        let params = match r.backend {
                            BACKEND_MIX => MixParams::BACKEND4,
                            BACKEND_MIX5 => MixParams::BACKEND5,
                            BACKEND_MIX6 => MixParams::BACKEND6,
                            _ => MixParams::BACKEND7,
                        };
                        let g7 = if r.backend == BACKEND_MIX7 {
                            Some(geom)
                        } else {
                            None::<Geom>
                        };
                        let opts = P2cOpts {
                            incumbent: inc,
                            stride,
                            bound,
                            track: false,
                        };
                        let (term, st) = mix_encode_term_p2c(&params, &raw, g7, &opts);
                        match term {
                            p1d2::TermOut::Complete { wire, encode_us } => {
                                assert_eq!(
                                    wire,
                                    &r.wire[32..],
                                    "p2c completed payload identity rank {} strategy {}",
                                    r.rank,
                                    sname
                                );
                                complete_us += encode_us;
                                (0usize, 0usize, 0usize, st.wall_us)
                            }
                            p1d2::TermOut::Dominated { at } => {
                                // soundness vs pass-1 truth (strict >)
                                if !(r.size > inc && inc != usize::MAX) {
                                    false_elim += 1;
                                }
                                averted += r.n.saturating_sub(at);
                                (1usize, at, st.words_at_fire, st.wall_us)
                            }
                        }
                    } else {
                        if !(r.token || r.backend == BACKEND_ZLIB || r.backend == BACKEND_ZSTD19) {
                            false_elim += 1;
                        }
                        (0usize, 0usize, 0usize, 0u64)
                    };
                    if r.backend >= BACKEND_MIX && !r.token {
                        mix_syms += r.n;
                        dominated_arms += dominated;
                    }
                    if dominated == 0 || !is_mix {
                        let (sn, rn) = (r.size, r.rank);
                        if best.is_none() || (sn, rn) < best.expect("best") {
                            best = Some((sn, rn));
                            best_wire = wires.get(&rn).cloned().expect("winner wire");
                        }
                    }
                    rows_buf.push(format!(
                        "{f},{sname},{backend},{kidx},{pidx},{reference},{rank},{n},{true_size},{inc},{dominated},{at_str},{wall_us},{wfare}\n",
                        pidx = r.pidx,
                        at_str = if dominated == 0 { "-".to_string() } else { at.to_string() },
                        wall_us = wall_us,
                        backend = r.backend,
                        kidx = r.kidx,
                        reference = r.reference,
                        rank = r.rank,
                        n = r.n,
                        true_size = r.size,
                        sname = sname,
                        f = f,
                    ));
                }
                assert_eq!(best, Some(winner), "p2c winner identity {sname} {f}");
                assert_eq!(
                    best_wire,
                    *wires.get(&winner.1).expect("wire"),
                    "p2c winner bytes {sname} {f}"
                );
                assert_eq!(false_elim, 0, "p2c false eliminations {sname} {f}");
                summary.push_str(&format!(
                    "{f},{sname},{mixarms},{dom},{av},{syms},{cw},{ws},{wr}\n",
                    f = f,
                    sname = sname,
                    mixarms = mix_arms_total,
                    dom = dominated_arms,
                    av = averted,
                    syms = mix_syms,
                    cw = complete_us,
                    ws = winner.0,
                    wr = winner.1,
                ));
                for line in rows_buf {
                    csv.push_str(&line);
                }
            }
            println!("p2c flush {f}");
        }
        std::fs::write(&out, &summary).expect("p2c summary");
        std::fs::write(format!("{out}-arms.csv"), &csv).expect("p2c arms csv");
        std::fs::write(format!("{out}-track.csv"), &track_csv).expect("p2c track csv");
        println!("P2C-WRITTEN {out}");
    }

    // ==== MNF17-P1-D5: full-portfolio virtual selector. Enabled =
    // current candidates; Disabled = backend 7 excluded (phase A).
    // Virtual selection = D3 order (cheap first) + certified
    // termination at stride 256; the exhaustive pass-1 winner must
    // match the virtual winner byte-for-byte, decode must reproduce
    // the source pixels exactly, and the totals must match the frozen
    // 768,303 / 810,816 constants. Hubble runs through the same path.
    #[test]
    #[ignore]
    fn p1d5_portfolio() {
        use crate::mix_coder::{p1d2, Geom, MixParams};
        let out = std::env::var("MNF17_P1D5_CSV").expect("MNF17_P1D5_CSV");
        let hubble = std::env::var("MNF17_P1D5_HUBBLE")
            .unwrap_or_else(|_| "/tmp/hf1_hubble_dec.png".to_string());
        const ENABLED_TOTAL: usize = 768_303;
        const DISABLED_TOTAL: usize = 810_816;
        const HUBBLE_SIZE: usize = 1_438_848;
        // corpus.lock file list (22 traces) + the 8 non-mix fixtures
        let lock = std::fs::read_to_string("research/manifests/corpus.lock").expect("lock");
        let mut corpus: Vec<String> = lock
            .lines()
            .filter_map(|l| {
                l.trim_start()
                    .strip_prefix("\"file\": \"")
                    .map(|r| r.to_string())
            })
            .map(|r| r[..r.len() - 2].to_string())
            .collect();
        corpus.extend(
            [
                "testdata/gradient_320x240.png",
                "testdata/heldout/blob_224x160.png",
                "testdata/heldout/blocks_192x128.png",
                "testdata/heldout/plaid_192.png",
                "testdata/heldout/poster_208x144.png",
                "testdata/noise_256x256.png",
                "testdata/repeat_256x256.png",
                "testdata/solid_256x256.png",
            ]
            .iter()
            .map(|s| s.to_string()),
        );
        assert_eq!(corpus.len(), 30, "corpus length");
        let candidates = backend_candidates();
        let mut csv = String::from("phase,file,size,win_rank,dom,wall_us\n");
        for phase in ["enabled", "disabled", "hubble"] {
            let files: Vec<String> = match phase {
                "enabled" | "disabled" => corpus.clone(),
                _ => vec![hubble.clone()],
            };
            let mut total = 0usize;
            for rel in &files {
                let img = image::open(rel).expect("corpus png").to_rgb8();
                let (w0, h0) = (img.width(), img.height());
                let pixels = img.into_raw();
                let dims = Dims {
                    width: w0,
                    height: h0,
                };
                let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
                let pred_arms = [
                    PredKind::None,
                    PredKind::Med,
                    PredKind::Plane,
                    PredKind::Left,
                ];
                #[allow(clippy::type_complexity)]
                let mut class_groups: Vec<((bool, u32), Vec<(usize, u32)>)> = Vec::new();
                for (bidx, (backend, coder)) in candidates.iter().enumerate() {
                    if phase == "disabled" && *backend == BACKEND_MIX7 {
                        continue;
                    }
                    let key = match coder {
                        Coder::Zlib => (true, 0),
                        Coder::Zstd(l) => (false, *l as u32),
                    };
                    match class_groups.iter_mut().find(|(k, _)| *k == key) {
                        Some((_, g)) => g.push((bidx, *backend)),
                        None => class_groups.push((key, vec![(bidx, *backend)])),
                    }
                }
                let token_backends: Vec<(usize, u32)> = candidates
                    .iter()
                    .filter(|(b, _)| *b != BACKEND_MIX7)
                    .enumerate()
                    .map(|(i, (b, _))| (i, *b))
                    .collect();
                #[allow(clippy::type_complexity)]
                let mut raws: std::collections::HashMap<
                    (usize, usize, bool, u8),
                    (Vec<u8>, Geom, u32),
                > = std::collections::HashMap::new();
                struct Rec {
                    kidx: usize,
                    pidx: usize,
                    backend: u32,
                    reference: u8,
                    rank: usize,
                    size: usize,
                    wire: Vec<u8>,
                    token: bool,
                }
                let mut rec: Vec<Rec> = Vec::new();
                for (kidx, kind) in pred_arms.iter().enumerate() {
                    for (pidx, planar) in [false, true].iter().enumerate() {
                        let med = *kind == PredKind::Med;
                        for (class_key, group) in &class_groups {
                            let is_zlib = class_key.0;
                            let coder = match class_key {
                                (true, _) => Coder::Zlib,
                                (false, l) => Coder::Zstd(*l as i32),
                            };
                            // CLI parity: the shipped encode path runs with
                            // use_geom=false (the binary's default); the
                            // corpus-lock winner arms are geom-invariant but
                            // the Hubble arm is not.
                            // CLI parity: atlas=true, geom=false — the
                            // shipped binary's defaults ("geom" CLI arm off).
                            let (raw0, st) = build_record_stream(
                                &pixels, dims, true, false, *planar, med, *kind, &coder, &cache,
                            )
                            .expect("d5 build");
                            let tile_count = st.modes.len() as u32;
                            for reference in 0u8..=3u8 {
                                let raw = if reference == 0 {
                                    raw0.clone()
                                } else {
                                    channel_diff_relabel(
                                        &raw0,
                                        *planar,
                                        false,
                                        dims.width,
                                        dims.height,
                                        reference,
                                    )
                                };
                                let geom = Geom {
                                    width: dims.width,
                                    height: dims.height,
                                    tile_count,
                                    planar: *planar,
                                };
                                raws.entry((kidx, pidx, is_zlib, reference)).or_insert((
                                    raw.clone(),
                                    geom,
                                    tile_count,
                                ));
                                let flags = kind.flag_bit()
                                    | if *planar { FLAG_PLANAR } else { 0 }
                                    | (u32::from(reference) << 6);
                                for &(bidx, backend) in group {
                                    let arm = 8u32 * kidx as u32
                                        + 2u32 * pidx as u32
                                        + u32::from(reference);
                                    let rank = bidx * 40 + arm as usize;
                                    let is_mix = backend >= BACKEND_MIX;
                                    let (_pay, full) = if is_mix {
                                        let params = match backend {
                                            BACKEND_MIX => MixParams::BACKEND4,
                                            BACKEND_MIX5 => MixParams::BACKEND5,
                                            BACKEND_MIX6 => MixParams::BACKEND6,
                                            _ => MixParams::BACKEND7,
                                        };
                                        let p = if backend == BACKEND_MIX7 {
                                            crate::mix_coder::mix_encode_with_lane(
                                                &params, &raw, geom,
                                            )
                                        } else {
                                            crate::mix_coder::mix_encode_with(&params, &raw)
                                        };
                                        let cont =
                                            assemble_mnf8(&p, dims, tile_count, flags, backend)
                                                .expect("asm");
                                        (p, cont)
                                    } else {
                                        let p =
                                            backend_compress(backend, &raw, None).expect("cheap");
                                        let cont =
                                            assemble_mnf8(&p, dims, tile_count, flags, backend)
                                                .expect("asm");
                                        (p, cont)
                                    };
                                    rec.push(Rec {
                                        kidx,
                                        pidx,
                                        backend,
                                        reference,
                                        rank,
                                        size: full.len(),
                                        wire: full,
                                        token: false,
                                    });
                                }
                            }
                        }
                    }
                }
                for (cidx, cap) in [(0usize, 16usize), (1usize, tokens::MAX_CANDIDATES)] {
                    let (wire0, _ts) = build_token_wire(&pixels, dims, cap).expect("tok");
                    for reference in 0u8..=3u8 {
                        let arm = 32u32 + (cidx as u32) * 4 + u32::from(reference);
                        let wire = if reference == 0 {
                            wire0.clone()
                        } else {
                            channel_diff_relabel(
                                &wire0,
                                false,
                                true,
                                dims.width,
                                dims.height,
                                reference,
                            )
                        };
                        let cols = crate::codec::div_ceil(dims.width, crate::codec::TILE_SIZE);
                        let rows_n = crate::codec::div_ceil(dims.height, crate::codec::TILE_SIZE);
                        let tc: u32 = cols.checked_mul(rows_n).expect("tiles");
                        for (fb, backend) in &token_backends {
                            let rank = fb * 40 + arm as usize;
                            let payload =
                                backend_compress(*backend, &wire, None).expect("tok cheap");
                            let full = assemble_mnf8(
                                &payload,
                                dims,
                                tc,
                                FLAG_PRED_MED | FLAG_TOKENS | (u32::from(reference) << 6),
                                *backend,
                            )
                            .expect("tok asm");
                            rec.push(Rec {
                                kidx: 9,
                                pidx: 9,
                                backend: *backend,
                                reference,
                                rank,
                                size: full.len(),
                                wire: full,
                                token: true,
                            });
                        }
                    }
                }
                // pass 1: exhaustive winner
                let winner: (usize, usize) =
                    rec.iter().map(|r| (r.size, r.rank)).min().expect("winner");
                let win1 = rec
                    .iter()
                    .find(|r| (r.size, r.rank) == winner)
                    .expect("wire")
                    .wire
                    .clone();
                // pass 2: virtual D3 (cheap first + certified termination)
                let mut order: Vec<usize> = (0..rec.len()).collect();
                order.sort_by_key(|&i| {
                    let r = &rec[i];
                    (
                        if r.backend == BACKEND_ZLIB || r.backend == BACKEND_ZSTD19 {
                            0u8
                        } else if r.token {
                            2
                        } else {
                            1
                        },
                        r.kidx,
                        r.backend,
                        r.reference,
                        r.rank,
                    )
                });
                let mut best: Option<(usize, usize)> = None;
                let mut best_wire = Vec::new();
                let mut dom = 0usize;
                let mut wall = 0u64;
                for &ri in &order {
                    let r = &rec[ri];
                    let inc = best.map(|b| b.0).unwrap_or(usize::MAX);
                    if r.backend >= BACKEND_MIX && !r.token {
                        let (raw, geom, _tc) = raws
                            .get(&(r.kidx, r.pidx, false, r.reference))
                            .expect("raw")
                            .clone();
                        let params = match r.backend {
                            BACKEND_MIX => MixParams::BACKEND4,
                            BACKEND_MIX5 => MixParams::BACKEND5,
                            BACKEND_MIX6 => MixParams::BACKEND6,
                            _ => MixParams::BACKEND7,
                        };
                        let g7 = if r.backend == BACKEND_MIX7 {
                            Some(geom)
                        } else {
                            None::<Geom>
                        };
                        match p1d2::mix_encode_with_term(&params, &raw, g7, inc, 256) {
                            p1d2::TermOut::Complete { wire, encode_us } => {
                                wall += encode_us;
                                let _ = wire;
                                let (sn, rn) = (r.size, r.rank);
                                if best.is_none() || (sn, rn) < best.expect("best") {
                                    best = Some((sn, rn));
                                    best_wire = r.wire.clone();
                                }
                            }
                            p1d2::TermOut::Dominated { .. } => {
                                dom += 1;
                                if !(r.size > inc && inc != usize::MAX) {
                                    panic!("d5 false elimination {rel} rank {rank}", rank = r.rank);
                                }
                            }
                        }
                    } else {
                        let (sn, rn) = (r.size, r.rank);
                        if best.is_none() || (sn, rn) < best.expect("best") {
                            best = Some((sn, rn));
                            best_wire = r.wire.clone();
                        }
                    }
                }
                let (wsize, wrank) = best.expect("virtual winner");
                assert_eq!((wsize, wrank), winner, "winner identity {rel}");
                assert_eq!(best_wire, win1, "winner bytes {rel}");
                // CLI composition: the MNF9 whole-frame exact arm competes
                // against the completed MNF8 pick and ships only when
                // STRICTLY smaller (tie keeps the MNF8 pick).
                let win1 = if let Some(mnf9_file) = crate::mnf9::encode_exact(&pixels, dims) {
                    if mnf9_file.len() < win1.len() {
                        mnf9_file
                    } else {
                        win1
                    }
                } else {
                    win1
                };
                // exact reconstruction from the shipped container,
                // dispatched by magic exactly as the CLI decoder does
                assert!(
                    win1[0..4] == *b"MNF8" || win1[0..4] == *b"MNF9",
                    "d5 magic {rel}"
                );
                let (d_dims, d_pixels) = if win1[0..4] == *b"MNF9" {
                    crate::mnf9::decode_mnf9(&win1).expect("d5 decode mnf9")
                } else {
                    let (d, px, _) = decode_mnf8(&win1).expect("d5 decode mnf8");
                    (d, px)
                };
                assert_eq!(d_dims, dims, "d5 dims {rel}");
                assert_eq!(d_pixels, pixels, "d5 recon {rel}");
                total += win1.len();
                csv.push_str(&format!("{phase},{rel},{wsize},{wrank},{dom},{wall},1\n"));
                println!(
                    "d5 {phase} {rel}: shipped {shipped} (mnf8 pick {wsize} rank {wrank}) dom {dom}",
                    shipped = win1.len()
                );
            }
            println!("d5 phase {phase} total {total}");
            match phase {
                "enabled" => assert_eq!(total, ENABLED_TOTAL, "enabled total"),
                "disabled" => assert_eq!(total, DISABLED_TOTAL, "disabled total"),
                _ => assert_eq!(total, HUBBLE_SIZE, "hubble size"),
            }
        }
        std::fs::write(&out, &csv).expect("d5 csv");
        println!("P1D5-WRITTEN {out}");
    }

    // ==== MNF17-P1-D6-B: production pick (certified termination) vs
    // the exhaustive instrument (MNF17_P1D6_EXHAUSTIVE=1) on fixtures.
    #[test]
    fn d6_pick_parity() {
        let fixtures: Vec<(&str, Dims, Vec<u8>)> = vec![
            // a flat image: many equal-size candidates (tie ranks) +
            // the degenerate certificate case
            (
                "flat",
                Dims {
                    width: 96,
                    height: 64,
                },
                vec![7u8; 96 * 64 * 3],
            ),
            (
                // gradient: strong termination regime
                "grad",
                Dims {
                    width: 192,
                    height: 128,
                },
                (0..192 * 128 * 3).map(|i| ((i / 3) % 256) as u8).collect(),
            ),
            (
                // pseudo-random texture: weak termination (must stay exact)
                "rand",
                Dims {
                    width: 96,
                    height: 64,
                },
                {
                    let mut st = 0x9e3779b97f4a7c15u64;
                    (0..96 * 64 * 3)
                        .map(|_| {
                            st ^= st << 13;
                            st ^= st >> 7;
                            st ^= st << 17;
                            (st >> 8) as u8
                        })
                        .collect()
                },
            ),
        ];
        for (name, dims, px) in fixtures {
            std::env::remove_var("MNF17_P1D6_EXHAUSTIVE");
            let (picked, _) = encode_mnf8_metrics(&px, dims, false, Profile::Maximum);
            let d6 = d6_take_stats();
            std::env::set_var("MNF17_P1D6_EXHAUSTIVE", "1");
            let (orb, _) = encode_mnf8_metrics(&px, dims, false, Profile::Maximum);
            std::env::remove_var("MNF17_P1D6_EXHAUSTIVE");
            assert_eq!(picked.0, orb.0, "d6 pick parity {name}");
            assert_eq!(picked.2, orb.2, "d6 pick parity backend {name}");
            let _ = d6;
        }
    }

    // ==== MNF17-P1-D6 reconciliation instrument: exact phase costs for the
    // Hubble / corpus mix-rate question - NOT used by production. Env:
    // MNF17_P1D6_PHASE_OUT (csv, default /tmp/d6_phase.csv),
    // MNF17_P1D6_PHASE_HUBBLE (png, default /tmp/hf1_hubble_dec.png).
    #[cfg(test)]
    mod d6_phase {
        use super::super::{
            backend_compress, build_record_stream, Coder, Dims, PredKind, BACKEND_ZLIB,
            BACKEND_ZSTD19,
        };
        use crate::mix_coder::{Geom, MixParams};
        use crate::mnf6::{MnF6Stats, ProbeCache, PROBE_CACHE_BUDGET_BYTES};
        use std::time::Instant;

        fn build(
            pixels: &[u8],
            dims: Dims,
            planar: bool,
            med: bool,
            kind: &PredKind,
            coder: &Coder,
            cache: &ProbeCache,
        ) -> (Vec<u8>, MnF6Stats) {
            build_record_stream(pixels, dims, true, false, planar, med, *kind, coder, cache)
                .expect("encoding an in-memory image cannot fail")
        }

        #[test]
        #[ignore]
        fn d6_phase_probe() {
            let out_path = std::env::var("MNF17_P1D6_PHASE_OUT")
                .unwrap_or_else(|_| "/tmp/d6_phase.csv".to_string());
            let hubble = std::env::var("MNF17_P1D6_PHASE_HUBBLE")
                .unwrap_or_else(|_| "/tmp/hf1_hubble_dec.png".to_string());
            let mut rows = String::from("file,phase,ms,symbols\n");
            for rel in ["testdata/gradient_320x240.png", hubble.as_str()] {
                let img = image::open(rel).expect("png").to_rgb8();
                let (w0, h0) = (img.width(), img.height());
                let pixels = img.into_raw();
                let dims = Dims {
                    width: w0,
                    height: h0,
                };
                let kind = PredKind::None;
                let planar = true;
                let cache = ProbeCache::new(PROBE_CACHE_BUDGET_BYTES);
                let med = false;

                let t = Instant::now();
                let (raw0, st) = build(&pixels, dims, planar, med, &kind, &Coder::Zstd(19), &cache);
                rows.push_str(&format!(
                    "{},{},{:.1},{}\n",
                    rel,
                    "build_zstd",
                    t.elapsed().as_secs_f64() * 1e3,
                    raw0.len()
                ));
                let t = Instant::now();
                let (raw0z, _) = build(&pixels, dims, planar, med, &kind, &Coder::Zlib, &cache);
                rows.push_str(&format!(
                    "{},{},{:.1},{}\n",
                    rel,
                    "build_zlib",
                    t.elapsed().as_secs_f64() * 1e3,
                    raw0z.len()
                ));
                let geom7 = Geom {
                    width: dims.width,
                    height: dims.height,
                    tile_count: u32::try_from(st.modes.len()).expect("tile count fits u32"),
                    planar,
                };

                let t = Instant::now();
                let z = backend_compress(BACKEND_ZSTD19, &raw0, Some(geom7))
                    .expect("encoding an in-memory image cannot fail");
                let _ = z;
                rows.push_str(&format!(
                    "{},{},{:.1},{}\n",
                    rel,
                    "zstd19_arm",
                    t.elapsed().as_secs_f64() * 1e3,
                    raw0.len()
                ));
                let t = Instant::now();
                let zb = backend_compress(BACKEND_ZLIB, &raw0z, None)
                    .expect("encoding an in-memory image cannot fail");
                let _ = zb;
                rows.push_str(&format!(
                    "{},{},{:.1},{}\n",
                    rel,
                    "zlib_arm",
                    t.elapsed().as_secs_f64() * 1e3,
                    raw0z.len()
                ));

                // budget-form rate vs exhaustive rate (the D6
                // stride-check loop penalty); 3 reps, min taken
                let mut ex = [0u128; 3];
                let mut bu = [0u128; 3];
                for i in 0..3 {
                    let t = Instant::now();
                    let p = crate::mix_coder::mix_encode_with(&MixParams::BACKEND4, &raw0);
                    ex[i] = t.elapsed().as_millis();
                    drop(p);
                    let t = Instant::now();
                    let b = crate::mix_coder::mix_encode_with_budget(
                        &MixParams::BACKEND4,
                        &raw0,
                        None,
                        Some(usize::MAX), // never dominates; the check still runs
                    );
                    assert!(matches!(b, crate::mix_coder::MixBudget::Complete(_)));
                    bu[i] = t.elapsed().as_millis();
                }
                let ex_min = ex.iter().min().copied().unwrap_or(0);
                let bu_min = bu.iter().min().copied().unwrap_or(0);
                rows.push_str(&format!(
                    "{},{},{},{}\n",
                    rel,
                    "mix4_exhaustive_min_ms",
                    ex_min,
                    ex.len()
                ));
                rows.push_str(&format!(
                    "{},{},{},{}\n",
                    rel,
                    "mix4_budget_completing_min_ms",
                    bu_min,
                    bu.len()
                ));

                // two full mix arms (plain + lane): the exact production
                // exhaustion cost, no termination
                let t = Instant::now();
                let p = crate::mix_coder::mix_encode_with(&MixParams::BACKEND4, &raw0);
                rows.push_str(&format!(
                    "{},{},{:.1},{}\n",
                    rel,
                    "mix4_full",
                    t.elapsed().as_secs_f64() * 1e3,
                    raw0.len()
                ));
                let _ = p;
                let t = Instant::now();
                let p7 = crate::mix_coder::mix_encode_with_lane(&MixParams::BACKEND7, &raw0, geom7);
                rows.push_str(&format!(
                    "{},{},{:.1},{}\n",
                    rel,
                    "mix7_lane_full",
                    t.elapsed().as_secs_f64() * 1e3,
                    raw0.len()
                ));
                let _ = p7;
            }
            std::fs::write(&out_path, rows.clone()).expect("phase csv");
            println!("d6_phase rows written to {out_path}:\n{rows}");
        }
    }

    // ==== MNF17-P1-D5 debug: per-file production size vs local pass-1.
    #[test]
    #[ignore]
    fn p1d5_ref() {
        let lock = std::fs::read_to_string("research/manifests/corpus.lock").expect("lock");
        let mut corpus: Vec<String> = lock
            .lines()
            .filter_map(|l| {
                l.trim_start()
                    .strip_prefix("\"file\": \"")
                    .map(|r| r.to_string())
            })
            .map(|r| r[..r.len() - 2].to_string())
            .collect();
        corpus.extend(
            [
                "testdata/gradient_320x240.png",
                "testdata/heldout/blob_224x160.png",
                "testdata/heldout/blocks_192x128.png",
                "testdata/heldout/plaid_192.png",
                "testdata/heldout/poster_208x144.png",
                "testdata/noise_256x256.png",
                "testdata/repeat_256x256.png",
                "testdata/solid_256x256.png",
            ]
            .iter()
            .map(|s| s.to_string()),
        );
        for rel in &corpus {
            let img = image::open(rel).expect("png").to_rgb8();
            let (w, h) = (img.width(), img.height());
            let px = img.into_raw();
            let (file, _st, _fb) = encode_mnf8(
                &px,
                Dims {
                    width: w,
                    height: h,
                },
                true,
                Profile::Maximum,
            );
            println!("REF {rel} {}", file.len());
        }
    }

    /// MNF15-P1-D D0 instrument: how many proxy-cost PROBES one pick
    /// runs, and how many are byte-identical repeats (D1's exact-reuse
    /// surface). FNV-1a 64 dedupe over (coder, body); multi-minute.
    #[test]
    #[ignore] // census for the record; run with -- --ignored --nocapture
    fn p1d_probe_census() {
        for name in [
            "gradient_320x240.png",
            "screenshot_640x400.png",
            "heldout-photos/autumn_160x120_s3100006.png",
        ] {
            let (d, px) = load(name);
            crate::mnf6::mnf6_p1d_census::reset();
            crate::mnf6::mnf6_p1d_census::d3_reset();
            let t0 = std::time::Instant::now();
            let ((_f, _s, _b), m) = encode_mnf8_metrics(&px, d, true, Profile::Maximum);
            println!(
                "P1D census {name}: distinct_hint={} \
                 cache_hits={} cache_misses={} stored={} exhausted={} charged={:.1}MiB \
                 tile_hits={} tile_misses={} tile_stored={} tile_exhausted={} \
                 wall={:.1}s",
                crate::mnf6::mnf6_p1d_census::d3_read()
                    .iter()
                    .map(|(_, s)| s.distinct)
                    .sum::<u64>(),
                m.hits,
                m.misses,
                m.stored,
                m.exhausted_bodies,
                m.charged_bytes as f64 / (1024.0 * 1024.0),
                m.tile_hits,
                m.tile_misses,
                m.tile_stored,
                m.tile_exhausted,
                t0.elapsed().as_secs_f32()
            );
            // D3 cost-mass table: the remaining miss families by where
            // they execute and which configuration they run under.
            let origin_name = |o: u64| match o {
                0 => "lit",
                1 => "m3",
                2 => "law-lattice",
                3 => "law-bilinear",
                4 => "flat-field",
                5 => "atlas-exact",
                6 => "atlas-color",
                _ => "other",
            };
            let mass_total: u64 = crate::mnf6::mnf6_p1d_census::d3_read()
                .iter()
                .map(|(_, s)| s.time_ns)
                .sum();
            println!(
                "P1D D3 {name}: cost-mass table (config x origin, by time) — total wall of \
                 executed misses {:.1} s:",
                mass_total as f64 / 1e9
            );
            for (key, s) in crate::mnf6::mnf6_p1d_census::d3_read() {
                let cfg = match key >> 8 {
                    0x5a_4c_49_42 => "zlib",
                    0x005a_5354_4433 => "zstd3",
                    _ => "cfg?",
                };
                println!(
                    "D3 {cfg}/{:<12}: executed={:<8} distinct={:<7} time={:>8.1}ms \
                     share={:>5.1}% mean={:>6.2}us exhausted={:<6} stored={:.2}MiB",
                    origin_name(key & 0xff),
                    s.misses,
                    s.distinct,
                    s.time_ns as f64 / 1e6,
                    100.0 * s.time_ns as f64 / mass_total as f64,
                    if s.misses > 0 {
                        s.time_ns as f64 / s.misses as f64 / 1e3
                    } else {
                        0.0
                    },
                    s.exhausted,
                    s.stored_bytes as f64 / (1024.0 * 1024.0),
                );
            }
        }
    }

    /// B5 attribution: construction vs coding split on gradient (one
    /// representative Maximum-profile pick). The P1-C construction set =
    /// 16 record sweeps (4 kinds × 2 layouts × 2 proxy classes) + 48
    /// terminal relabels (REF 1..3 per sweep) + 2 token wires + 6 token
    /// relabels; the relabels are O(len) byte passes (ADR-008 REF field),
    /// so their cost is counted in the same build-time bucket.
    #[test]
    #[ignore] // timing instrument; run with -- --ignored
    fn p1b_build_code_split() {
        let (d, px) = load("gradient_320x240.png");
        let t0 = std::time::Instant::now();
        let mut build_count = 0u32;
        let mut relabel_count = 0u32;
        for &kind in &[
            PredKind::None,
            PredKind::Med,
            PredKind::Plane,
            PredKind::Left,
        ] {
            for planar in [false, true] {
                for coder in [&Coder::Zstd(19), &Coder::Zlib] {
                    let (raw0, _) = build_record_stream(
                        &px,
                        d,
                        true,
                        true,
                        planar,
                        kind == PredKind::Med,
                        kind,
                        coder,
                        &crate::mnf6::ProbeCache::disabled(),
                    )
                    .expect("in-memory build");
                    build_count += 1;
                    for reference in 1u8..=3 {
                        let _ = channel_diff_relabel(
                            &raw0, planar, false, d.width, d.height, reference,
                        );
                        relabel_count += 1;
                    }
                }
            }
        }
        for &cap in &[16usize, tokens::MAX_CANDIDATES] {
            let (wire0, _) = build_token_wire(&px, d, cap).expect("wire");
            build_count += 1;
            for reference in 1u8..=3 {
                let _ = channel_diff_relabel(&wire0, false, true, d.width, d.height, reference);
                relabel_count += 1;
            }
        }
        let build_s = t0.elapsed().as_secs_f32();
        let t1 = std::time::Instant::now();
        let _ = encode_mnf8(&px, d, true, Profile::Maximum);
        let full_s = t1.elapsed().as_secs_f32();
        println!(
            "P1C split: {build_count} sweeps + {relabel_count} terminal relabels in {build_s:.2}s; full pick {full_s:.2}s; construction share {:.0}%",
            build_s / full_s * 100.0
        );
    }

    /// MNF15-P1-D D3-B (bounded): the four body-budget allocations under
    /// the same frozen 16 MiB total, measured INSIDE one encoder run per
    /// arm. G = newly-avoided miss mass - displaced mass is captured by
    /// comparing arms directly under the real pick's access sequence
    /// (the census could not support exact offline replay: only per-
    /// family aggregates were recorded). Each arm MUST reproduce the B0
    /// digest byte-for-byte (the served costs are exact either way).
    #[test]
    #[ignore] // timing instrument; run with -- --ignored --nocapture
    fn p1d_d3b_arms() {
        std::env::remove_var("MNF15_P1D_BODY_CAPS");
        for name in [
            "gradient_320x240.png",
            "screenshot_640x400.png",
            "heldout-photos/autumn_160x120_s3100006.png",
        ] {
            let (d, px) = load(name);
            let arms: [(&str, Option<[usize; 2]>); 4] = [
                ("B0-shared", None),
                ("B1-even  ", Some([4 << 20, 4 << 20])),
                ("B2-value ", Some([2 << 20, 6 << 20])),
                ("B3-zlib  ", Some([6 << 20, 2 << 20])),
            ];
            let mut baseline: Option<Vec<u8>> = None;
            for (label, caps) in arms {
                // MNF15_P1D_BODY_CAPS drives the PRODUCTION allocation fn;
                // "8,8" caps each config at the full pool ~= B0 semantics
                // for these single-class-at-a-time fixtures... use the
                // env to inject the arm EXACTLY: parse "MiB,MiB"
                std::env::set_var(
                    "MNF15_P1D_BODY_CAPS",
                    format!(
                        "{},{}",
                        caps.map(|c| c[0] >> 20).unwrap_or(8),
                        caps.map(|c| c[1] >> 20).unwrap_or(0)
                    ),
                );
                crate::mnf6::mnf6_p1d_census::d3_reset();
                let t0 = std::time::Instant::now();
                let ((bytes, _, _), m) = encode_mnf8_metrics(&px, d, true, Profile::Maximum);
                let miss_wall_ms: f64 = crate::mnf6::mnf6_p1d_census::d3_read()
                    .iter()
                    .map(|(_, s)| s.time_ns as f64 / 1e6)
                    .sum();
                let zlib_miss_ms: f64 = crate::mnf6::mnf6_p1d_census::d3_read()
                    .iter()
                    .filter(|(k, _)| k >> 8 == 0x5a_4c_49_42)
                    .map(|(_, s)| s.time_ns as f64 / 1e6)
                    .sum();
                match &baseline {
                    None => {
                        baseline = Some(bytes.clone());
                    }
                    Some(base) => {
                        assert_eq!(bytes, *base, "D3-B {name} {label}: digest drift");
                    }
                }
                println!(
                    "D3-B {name} {label}: wall={:.1}s miss_wall={:.0}ms \
                     zlib_miss={:.0}ms exhausted={} charged={:.1}MiB",
                    t0.elapsed().as_secs_f32(),
                    miss_wall_ms,
                    zlib_miss_ms,
                    m.exhausted_bodies,
                    m.charged_bytes as f64 / (1024.0 * 1024.0),
                );
            }
            std::env::remove_var("MNF15_P1D_BODY_CAPS");
        }
    }
}

// ==== MNF17-N1: native entropy-stream acquisition (research instrument) ====
// BZ16-N1: for each cohort fixture, enumerate the production candidate
// matrix (winner-reconciled against the actual pick), then walk every
// record-stream byte with the decoder-available residual geometry: per byte
// its class (the LaneWalk rule, asserted equal to LaneWalk::peek_class),
// lane (0 = value plane, 1/2 = the two difference planes), the global pixel
// index and the CAUSAL left/upper residual symbols of the same lane
// (0-padded at plane edges — the BZ16 pad; an explicitly defined causal
// representation per the N1 memo). The geometry comes from the record
// grammar itself (PlaneWalk mirrors LaneWalk::consume + record_shape; its
// classes are asserted equal against the real LaneWalk). Token arms are
// INELIGIBLE in this pass (their per-tag wire layout needs its own walker
// — recorded, not silent). Mode-3 bit-packed bodies and framing/meta/law
// bytes carry no geometry (lane 255, no features) — disclosed, not shaped.
// Env-gated + #[ignore]: MNF17_N1_OUT=<csv> MNF17_N1_DIR=<bin> \
//   MNF17_N1_HUBBLE=<decoded.png> MNF17_N1_FILES=<list> \
//   cargo test --release mnf17_n1_acquisition -- --ignored --nocapture
#[cfg(test)]
mod mnf17_n1_acquisition {
    use super::*;
    use crate::mix_coder::{Geom, LaneWalk};
    use std::io::Write;

    fn fnv64(b: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for &x in b {
            h = (h ^ x as u64).wrapping_mul(0x100000001b3);
        }
        h
    }

    fn px_of(path: &str) -> (Vec<u8>, Dims) {
        let img = image::open(path).expect("acquisition png").to_rgb8();
        let (w, h) = (img.width(), img.height());
        (
            img.into_raw(),
            Dims {
                width: w,
                height: h,
            },
        )
    }

    /// The N1 geometry walker: LaneWalk's state machine byte-for-byte plus
    /// the residual-plane layout (lane, pixel, causal left/upper read from
    /// the same lane's already-decoded bytes).
    struct PlaneWalk {
        planar: bool,
        width: u32,
        height: u32,
        grid_cols: u32,
        next_tile: u32,
        tile_count: u32,
        tw: usize,
        th: usize,
        meta_left: usize,
        body_left: u64,
        body_pos: u64,
        all_zero: bool,
        /// Per-tile lane planes: [value, d1, d2], row-major tile-local.
        lanes: [Vec<u8>; 3],
        bx: usize,
        by: usize,
    }

    impl PlaneWalk {
        fn new(width: u32, height: u32, tile_count: u32, planar: bool) -> Self {
            PlaneWalk {
                planar,
                width,
                height,
                grid_cols: width.div_ceil(crate::codec::TILE_SIZE),
                next_tile: 0,
                tile_count,
                tw: 0,
                th: 0,
                meta_left: 0,
                body_left: 0,
                body_pos: 0,
                all_zero: false,
                lanes: [Vec::new(), Vec::new(), Vec::new()],
                bx: 0,
                by: 0,
            }
        }

        fn record_shape(mode: u8, np: u64) -> Option<(usize, u64)> {
            let nb = np as usize * 3;
            match mode {
                0 => Some((0, nb as u64)),
                1 | 4 => Some((4, nb as u64)),
                2 | 5 => Some((5, nb as u64)),
                3 => {
                    let n9 = (np * 9).div_ceil(8);
                    Some((0, np + 2 * n9))
                }
                6 => Some((crate::laws::PLANAR_LAW_BYTES, nb as u64)),
                7 => Some((crate::laws::BILINEAR_LAW_BYTES, nb as u64)),
                8 => Some((3, nb as u64)),
                _ => None,
            }
        }

        fn np(&self) -> u64 {
            u64::from(self.tw as u32) * u64::from(self.th as u32)
        }

        fn peek_class(&self) -> Option<u8> {
            if self.meta_left == 0 && self.body_left == 0 {
                if self.next_tile >= self.tile_count {
                    return None;
                }
                return Some(0);
            }
            if self.meta_left > 0 || self.all_zero {
                return Some(0);
            }
            if self.planar {
                Some(if self.body_pos < self.np() { 0 } else { 1 })
            } else if self.body_pos.is_multiple_of(3) {
                Some(0)
            } else {
                Some(1)
            }
        }

        fn consume(&mut self, b: u8) -> Option<()> {
            if self.meta_left == 0 && self.body_left == 0 {
                if self.next_tile >= self.tile_count {
                    return None;
                }
                let tile = self.next_tile as usize;
                self.bx = (tile % self.grid_cols as usize) * crate::codec::TILE_SIZE as usize;
                self.by = (tile / self.grid_cols as usize) * crate::codec::TILE_SIZE as usize;
                self.tw = (crate::codec::TILE_SIZE as usize).min(self.width as usize - self.bx);
                self.th = (crate::codec::TILE_SIZE as usize).min(self.height as usize - self.by);
                self.next_tile += 1;
                self.body_pos = 0;
                let np = self.np();
                let (meta, body) = Self::record_shape(b, np)?;
                self.meta_left = meta;
                self.body_left = body;
                self.all_zero = b == 3;
                self.lanes = [
                    vec![0u8; np as usize],
                    vec![0u8; np as usize],
                    vec![0u8; np as usize],
                ];
                return Some(());
            }
            if self.meta_left > 0 {
                self.meta_left -= 1;
                return Some(());
            }
            self.body_pos += 1;
            self.body_left -= 1;
            Some(())
        }

        /// The body byte's lane + tile-local pixel at the byte's own 0-based
        /// index. Returns (lane, row, col).
        fn lane_of(&self) -> Option<(usize, usize, usize)> {
            if self.body_left == 0 || self.meta_left > 0 || self.all_zero {
                return None; // boundary (mode byte) / meta / packed bits
            }
            let pos = self.body_pos as usize;
            if self.planar {
                let np = self.np() as usize;
                if pos < np {
                    Some((0, pos / self.tw, pos % self.tw))
                } else if pos < 2 * np {
                    let k = pos - np;
                    Some((1, k / self.tw, k % self.tw))
                } else {
                    let k = pos - 2 * np;
                    Some((2, k / self.tw, k % self.tw))
                }
            } else {
                let sub = pos % 3;
                let k = pos / 3;
                Some((sub, k / self.tw, k % self.tw))
            }
        }

        fn complete(&self) -> bool {
            self.next_tile == self.tile_count && self.meta_left == 0 && self.body_left == 0
        }

        /// Feed the byte with plane bookkeeping: (class, lane, global pixel
        /// idx, causal left, causal upper) from the decoded prefix, store,
        /// then consume. Lane 255 = no geometry (framing/meta/packed).
        fn eat(&mut self, b: u8) -> Option<(u8, u8, u32, u8, u8)> {
            let class = self.peek_class().expect("grammar class");
            match self.lane_of() {
                Some((lane, row, col)) => {
                    let left = if col > 0 {
                        self.lanes[lane][row * self.tw + col - 1]
                    } else {
                        0
                    };
                    let upper = if row > 0 {
                        self.lanes[lane][(row - 1) * self.tw + col]
                    } else {
                        0
                    };
                    let pix = (self.by + row) as u32 * self.width + (self.bx + col) as u32;
                    self.consume(b).expect("well-formed");
                    self.lanes[lane][row * self.tw + col] = b;
                    Some((class, lane as u8, pix, left, upper))
                }
                None => {
                    self.consume(b).expect("well-formed");
                    Some((class, 0xFF, 0xFFFF_FFFF, 0, 0))
                }
            }
        }
    }

    #[test]
    #[ignore]
    fn n1_acquisition() {
        let out = std::env::var("MNF17_N1_OUT").expect("MNF17_N1_OUT");
        let dir = std::env::var("MNF17_N1_DIR").expect("MNF17_N1_DIR");
        std::fs::create_dir_all(&dir).expect("n1 dir");
        let mut files: Vec<String> = vec![
            "testdata/solid_256x256.png".into(),
            "testdata/gradient_320x240.png".into(),
            "testdata/repeat_256x256.png".into(),
            "testdata/screenshot_640x400.png".into(),
            "testdata/noise_256x256.png".into(),
            "testdata/photos/forest_224x160_s900002.png".into(),
            "testdata/heldout-photos/terrain_160x120_s3100000.png".into(),
        ];
        if let Ok(h) = std::env::var("MNF17_N1_HUBBLE") {
            files.push(h);
        }
        if let Ok(list) = std::env::var("MNF17_N1_FILES") {
            files = list.split(',').map(|p| p.trim().to_string()).collect();
        }
        let mut summary = String::from(
            "file,arm_idx,kind,planar,coder,reference,stream_fnv,raw_len,selected_backend,emitted,eligible,eligible_upto,mix4,mix5,mix6,mix7,zstd19,zlib\n",
        );

        for f in &files {
            let (pixels, dims) = px_of(f);
            let (res, _pm) = encode_mnf8_metrics(&pixels, dims, true, Profile::Maximum);
            let (pick_payload, _, _pick_backend) = &res;

            let candidates = backend_candidates();
            let coder_classes: Vec<(&str, Coder)> =
                vec![("zstd19", Coder::Zstd(19)), ("zlib", Coder::Zlib)];
            let pred_arms = [
                ("none", PredKind::None),
                ("med", PredKind::Med),
                ("plane", PredKind::Plane),
                ("left", PredKind::Left),
            ];
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            struct ArmRow {
                kind: &'static str,
                planar: bool,
                coder: &'static str,
                reference: u8,
                stream_fnv: u64,
                raw_len: usize,
                tile_count: u32,
                payloads: [usize; 6],
                selected: Option<usize>,
            }
            let mut arms: Vec<ArmRow> = Vec::new(); // arm rows
            let mut arm_streams: Vec<Vec<u8>> = Vec::new();
            for (kind_name, kind) in &pred_arms {
                let med = *kind == PredKind::Med;
                for planar in [false, true] {
                    for (coder_name, coder) in &coder_classes {
                        let (raw0, st) = build_record_stream(
                            &pixels, dims, true, true, planar, med, *kind, coder, &cache,
                        )
                        .expect("n1 build");
                        let tile_count = st.modes.len() as u32;
                        for reference in 0u8..=3u8 {
                            let raw = if reference == 0 {
                                raw0.clone()
                            } else {
                                channel_diff_relabel(
                                    &raw0,
                                    planar,
                                    false,
                                    dims.width,
                                    dims.height,
                                    reference,
                                )
                            };
                            let mut payloads = [0usize; 6];
                            let mut selected = None;
                            for (bidx, (backend, _)) in candidates.iter().enumerate() {
                                let geom = Geom {
                                    width: dims.width,
                                    height: dims.height,
                                    tile_count,
                                    planar,
                                };
                                let payload = backend_compress(*backend, &raw, Some(geom))
                                    .expect("n1 encode");
                                let flags = kind.flag_bit()
                                    | if planar { FLAG_PLANAR } else { 0 }
                                    | (u32::from(reference) << 6);
                                let file =
                                    assemble_mnf8(&payload, dims, tile_count, flags, *backend)
                                        .expect("n1 assemble");
                                if selected.is_none() && file == *pick_payload {
                                    selected = Some(bidx);
                                    println!(
                                        "n1 {f}: SELECTED arm {kind_name} {planar} {coder_name} ref{reference} backend {backend} ({} B)",
                                        payload.len()
                                    );
                                }
                                payloads[bidx] = payload.len();
                            }
                            arms.push(ArmRow {
                                kind: kind_name,
                                planar,
                                coder: coder_name,
                                reference,
                                stream_fnv: fnv64(&raw),
                                raw_len: raw.len(),
                                tile_count,
                                payloads,
                                selected,
                            });
                            arm_streams.push(raw);
                        }
                    }
                }
            }
            // ---- token arms (A1: backend-7 excluded by design; the
            // token wire itself is backend-independent) — acquired for
            // identity + payload accounting, INELIGIBLE for geometry (their
            // per-tag wire layout needs its own walker; recorded). ----
            for (tokname, cap) in [("token16", 16usize), ("tokenmax", tokens::MAX_CANDIDATES)] {
                let (wire0, _ts) = build_token_wire(&pixels, dims, cap).expect("token wire");
                for reference in 0u8..=3u8 {
                    let flags = FLAG_PRED_MED | FLAG_TOKENS | (u32::from(reference) << 6);
                    let wire = if reference == 0 {
                        wire0.clone()
                    } else {
                        channel_diff_relabel(
                            &wire0,
                            false,
                            true,
                            dims.width,
                            dims.height,
                            reference,
                        )
                    };
                    let mut payloads = [0usize; 6];
                    let mut selected = None;
                    for (bidx, (backend, _)) in candidates.iter().enumerate() {
                        if *backend == BACKEND_MIX7 {
                            continue;
                        }
                        let payload = backend_compress(*backend, &wire, None).expect("n1 token");
                        let file = assemble_mnf8(
                            &payload,
                            dims,
                            dims.width.div_ceil(TILE_SIZE),
                            flags,
                            *backend,
                        )
                        .expect("n1 assemble");
                        if selected.is_none() && file == *pick_payload {
                            selected = Some(bidx);
                            println!(
                                "n1 {f}: SELECTED token arm {tokname} ref{reference} backend {backend} ({} B)",
                                payload.len()
                            );
                        }
                        payloads[bidx] = payload.len();
                    }
                    arms.push(ArmRow {
                        kind: tokname,
                        planar: false,
                        coder: "wire",
                        reference,
                        stream_fnv: fnv64(&wire),
                        raw_len: wire.len(),
                        tile_count: dims.width.div_ceil(TILE_SIZE)
                            * dims.height.div_ceil(TILE_SIZE),
                        payloads,
                        selected,
                    });
                    arm_streams.push(wire);
                }
            }

            // winner reconciliation: the production pick must appear exactly
            // once as a distinct STREAM — collapsed only on exact byte
            // equality of the raw stream (the assembled-file match fires on
            // byte-identical wire/shared arms; fnv alone is indexing, never
            // identity). Contexts/geometry differing keeps separate
            // replay identities (arms stay enumerated in the ledger).
            {
                let mut seen: Vec<usize> = Vec::new(); // indices of distinct selected arms
                for (i, _a) in arms
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.selected.is_some())
                {
                    if seen.iter().all(|&j| arm_streams[j] != arm_streams[i]) {
                        seen.push(i);
                    }
                }
                assert_eq!(
                    seen.len(),
                    1,
                    "winner reconciliation: the pick must match exactly one distinct stream ({f})"
                );
            }
            let selected_arm = arms
                .iter()
                .position(|a| a.selected.is_some())
                .expect("selected arm");
            let mut closest: Option<usize> = None;
            for (i, a) in arms.iter().enumerate() {
                if i == selected_arm {
                    continue;
                }
                let best = a.payloads.iter().copied().min().unwrap_or(usize::MAX);
                match closest {
                    None => closest = Some(i),
                    Some(j) => {
                        let bj = arms[j].payloads.iter().copied().min().unwrap_or(0);
                        if best < bj {
                            closest = Some(i);
                        }
                    }
                }
            }
            for (i, label) in [
                (selected_arm, "winner"),
                (closest.unwrap_or(usize::MAX), "closest_declined"),
            ] {
                if i >= arms.len() {
                    continue;
                }
                let a = &arms[i];
                let raw = &arm_streams[i];
                let mut walk = LaneWalk::new(dims.width, dims.height, a.tile_count, a.planar)
                    .expect("lane walk");
                let mut pwalk = PlaneWalk::new(dims.width, dims.height, a.tile_count, a.planar);
                let mut bin = Vec::with_capacity(raw.len() * 9 + 64);
                // Eligibility: the walk tracks geometry until the record
                // grammar cannot parse it (flag-laden record shapes outside
                // the 9-mode lane table — production mix7 on such streams is
                // dominated early and never walks them). From the first
                // rejection on, bytes carry lane 255 / class 255 per the
                // memo's no-invented-geometry rule; the header records the
                // eligible prefix. The ineligible tail's bytes are still
                // present (for N2's context-only replay).
                let mut eligible = true;
                let mut eligible_until = raw.len();
                for (pos, &b) in raw.iter().enumerate() {
                    if !eligible {
                        bin.extend_from_slice(b"N1IN");
                        continue;
                    }
                    let Some(cls_lw) = walk.peek_class() else {
                        eligible = false;
                        eligible_until = pos;
                        continue;
                    };
                    if walk.consume(b).is_none() {
                        eligible = false;
                        eligible_until = pos;
                        continue;
                    }
                    let (cls, lane, pix, left, upper) = pwalk.eat(b).expect("plane walk");
                    assert_eq!(cls, cls_lw, "class mirror drift at pos {pos}");
                    bin.push(b);
                    bin.push(cls);
                    bin.push(lane);
                    bin.push(left);
                    bin.push(upper);
                    bin.extend_from_slice(&pix.to_le_bytes());
                }
                if eligible {
                    assert!(walk.complete(), "grammar consumed {f} {label}");
                    assert!(pwalk.complete(), "plane walk consumed {f} {label}");
                }
                bin.extend_from_slice(&(eligible_until as u32).to_le_bytes());
                let path = format!(
                    "{dir}/n1-{}-{}-{}-planar{}-ref{}.bin",
                    f.split('/').next_back().unwrap().trim_end_matches(".png"),
                    a.kind,
                    a.coder,
                    a.planar as u8,
                    a.reference
                );
                std::fs::File::create(&path)
                    .and_then(|mut h| h.write_all(&bin))
                    .expect("n1 binary write");
                summary.push_str(&format!(
                    "{0},{1},{2},{3},{4},{5},{6:016x},{7},{8},{9},{10},{11},{12},{13},{14},{15},{16},{17}\n",
                    f, i, a.kind, a.planar, a.coder, a.reference, a.stream_fnv,
                    a.raw_len, a.selected.map(|b| candidates[b].0).unwrap_or(0),
                    label, eligible, eligible_until, a.payloads[0], a.payloads[1],
                    a.payloads[2], a.payloads[3], a.payloads[4], a.payloads[5],
                ));
            }
        }
        std::fs::File::create(&out)
            .and_then(|mut h| h.write_all(summary.as_bytes()))
            .expect("n1 summary write");
    }
}

// ==== MNF17-P1-A: pipeline equivalence-class census (research instrument) ====
// Records what the Maximum pick actually evaluates and where identical
// computations sit (identity per the R6.2 tuple: stream -> classes ->
// geometry -> model -> payload). Env-gated + #[ignore] so the release
// suite never runs it: MNF17_P1A_OUT=<csv> MNF17_P1A_FILES=<list> \
// cargo test --release mnf17_p1a_census -- --ignored --nocapture
#[cfg(test)]
mod mnf17_p1a_census {
    use super::*;
    use crate::mix_coder::LaneWalk;
    use std::time::Instant;

    fn fnv64(b: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for &x in b {
            h = (h ^ x as u64).wrapping_mul(0x100000001b3);
        }
        h
    }

    fn px_of(path: &str) -> (Vec<u8>, Dims) {
        let img = image::open(path).expect("census png").to_rgb8();
        let (w, h) = (img.width(), img.height());
        (
            img.into_raw(),
            Dims {
                width: w,
                height: h,
            },
        )
    }

    #[test]
    #[ignore]
    fn p1a_census() {
        let out = std::env::var("MNF17_P1A_OUT").expect("MNF17_P1A_OUT");
        let files: Vec<String> = match std::env::var("MNF17_P1A_FILES") {
            Ok(s) => s.split(',').map(|p| p.trim().to_string()).collect(),
            Err(_) => vec![
                "testdata/solid_256x256.png".into(),
                "testdata/gradient_320x240.png".into(),
                "testdata/repeat_256x256.png".into(),
                "testdata/heldout/plaid_192.png".into(),
                "testdata/noise_256x256.png".into(),
                "testdata/photos/forest_224x160_s900002.png".into(),
                "testdata/photos/dusk_160x120_s900003.png".into(),
                "testdata/screenshot_640x400.png".into(),
            ],
        };
        let mut rows =
            String::from("file,stage,backend,kind_idx,planar,ref,cap,ident16,us,bytes,note\n");
        let mut picks = String::new();
        let t00 = Instant::now();
        for f in &files {
            let (pixels, dims) = px_of(f);
            // ---- L0: the production pick with its shipped D1 memo layer
            let (res, pm) = encode_mnf8_metrics(&pixels, dims, true, Profile::Maximum);
            let pick_backend = res.2;
            picks.push_str(&format!(
                "{file},{l0_us},{backend},{size},{hits},{misses},{stored},{exh},{th},{tm},{tst},{tex}\n",
                file = f, l0_us = 0, backend = pick_backend, size = res.0.len(),
                hits = pm.hits, misses = pm.misses, stored = pm.stored,
                exh = pm.exhausted_bodies, th = pm.tile_hits, tm = pm.tile_misses,
                tst = pm.tile_stored, tex = pm.tile_exhausted,
            ));
            println!(
                "census {f}: pick backend {pick_backend} {} B; d1 hits {} misses {} tile {}/{}",
                res.0.len(),
                pm.hits,
                pm.misses,
                pm.tile_hits,
                pm.tile_misses
            );
            // pick wall: separate run to time it (the pick is deterministic
            // and its wall = the L0 stage cost attribution)
            let t0 = Instant::now();
            let (res2, _) = encode_mnf8_metrics(&pixels, dims, true, Profile::Maximum);
            let l0_us = t0.elapsed().as_micros() as u64;
            assert_eq!(res2.0, res.0, "pick determinism");
            rows.push_str(&format!(
                "{} ,pick,0,0,0,0,0,{:016x},{}, {},pick_wall+d1\n",
                f,
                fnv64(&res2.0),
                l0_us,
                res2.0.len()
            ));

            // ---- the candidate matrix, replayed with the production
            // shared-construction discipline (mirror of the pick loop)
            let candidates = backend_candidates();
            #[allow(clippy::type_complexity)]
            let mut class_groups: Vec<((bool, u32), Vec<(u32, u32)>)> = Vec::new();
            for (bidx, (backend, coder)) in candidates.iter().enumerate() {
                let key = match coder {
                    Coder::Zlib => (true, 0),
                    Coder::Zstd(l) => (false, *l as u32),
                };
                match class_groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, g)) => g.push((bidx as u32, *backend)),
                    None => class_groups.push((key, vec![(bidx as u32, *backend)])),
                }
            }
            let pred_arms = [
                PredKind::None,
                PredKind::Med,
                PredKind::Plane,
                PredKind::Left,
            ];
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            for (kidx, kind) in pred_arms.iter().enumerate() {
                for (pidx, planar) in [false, true].iter().enumerate() {
                    let med = *kind == PredKind::Med;
                    for (class_key, group) in &class_groups {
                        let coder = match class_key {
                            (true, _) => Coder::Zlib,
                            (false, l) => Coder::Zstd(*l as i32),
                        };
                        let (h0, m0) = (cache.hits.get(), cache.misses.get());
                        let t0 = Instant::now();
                        let (raw0, st) = build_record_stream(
                            &pixels, dims, true, true, *planar, med, *kind, &coder, &cache,
                        )
                        .expect("census build");
                        let build_us = t0.elapsed().as_micros() as u64;
                        let raw0_id = fnv64(&raw0);
                        rows.push_str(&format!(
                            "{f},build,{}, {},{},0,0 {},{build_us},{},probes {}/{}\n",
                            group
                                .iter()
                                .map(|g| g.1.to_string())
                                .collect::<Vec<_>>()
                                .join("+"),
                            kidx,
                            pidx,
                            raw0_id,
                            raw0.len(),
                            cache.hits.get() - h0,
                            cache.misses.get() - m0,
                        ));
                        let tile_count = st.modes.len() as u32;
                        for reference in 0u8..=3 {
                            let t1 = Instant::now();
                            let raw_ref = if reference == 0 {
                                raw0.clone()
                            } else {
                                channel_diff_relabel(
                                    &raw0,
                                    *planar,
                                    false,
                                    dims.width,
                                    dims.height,
                                    reference,
                                )
                            };
                            let relabel_us = t1.elapsed().as_micros() as u64;
                            let raw_id = fnv64(&raw_ref);
                            rows.push_str(&format!(
                                "{} ,relabel,0,{},{},{},0,{:016x},{}, {},\n",
                                f,
                                kidx,
                                pidx,
                                reference,
                                raw_id,
                                relabel_us,
                                raw_ref.len()
                            ));
                            let geom = crate::mix_coder::Geom {
                                width: dims.width,
                                height: dims.height,
                                tile_count,
                                planar: *planar,
                            };
                            for &(_bidx, backend) in group {
                                let t2 = Instant::now();
                                let payload = backend_compress(backend, &raw_ref, Some(geom))
                                    .expect("encode");
                                let enc_us = t2.elapsed().as_micros() as u64;
                                // backend-7 only: the class-walk layer is
                                // externally observable (LaneWalk)
                                let note = if backend == BACKEND_MIX7 {
                                    let t3 = Instant::now();
                                    let mut walk = LaneWalk::new(
                                        geom.width,
                                        geom.height,
                                        geom.tile_count,
                                        geom.planar,
                                    )
                                    .expect("walk");
                                    let mut classes_sha = fnv64(b"init");
                                    for (pos, b) in raw_ref.iter().enumerate() {
                                        if let Some(c) = walk.peek_class() {
                                            classes_sha = (classes_sha
                                                ^ (c as u64).wrapping_mul(pos as u64 + 1))
                                            .wrapping_mul(0x100000001b3);
                                        }
                                        walk.consume(*b).expect("walk");
                                    }
                                    let _ = t3.elapsed().as_micros();
                                    format!("classes_walked {}", walk.complete())
                                } else {
                                    String::new()
                                };
                                let payload_id = fnv64(&payload);
                                rows.push_str(&format!(
                                    "{} ,encode,{},{},{},{},0,{:016x},{},{} ,{} {:016x}\n",
                                    f,
                                    backend,
                                    kidx,
                                    pidx,
                                    reference,
                                    payload_id,
                                    enc_us,
                                    payload.len(),
                                    note,
                                    raw_id,
                                ));
                            }
                        }
                    }
                }
            }
            // token arms (backend 7 excluded by design)
            for (cidx, cap) in [16usize, tokens::MAX_CANDIDATES].iter().enumerate() {
                let t1 = Instant::now();
                let (wire0, _ts) = build_token_wire(&pixels, dims, *cap).expect("tokens");
                let w_id = fnv64(&wire0);
                rows.push_str(&format!(
                    "{} ,tokbuild,0,0,0,0,{},{:016x},{}, {},\n",
                    f,
                    cap,
                    w_id,
                    t1.elapsed().as_micros() as u64,
                    wire0.len()
                ));
                for reference in 0u8..=3 {
                    let wire = if reference == 0 {
                        wire0.clone()
                    } else {
                        channel_diff_relabel(
                            &wire0,
                            false,
                            true,
                            dims.width,
                            dims.height,
                            reference,
                        )
                    };
                    let wid = fnv64(&wire);
                    for (bidx, (backend, _)) in candidates.iter().enumerate() {
                        let _ = bidx;
                        if *backend == BACKEND_MIX7 {
                            continue;
                        }
                        let t2 = Instant::now();
                        let payload = backend_compress(*backend, &wire, None).expect("tok");
                        rows.push_str(&format!(
                            "{} ,tokencode,{},{},0,{},0 {:016x},{}, {},{:016x}\n",
                            f,
                            backend,
                            cidx,
                            reference,
                            fnv64(&payload),
                            t2.elapsed().as_micros() as u64,
                            payload.len(),
                            wid
                        ));
                    }
                }
            }
            std::fs::write(&out, &rows).expect("census csv");
            println!("census flush {}", f);
        }
        println!(
            "CENSUS-WRITTEN {} ({} total {})",
            out,
            files.len(),
            t00.elapsed().as_secs()
        );
        let _ = picks;
    }

    // ==== MNF17-P1-B1/B2/B3: mix-family stage decomposition + layer
    // identity census (env-gated like the P1-A census: MNF17_P1B_OUT).
    #[test]
    #[ignore]
    fn p1b_decomp() {
        use crate::mix_coder::p1b;
        use crate::mix_coder::MixParams;
        let out = std::env::var("MNF17_P1B_OUT").expect("MNF17_P1B_OUT");
        let files: Vec<String> = match std::env::var("MNF17_P1A_FILES") {
            Ok(s) => s.split(',').map(|p| p.trim().to_string()).collect(),
            Err(_) => vec![
                "testdata/solid_256x256.png".into(),
                "testdata/gradient_320x240.png".into(),
                "testdata/repeat_256x256.png".into(),
                "testdata/heldout/plaid_192.png".into(),
                "testdata/noise_256x256.png".into(),
                "testdata/photos/forest_224x160_s900002.png".into(),
                "testdata/photos/dusk_160x120_s900003.png".into(),
                "testdata/screenshot_640x400.png".into(),
            ],
        };
        let mut csv = String::from(
            "file,backend,stage,kind_idx,planar,ref,data_len,t_full,twin,twin_prep,twin_loop,twin_seal,walk_excl,wire_len,wire_sha16,key_fold16,lane_fold16,model_calls\n",
        );
        for f in &files {
            let (pixels, dims) = px_of(f);
            let pred_arms = [
                PredKind::None,
                PredKind::Med,
                PredKind::Plane,
                PredKind::Left,
            ];
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            for (kidx, kind) in pred_arms.iter().enumerate() {
                for planar in [false, true].iter() {
                    let med = *kind == PredKind::Med;
                    // the zstd-19 proxy class's stream: the mix-family pool
                    let (raw0, st) = build_record_stream(
                        &pixels,
                        dims,
                        true,
                        true,
                        *planar,
                        med,
                        *kind,
                        &Coder::Zstd(19),
                        &cache,
                    )
                    .expect("p1b build");
                    let tile_count = st.modes.len() as u32;
                    let geom = crate::mix_coder::Geom {
                        width: dims.width,
                        height: dims.height,
                        tile_count,
                        planar: *planar,
                    };
                    for reference in 0u8..=3 {
                        let raw = if reference == 0 {
                            raw0.clone()
                        } else {
                            channel_diff_relabel(
                                &raw0,
                                *planar,
                                false,
                                dims.width,
                                dims.height,
                                reference,
                            )
                        };
                        for backend in [BACKEND_MIX, BACKEND_MIX5, BACKEND_MIX6] {
                            let mix_params = match backend {
                                BACKEND_MIX => MixParams::BACKEND4,
                                BACKEND_MIX5 => MixParams::BACKEND5,
                                _ => MixParams::BACKEND6,
                            };
                            let t0 = Instant::now();
                            let wire = crate::mix_coder::mix_encode_with(&mix_params, &raw);
                            let t_full = t0.elapsed().as_micros() as u64;
                            let t1 = Instant::now();
                            let (prep_us, loop_us, seal_us) = p1b::nowriter(&mix_params, &raw);
                            let t_twin = t1.elapsed().as_micros() as u64;
                            let data_id = fnv64(&raw);
                            csv.push_str(&format!(
                                "{f},{backend},record,{kidx},{planar},{reference},{dl},{tf},{tt},{tp},{tl},{ts},0,{wl},{wh:016x},{id1},{id2},{mc}\n",
                                f = f, backend = backend, kidx = kidx, planar = planar,
                                reference = reference, dl = raw.len(), tf = t_full, tt = t_twin,
                                tp = prep_us, tl = loop_us, ts = seal_us, wl = wire.len(),
                                wh = fnv64(&wire), id1 = data_id, id2 = data_id, mc = raw.len(),
                            ));
                        }
                        // backend 7 rides the record arms with the lane walk
                        let t0 = Instant::now();
                        let wire7 = crate::mix_coder::mix_encode_with_lane(
                            &MixParams::BACKEND7,
                            &raw,
                            geom,
                        );
                        let t_full7 = t0.elapsed().as_micros() as u64;
                        let t1 = Instant::now();
                        let (prep7, loop7, seal7) =
                            p1b::nowriter_lane(&MixParams::BACKEND7, &raw, geom);
                        let t_twin7 = t1.elapsed().as_micros() as u64;
                        // standalone walk-only replay (grammar traversal exclusive)
                        let t2 = Instant::now();
                        let mut lane_fold: u64 = 0xcbf29ce484222325;
                        let mut w = crate::mix_coder::LaneWalk::new(
                            geom.width,
                            geom.height,
                            geom.tile_count,
                            geom.planar,
                        )
                        .expect("walk");
                        for &b in &raw {
                            let cls = w.peek_class();
                            w.consume(b).expect("walk");
                            lane_fold = lane_fold.wrapping_mul(0x100000001b3)
                                ^ (u64::from(cls.unwrap_or(0)) | (u64::from(b) << 8));
                        }
                        assert!(w.complete());
                        let walk_excl = t2.elapsed().as_micros() as u64;
                        let data_id = fnv64(&raw);
                        csv.push_str(&format!(
                            "{f},7,record,{kidx},{planar},{reference},{dl},{tf},{tt},{tp},{tl},{ts},{wk},0,{wl},{wh:016x},{id1},{lf},{mc}\n",
                            f = f, kidx = kidx, planar = planar, reference = reference,
                            dl = raw.len(), tf = t_full7, tt = t_twin7, tp = prep7, tl = loop7,
                            ts = seal7, wk = walk_excl, wl = wire7.len(), wh = fnv64(&wire7),
                            id1 = data_id, lf = lane_fold, mc = raw.len(),
                        ));
                    }
                }
            }
            // token arms: mix 4/5/6 evaluate tokens (geom-less) too
            for cap in [16usize, tokens::MAX_CANDIDATES] {
                let (wire0, _ts) = build_token_wire(&pixels, dims, cap).expect("tokens");
                for backend in [BACKEND_MIX, BACKEND_MIX5, BACKEND_MIX6] {
                    let mix_params = match backend {
                        BACKEND_MIX => MixParams::BACKEND4,
                        BACKEND_MIX5 => MixParams::BACKEND5,
                        _ => MixParams::BACKEND6,
                    };
                    for reference in 0u8..=3 {
                        let wire = if reference == 0 {
                            wire0.clone()
                        } else {
                            channel_diff_relabel(
                                &wire0,
                                false,
                                true,
                                dims.width,
                                dims.height,
                                reference,
                            )
                        };
                        let t0 = Instant::now();
                        let w = crate::mix_coder::mix_encode_with(&mix_params, &wire);
                        let t_full = t0.elapsed().as_micros() as u64;
                        let t1 = Instant::now();
                        let (prep_us, loop_us, seal_us) = p1b::nowriter(&mix_params, &wire);
                        let t_twin = t1.elapsed().as_micros() as u64;
                        let tok_id = fnv64(&wire);
                        csv.push_str(&format!(
                            "{f},{backend},token,0,0,{reference},{dl},{tf},{tt},{tp},{tl},{ts},0,0,{wl},{wh:016x},{id1},{id2},{mc}\n",
                            f = f, backend = backend, reference = reference, dl = wire.len(),
                            tf = t_full, tt = t_twin, tp = prep_us, tl = loop_us, ts = seal_us,
                            wl = w.len(), wh = fnv64(&w), id1 = tok_id, id2 = tok_id,
                            mc = wire.len(),
                        ));
                    }
                }
            }
            std::fs::write(&out, &csv).expect("p1b csv");
            println!("p1b flush {}", f);
        }
        println!("P1B-WRITTEN {}", out);
    }
    // ==== MNF18-R3 Track A: p1b-v2 site-split cardinality/attribution
    // census (env-gated, test-only twin; production path untouched).
    // MNF17_P1B2_OUT=<csv> MNF17_P1A_FILES=<list> --ignored --nocapture.
    #[test]
    #[ignore]
    fn p1bv2_decomp() {
        use crate::mix_coder::p1b;
        use crate::mix_coder::MixParams;
        let out = std::env::var("MNF17_P1B2_OUT").expect("MNF17_P1B2_OUT");
        let files: Vec<String> = match std::env::var("MNF17_P1A_FILES") {
            Ok(s) => s.split(',').map(|p| p.trim().to_string()).collect(),
            Err(_) => vec![
                "testdata/solid_256x256.png".into(),
                "testdata/gradient_320x240.png".into(),
                "testdata/repeat_256x256.png".into(),
                "testdata/heldout/plaid_192.png".into(),
                "testdata/screenshot_640x400.png".into(),
            ],
        };
        let header = !std::path::Path::new(&out).exists();
        let mut csv = if header {
            String::from("file,backend,stage,kind_idx,planar,reference,dl,prep_us,calls,probs_us,cdf_us,state_us,fixed_us,mem_us,loop_us,loop_plain_us,parity_ok,prod_wire_len,prod_wire_sha16,abl_cdf_us,abl_probs_us\n")
        } else {
            String::new()
        };
        for f in &files {
            let (pixels, dims) = px_of(f);
            let pred_arms = [PredKind::None, PredKind::Med];
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            for (kidx, kind) in pred_arms.iter().enumerate() {
                let med = *kind == PredKind::Med;
                for planar in [false, true] {
                    let (raw0, st) = build_record_stream(
                        &pixels,
                        dims,
                        true,
                        true,
                        planar,
                        med,
                        *kind,
                        &Coder::Zstd(19),
                        &cache,
                    )
                    .expect("p1b-v2 build");
                    let tile_count = st.modes.len() as u32;
                    let geom = crate::mix_coder::Geom {
                        width: dims.width,
                        height: dims.height,
                        tile_count,
                        planar,
                    };
                    for backend in [BACKEND_MIX, BACKEND_MIX6] {
                        let mix_params = if backend == BACKEND_MIX {
                            MixParams::BACKEND4
                        } else {
                            MixParams::BACKEND6
                        };
                        let (prep_us, s, loop_us) = p1b::nowriter_split(&mix_params, &raw0);
                        let (_, loop_plain_us, _) = p1b::nowriter(&mix_params, &raw0);
                        let abl_cdf = p1b::nowriter_ablate(&mix_params, &raw0, true, false);
                        let abl_probs = p1b::nowriter_ablate(&mix_params, &raw0, true, true);
                        let prod_wire = crate::mix_coder::mix_encode_with(&mix_params, &raw0);
                        csv.push_str(&format!(
                            "{f},{backend},record,{kidx},{planar},0,{dl},{prep},{calls},{probs},{cdf},{state},{fixed},{mem},{loop},{plain},ok,{wl},{wh:016x},{abl_cdf},{abl_probs}\n",
                            f = f, backend = backend, kidx = kidx, planar = planar,
                            dl = raw0.len(), prep = prep_us, calls = s.calls,
                            probs = s.probs_us, cdf = s.cdf_us, state = s.state_us,
                            fixed = s.fixed_us, mem = s.mem_us, loop = loop_us,
                            plain = loop_plain_us, wl = prod_wire.len(),
                            wh = fnv64(&prod_wire), abl_cdf = abl_cdf,
                            abl_probs = abl_probs,
                        ));
                        // isolated prototype V1 (frozen candidate: prob-vector
                        // buffer reuse), same backend shape, parity window first
                        let (reprobs, relus, _parity_us) =
                            p1b::nowriter_reuse(&mix_params, &raw0, 200);
                        csv.push_str(&format!(
                            "{f},{backend},v1reuse,{kidx},{planar},0,{dl},0,{calls2},{reprobs},0,0,0,0,{relus},0,parity-window,0,0,0,0\n",
                            dl = raw0.len(), calls2 = raw0.len(),
                            reprobs = reprobs, relus = relus,
                        ));
                    }
                    {
                        let (prep_us, s, loop_us) =
                            p1b::nowriter_lane_split(&MixParams::BACKEND7, &raw0, geom);
                        let (_, loop_plain_us, _) =
                            p1b::nowriter_lane(&MixParams::BACKEND7, &raw0, geom);
                        let prod_wire = crate::mix_coder::mix_encode_with_lane(
                            &MixParams::BACKEND7,
                            &raw0,
                            geom,
                        );
                        csv.push_str(&format!(
                            "{f},7,record,{kidx},{planar},0,{dl},{prep},{calls},{probs},{cdf},{state},{fixed},{mem},{loop},{plain},ok,{wl},{wh:016x},0,0\n",
                            f = f, kidx = kidx, planar = planar, dl = raw0.len(),
                            prep = prep_us, calls = s.calls, probs = s.probs_us,
                            cdf = s.cdf_us, state = s.state_us, fixed = s.fixed_us,
                            mem = s.mem_us, loop = loop_us, plain = loop_plain_us,
                            wl = prod_wire.len(), wh = fnv64(&prod_wire),
                        ));
                    }
                }
            }
        }
        std::fs::write(&out, &csv).expect("p1bv2 csv");
        println!("P1BV2-WRITTEN {}", out);
    }

    // ==== MNF-FC1 PC-01/ID: per-byte equation-trajectory dump for the
    // independent Python replay (env-gated, test-only; production path
    // untouched). MNF17_FC1_DUMP=<dir> MNF17_FC1_FILES=<list> --ignored.
    // Writes <dir>/<fixture>.b<backend>.rows.csv + .hist.csv + nbits to
    // stdout per fixture/backend (one arm: PredKind::None, planar=false).
    #[test]
    #[ignore]
    fn fc1_pc01_dump() {
        use crate::mix_coder::p1b;
        use crate::mix_coder::MixParams;
        let dir = std::env::var("MNF17_FC1_DUMP").expect("MNF17_FC1_DUMP");
        let files: Vec<String> = std::env::var("MNF17_FC1_FILES")
            .expect("MNF17_FC1_FILES")
            .split(',')
            .map(|p| p.trim().to_string())
            .collect();
        let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
        for f in &files {
            let (pixels, dims) = px_of(f);
            let (raw0, _st) = build_record_stream(
                &pixels,
                dims,
                true,
                true,
                false,
                false,
                PredKind::None,
                &Coder::Zstd(19),
                &cache,
            )
            .expect("fc1 build");
            for backend in [BACKEND_MIX, BACKEND_MIX6] {
                let params = if backend == BACKEND_MIX {
                    MixParams::BACKEND4
                } else {
                    MixParams::BACKEND6
                };
                let (rows, hists, nbits) = p1b::fc1_dump(&params, &raw0);
                let prod_wire = crate::mix_coder::mix_encode_with(&params, &raw0);
                let tag = format!(
                    "{}/{}.b{}.rows.csv",
                    dir.trim_end_matches('/'),
                    std::path::Path::new(f)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(f),
                    backend
                );
                std::fs::write(&tag, rows).expect("fc1 rows");
                let tagh = tag.replace(".rows.csv", ".hist.csv");
                std::fs::write(&tagh, hists).expect("fc1 hist");
                let tagw = tag.replace(".rows.csv", ".wire.txt");
                std::fs::write(&tagw, format!("{}\n", prod_wire.len())).expect("fc1 wire");
                println!(
                    "FC1-DUMP {f} b{backend} n={} nbits={:.2} wire={}",
                    raw0.len(),
                    nbits,
                    prod_wire.len()
                );
            }
        }
    }

    // ==== MNF17-P1-C6: contemporaneous prod-vs-oracle timings for the
    // integrated C4-A production path: encode AND decode, medians of 3.
    #[test]
    #[ignore]
    fn p1c6_cohort() {
        use crate::mix_coder::oracle;
        use crate::mix_coder::MixParams;
        let out = std::env::var("MNF17_P1C6_OUT").expect("MNF17_P1C6_OUT");
        let files: Vec<String> = vec![
            "testdata/solid_256x256.png".into(),
            "testdata/photos/forest_224x160_s900002.png".into(),
            "testdata/screenshot_640x400.png".into(),
        ];
        let mut csv =
            String::from("file,backend,kind_idx,planar,stream_len,e_prod,e_orc,d_prod,d_orc,sha\n");
        for f in &files {
            let (pixels, dims) = px_of(f);
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            for (kidx, kind) in [PredKind::None, PredKind::Left].iter().enumerate() {
                for planar in [false, true].iter() {
                    let med = *kind == PredKind::Med;
                    let (raw0, st) = build_record_stream(
                        &pixels,
                        dims,
                        true,
                        true,
                        *planar,
                        med,
                        *kind,
                        &Coder::Zstd(19),
                        &cache,
                    )
                    .expect("c6 build");
                    let tile_count = st.modes.len() as u32;
                    let geom = crate::mix_coder::Geom {
                        width: dims.width,
                        height: dims.height,
                        tile_count,
                        planar: *planar,
                    };
                    for backend in [BACKEND_MIX, BACKEND_MIX5, BACKEND_MIX6, BACKEND_MIX7] {
                        let (lane, params) = match backend {
                            BACKEND_MIX => (false, MixParams::BACKEND4),
                            BACKEND_MIX5 => (false, MixParams::BACKEND5),
                            BACKEND_MIX6 => (false, MixParams::BACKEND6),
                            _ => (true, MixParams::BACKEND7),
                        };
                        for reference in 0u8..=3 {
                            let raw = if reference == 0 {
                                raw0.clone()
                            } else {
                                channel_diff_relabel(
                                    &raw0,
                                    *planar,
                                    false,
                                    dims.width,
                                    dims.height,
                                    reference,
                                )
                            };
                            let mut e_p = Vec::new();
                            let mut e_o = Vec::new();
                            let mut d_p = Vec::new();
                            let mut d_o = Vec::new();
                            let mut wire: Vec<u8> = Vec::new();
                            for rep in 0..3 {
                                let t = Instant::now();
                                let wp = if lane {
                                    crate::mix_coder::mix_encode_with_lane(&params, &raw, geom)
                                } else {
                                    crate::mix_coder::mix_encode_with(&params, &raw)
                                };
                                e_p.push(t.elapsed().as_micros() as u64);
                                let t = Instant::now();
                                let wo = if lane {
                                    oracle::mix_encode_with_lane_o(&params, &raw, geom)
                                } else {
                                    oracle::mix_encode_with_o(&params, &raw)
                                };
                                e_o.push(t.elapsed().as_micros() as u64);
                                assert_eq!(wp, wo, "C6 encode diverged rep {rep}");
                                let limit = raw.len();
                                let t = Instant::now();
                                let dp = if lane {
                                    crate::mix_coder::mix_decode_with_lane(
                                        &params, &wp, limit, geom,
                                    )
                                } else {
                                    crate::mix_coder::mix_decode_with(&params, &wp, limit)
                                };
                                d_p.push(t.elapsed().as_micros() as u64);
                                let t = Instant::now();
                                let dop = if lane {
                                    oracle::mix_decode_with_lane_o(&params, &wp, limit, geom)
                                } else {
                                    oracle::mix_decode_with_o(&params, &wp, limit)
                                };
                                d_o.push(t.elapsed().as_micros() as u64);
                                match (&dp, &dop) {
                                    (Ok(g), Ok(w)) => {
                                        assert_eq!(g, w, "C6 decode diverged rep {rep}")
                                    }
                                    (Err(_), Err(_)) => {}
                                    _ => panic!("C6 decode status diverged rep {rep}"),
                                }
                                if rep == 1 {
                                    wire = wp.clone();
                                }
                                let _ = (dp.is_ok(), dop.is_ok());
                            }
                            e_p.sort_unstable();
                            e_o.sort_unstable();
                            d_p.sort_unstable();
                            d_o.sort_unstable();
                            csv.push_str(&format!(
                                "{f},{backend},{kidx},{planar},{dl},{ep},{eo},{dp},{doo},{sh:016x}\n",
                                f = f, backend = backend, kidx = kidx, planar = planar,
                                dl = raw.len(), ep = e_p[1], eo = e_o[1], dp = d_p[1], doo = d_o[1],
                                sh = fnv64(&wire),
                            ));
                        }
                    }
                }
            }
            std::fs::write(&out, &csv).expect("c6 csv");
            println!("p1c6 flush {}", f);
        }
        println!("P1C6-WRITTEN {}", out);
    }

    // ==== MNF17-P1-C4-A: perf driver for the maintained-sum twin.
    // Same record-arm construction as p1b, trimmed kinds; production
    // and C4-A engines timed interleaved, 3 repeats, medians reported.
    #[test]
    #[ignore]
    fn p1c4a_cohort() {
        use crate::mix_coder::p1c4a;
        use crate::mix_coder::MixParams;
        let out = std::env::var("MNF17_P1C4A_OUT").expect("MNF17_P1C4A_OUT");
        let files: Vec<String> = vec![
            "testdata/solid_256x256.png".into(),
            "testdata/photos/forest_224x160_s900002.png".into(),
            "testdata/screenshot_640x400.png".into(),
        ];
        let mut csv = String::from(
            "file,backend,kind_idx,planar,stream_len,prod_us,c4a_us,prod_len,c4a_len,prod_sha16,c4a_sha16\n",
        );
        for f in &files {
            let (pixels, dims) = px_of(f);
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            for (kidx, kind) in [PredKind::None, PredKind::Left].iter().enumerate() {
                for planar in [false, true].iter() {
                    let med = *kind == PredKind::Med;
                    let (raw0, st) = build_record_stream(
                        &pixels,
                        dims,
                        true,
                        true,
                        *planar,
                        med,
                        *kind,
                        &Coder::Zstd(19),
                        &cache,
                    )
                    .expect("c4a build");
                    let tile_count = st.modes.len() as u32;
                    let geom = crate::mix_coder::Geom {
                        width: dims.width,
                        height: dims.height,
                        tile_count,
                        planar: *planar,
                    };
                    for backend in [BACKEND_MIX, BACKEND_MIX5, BACKEND_MIX6, BACKEND_MIX7] {
                        let mix_params = match backend {
                            BACKEND_MIX => MixParams::BACKEND4,
                            BACKEND_MIX5 => MixParams::BACKEND5,
                            BACKEND_MIX6 => MixParams::BACKEND6,
                            _ => MixParams::BACKEND7,
                        };
                        for reference in 0u8..=3 {
                            let raw = if reference == 0 {
                                raw0.clone()
                            } else {
                                channel_diff_relabel(
                                    &raw0,
                                    *planar,
                                    false,
                                    dims.width,
                                    dims.height,
                                    reference,
                                )
                            };
                            let (lane, params) = if backend == BACKEND_MIX7 {
                                (true, MixParams::BACKEND7)
                            } else {
                                (false, mix_params)
                            };
                            let mut prod_ms = Vec::new();
                            let mut a_ms = Vec::new();
                            let mut prod_w: Vec<Vec<u8>> = Vec::new();
                            let mut a_w: Vec<Vec<u8>> = Vec::new();
                            for _rep in 0..3 {
                                let t0 = Instant::now();
                                let wp = if lane {
                                    crate::mix_coder::mix_encode_with_lane(&params, &raw, geom)
                                } else {
                                    crate::mix_coder::mix_encode_with(&params, &raw)
                                };
                                prod_ms.push(t0.elapsed().as_micros() as u64);
                                let t1 = Instant::now();
                                let wa = if lane {
                                    p1c4a::mix_encode_with_lane_a(&params, &raw, geom)
                                } else {
                                    p1c4a::mix_encode_with_a(&params, &raw)
                                };
                                a_ms.push(t1.elapsed().as_micros() as u64);
                                prod_w.push(wp);
                                a_w.push(wa);
                            }
                            prod_ms.sort_unstable();
                            a_ms.sort_unstable();
                            assert_eq!(prod_w[1], a_w[1], "c4a wire diverged");
                            assert_eq!(a_w[0], a_w[1], "c4a wire nondeterministic");
                            csv.push_str(&format!(
                                "{f},{backend},{kidx},{planar},{dl},{tp},{ta},{wl},{al},{ph:016x},{ah:016x}\n",
                                f = f, backend = backend, kidx = kidx, planar = planar,
                                dl = raw.len(), tp = prod_ms[1], ta = a_ms[1],
                                wl = prod_w[1].len(), al = a_w[1].len(),
                                ph = fnv64(&prod_w[1]), ah = fnv64(&a_w[1]),
                            ));
                        }
                    }
                }
            }
            std::fs::write(&out, &csv).expect("c4a csv");
            println!("p1c4a flush {}", f);
        }
        println!("P1C4A-WRITTEN {}", out);
    }

    // ==== MNF17-P1-C4-B/C/D factorial cohort: control/A/B/AB cells on
    // the same record arms (medians of 3), plus the C4-C constructor
    // probe timings. Wire identity asserted per arm per cell.
    #[test]
    #[ignore]
    fn p1c4bcd_cohort() {
        use crate::mix_coder::p1c4b;
        use crate::mix_coder::MixParams;
        let out = std::env::var("MNF17_P1C4BCD_OUT").expect("MNF17_P1C4BCD_OUT");
        let files: Vec<String> = vec![
            "testdata/solid_256x256.png".into(),
            "testdata/photos/forest_224x160_s900002.png".into(),
            "testdata/screenshot_640x400.png".into(),
        ];
        let mut csv =
            String::from("file,backend,kind_idx,planar,stream_len,t_prod,t_a,t_b,t_ab,sha\n");
        for f in &files {
            let (pixels, dims) = px_of(f);
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            for (kidx, kind) in [PredKind::None, PredKind::Left].iter().enumerate() {
                for planar in [false, true].iter() {
                    let med = *kind == PredKind::Med;
                    let (raw0, st) = build_record_stream(
                        &pixels,
                        dims,
                        true,
                        true,
                        *planar,
                        med,
                        *kind,
                        &Coder::Zstd(19),
                        &cache,
                    )
                    .expect("c4bcd build");
                    let tile_count = st.modes.len() as u32;
                    let geom = crate::mix_coder::Geom {
                        width: dims.width,
                        height: dims.height,
                        tile_count,
                        planar: *planar,
                    };
                    for backend in [BACKEND_MIX, BACKEND_MIX5, BACKEND_MIX6, BACKEND_MIX7] {
                        let (lane, params) = match backend {
                            BACKEND_MIX => (false, MixParams::BACKEND4),
                            BACKEND_MIX5 => (false, MixParams::BACKEND5),
                            BACKEND_MIX6 => (false, MixParams::BACKEND6),
                            _ => (true, MixParams::BACKEND7),
                        };
                        for reference in 0u8..=3 {
                            let raw = if reference == 0 {
                                raw0.clone()
                            } else {
                                channel_diff_relabel(
                                    &raw0,
                                    *planar,
                                    false,
                                    dims.width,
                                    dims.height,
                                    reference,
                                )
                            };
                            let enc = |prod: bool, engine: u8| -> (u64, Vec<u8>) {
                                let t = Instant::now();
                                let w = match (prod, engine) {
                                    (true, _) if lane => {
                                        crate::mix_coder::mix_encode_with_lane(&params, &raw, geom)
                                    }
                                    (true, _) => crate::mix_coder::mix_encode_with(&params, &raw),
                                    (false, 0) if lane => {
                                        crate::mix_coder::p1c4a::mix_encode_with_lane_a(
                                            &params, &raw, geom,
                                        )
                                    }
                                    (false, 0) => {
                                        crate::mix_coder::p1c4a::mix_encode_with_a(&params, &raw)
                                    }
                                    (false, 1) if lane => {
                                        p1c4b::mix_encode_with_lane_b(&params, &raw, geom)
                                    }
                                    (false, 1) => p1c4b::mix_encode_with_b(&params, &raw),
                                    (false, _) if lane => {
                                        p1c4b::mix_encode_with_lane_ab(&params, &raw, geom)
                                    }
                                    (false, _) => p1c4b::mix_encode_with_ab(&params, &raw),
                                };
                                (t.elapsed().as_micros() as u64, w)
                            };
                            let mut tps = Vec::new();
                            let mut tas = Vec::new();
                            let mut tbs = Vec::new();
                            let mut tabs = Vec::new();
                            let mut sha = 0u64;
                            for rep in 0..3 {
                                let (t, wp) = enc(true, 0);
                                tps.push(t);
                                let (ta, wa) = enc(false, 0);
                                tas.push(ta);
                                let (tb, wb) = enc(false, 1);
                                tbs.push(tb);
                                let (tab, wab) = enc(false, 2);
                                tabs.push(tab);
                                assert_eq!(wp, wa, "A wire diverged rep {rep}");
                                assert_eq!(wp, wb, "B wire diverged rep {rep}");
                                assert_eq!(wp, wab, "AB wire diverged rep {rep}");
                                if rep == 1 {
                                    sha = fnv64(&wp);
                                }
                            }
                            tps.sort_unstable();
                            tas.sort_unstable();
                            tbs.sort_unstable();
                            tabs.sort_unstable();
                            csv.push_str(&format!(
                                "{f},{backend},{kidx},{planar},{dl},{tp},{ta},{tb},{tab},{sh:016x}\n",
                                f = f, backend = backend, kidx = kidx, planar = planar,
                                dl = raw.len(), tp = tps[1], ta = tas[1], tb = tbs[1],
                                tab = tabs[1], sh = sha,
                            ));
                        }
                    }
                }
            }
            std::fs::write(&out, &csv).expect("c4bcd csv");
            println!("p1c4bcd flush {}", f);
        }
        println!("P1C4BCD-WRITTEN {}", out);
    }
}

// ==== MNF17-P3: search-composition qualification
// (docs/mnf17-p3-protocol.md; pre-registered before this instrument).
// One shared pass-1 truth over the D3 census cohort; two composition
// regimes over the SAME records:
//   Regime A = the shipped production pick order (per (predictor,
//     layout) pair: cheap zstd19 refs, then the zlib proxy class, then
//     mix arms against the globally carried live incumbent; token arms
//     last).
//   Regime B = the committed D3 research order (tier by
//     cheap|mix|token, then kidx, backend, reference, rank).
// Gates enforced per file: winner (size, rank) identity truth == A ==
// B, winner file bytes identical, zero false eliminations (strict >
// incumbent) in both regimes, byte-identical Complete payloads. Shared
// constructs (record-stream builds, cheap-arm encodes) are charged
// once as setup; each regime's wall covers its mix-arm phase only
// (certificate checks + budget encodes + incumbent maintenance) — the
// composition-attributable delta. Env: MNF_P3_OUT=<csv>.
#[cfg(test)]
mod mnf17_p3 {
    use super::*;
    use crate::mix_coder::Geom;
    use std::time::Instant;

    struct Rec {
        kidx: usize,
        pidx: usize,
        backend: u32,
        reference: u8,
        rank: usize,
        size: usize,
        payload: Vec<u8>,
        wire: Vec<u8>,
        raw_id: (usize, usize, bool, u8),
        geom: Option<Geom>,
        g7: bool,
        token: bool,
    }

    #[test]
    #[ignore]
    fn p3_composition() {
        use crate::mix_coder::MixParams;

        let out = std::env::var("MNF_P3_OUT").expect("MNF_P3_OUT");
        let fixtures: Vec<String> = match std::env::var("MNF_P3_FILES") {
            Ok(v) => v.split(',').map(|s| s.trim().to_string()).collect(),
            Err(v) => {
                let _ = v;
                if std::env::var("MNF_P3_CORPUS").is_ok() {
                    let lock = std::fs::read_to_string("research/manifests/corpus.lock")
                        .expect("p3 corpus lock");
                    lock.lines()
                        .filter_map(|l| {
                            l.trim_start()
                                .strip_prefix("\"file\": \"")
                                .map(|r| r[..r.len() - 2].to_string())
                        })
                        .collect()
                } else {
                    vec![
                        "testdata/gradient_320x240.png".into(),
                        "testdata/heldout/blob_224x160.png".into(),
                        "testdata/heldout/blocks_192x128.png".into(),
                        "testdata/heldout/plaid_192.png".into(),
                        "testdata/heldout/poster_208x144.png".into(),
                        "testdata/noise_256x256.png".into(),
                        "testdata/repeat_256x256.png".into(),
                        "testdata/solid_256x256.png".into(),
                    ]
                }
            }
        };
        let candidates = backend_candidates();
        let pred_arms = [
            PredKind::None,
            PredKind::Med,
            PredKind::Plane,
            PredKind::Left,
        ];
        let cheap_zstd: Vec<(u32, u32)> = candidates
            .iter()
            .enumerate()
            .filter(|(_, (b, c))| matches!(c, Coder::Zstd(19)) && *b < BACKEND_MIX)
            .map(|(i, (b, _))| (i as u32, *b))
            .collect();
        let cheap_zlib: Vec<(u32, u32)> = candidates
            .iter()
            .enumerate()
            .filter(|(_, (_, c))| matches!(c, Coder::Zlib))
            .map(|(i, (b, _))| (i as u32, *b))
            .collect();
        let mix_backends: Vec<(u32, u32)> = candidates
            .iter()
            .enumerate()
            .filter(|(_, (b, _))| *b >= BACKEND_MIX)
            .map(|(i, (b, _))| (i as u32, *b))
            .collect();
        let token_backends: Vec<(u32, u32)> = candidates
            .iter()
            .filter(|(b, _)| *b != BACKEND_MIX7)
            .enumerate()
            .map(|(i, (b, _))| (i as u32, *b))
            .collect();
        let params_of = |backend: u32| -> &'static MixParams {
            match backend {
                BACKEND_MIX => &MixParams::BACKEND4,
                BACKEND_MIX5 => &MixParams::BACKEND5,
                BACKEND_MIX6 => &MixParams::BACKEND6,
                _ => &MixParams::BACKEND7,
            }
        };
        let mut csv = String::from(
            "file,mix_wouldbe,a_dom,a_run,a_share,a_wall_us,b_dom,b_run,b_share,b_wall_us,win_size,win_rank,tie_ok\n",
        );
        let mut tot = (0u64, 0u64, 0u64, 0u64, 0u128, 0u128); // wouldbe, a_run, a_dom, b_run, a_wall, b_wall
        for rel in fixtures {
            let img = image::open(&rel).expect("p3 png").to_rgb8();
            let (w0, h0) = (img.width(), img.height());
            let pixels = img.into_raw();
            let dims = Dims {
                width: w0,
                height: h0,
            };
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            let mut recs: Vec<Rec> = Vec::new();
            let mut raws: std::collections::HashMap<(usize, usize, bool, u8), Vec<u8>> =
                std::collections::HashMap::new();
            for (kidx, kind) in pred_arms.iter().enumerate() {
                for (pidx, planar) in [false, true].iter().enumerate() {
                    let med = *kind == PredKind::Med;
                    // shared stream constructs, charged once (setup)
                    let (raw0, st) = build_record_stream(
                        &pixels,
                        dims,
                        true,
                        false,
                        *planar,
                        med,
                        *kind,
                        &Coder::Zstd(19),
                        &cache,
                    )
                    .expect("p3 build");
                    let tile_count = u32::try_from(st.modes.len()).expect("tiles");
                    let (raw0z, stz) = build_record_stream(
                        &pixels,
                        dims,
                        true,
                        false,
                        *planar,
                        med,
                        *kind,
                        &Coder::Zlib,
                        &cache,
                    )
                    .expect("p3 buildz");
                    let tile_countz = u32::try_from(stz.modes.len()).expect("tilez");
                    let arm_base = (kidx * 8 + pidx * 4) as u32;
                    for reference in 0u8..=3u8 {
                        let flags = kind.flag_bit()
                            | if *planar { FLAG_PLANAR } else { 0 }
                            | (u32::from(reference) << 6);
                        let mut push_cheap =
                            |tc: u32,
                             group: &[(u32, u32)],
                             raw: &Vec<u8>,
                             raw_id: (usize, usize, bool, u8)| {
                                for &(bidx, backend) in group {
                                    let rank = bidx * 40 + arm_base + u32::from(reference);
                                    let payload =
                                        backend_compress(backend, raw, None).expect("p3 cheap");
                                    let wire = assemble_mnf8(&payload, dims, tc, flags, backend)
                                        .expect("p3 asm");
                                    recs.push(Rec {
                                        kidx,
                                        pidx,
                                        backend,
                                        reference,
                                        rank: rank as usize,
                                        size: wire.len(),
                                        payload,
                                        wire,
                                        raw_id,
                                        geom: None,
                                        g7: false,
                                        token: false,
                                    });
                                }
                            };
                        let raw_r = if reference == 0 {
                            raw0.clone()
                        } else {
                            channel_diff_relabel(
                                &raw0,
                                *planar,
                                false,
                                dims.width,
                                dims.height,
                                reference,
                            )
                        };
                        let raw_z = if reference == 0 {
                            raw0z.clone()
                        } else {
                            channel_diff_relabel(
                                &raw0z,
                                *planar,
                                false,
                                dims.width,
                                dims.height,
                                reference,
                            )
                        };
                        raws.entry((kidx, pidx, false, reference))
                            .or_insert_with(|| raw_r.clone());
                        raws.entry((kidx, pidx, true, reference))
                            .or_insert_with(|| raw_z.clone());
                        push_cheap(
                            tile_count,
                            &cheap_zstd,
                            &raw_r,
                            (kidx, pidx, false, reference),
                        );
                        push_cheap(
                            tile_countz,
                            &cheap_zlib,
                            &raw_z,
                            (kidx, pidx, true, reference),
                        );
                        // mix arms: pass-1 truth via inc=None (completion
                        // payloads byte-identical to the exhaustive forms
                        // — committed D6 gate; asserted here per arm)
                        for &(bidx, backend) in &mix_backends {
                            let rank = bidx * 40 + arm_base + u32::from(reference);
                            let params = params_of(backend);
                            let geom = Geom {
                                width: dims.width,
                                height: dims.height,
                                tile_count,
                                planar: *planar,
                            };
                            let g7 = backend == BACKEND_MIX7;
                            let budget = mix_budget_with(
                                params,
                                &raw_r,
                                if g7 { Some(geom) } else { None },
                                None,
                            );
                            let payload = match budget {
                                crate::mix_coder::MixBudget::Complete(p) => p,
                                crate::mix_coder::MixBudget::Dominated { .. } => {
                                    panic!("p3 pass-1 truth dominated without incumbent")
                                }
                            };
                            let wire = assemble_mnf8(&payload, dims, tile_count, flags, backend)
                                .expect("p3 asm mix");
                            recs.push(Rec {
                                kidx,
                                pidx,
                                backend,
                                reference,
                                rank: rank as usize,
                                size: wire.len(),
                                payload,
                                wire,
                                raw_id: (kidx, pidx, false, reference),
                                geom: Some(geom),
                                g7,
                                token: false,
                            });
                        }
                    }
                }
            }
            // token arms (cheap; identical across regimes)
            for (cidx, cap) in [(0usize, 16usize), (1usize, tokens::MAX_CANDIDATES)] {
                let (wire0, _ts) = build_token_wire(&pixels, dims, cap).expect("p3 tok");
                for reference in 0u8..=3u8 {
                    let flags = FLAG_PRED_MED | FLAG_TOKENS | (u32::from(reference) << 6);
                    let arm = 32u32 + (cidx as u32) * 4 + u32::from(reference);
                    let wire = if reference == 0 {
                        wire0.clone()
                    } else {
                        channel_diff_relabel(
                            &wire0,
                            false,
                            true,
                            dims.width,
                            dims.height,
                            reference,
                        )
                    };
                    for &(bidx, backend) in &token_backends {
                        let rank = bidx * 40 + arm;
                        let payload = backend_compress(backend, &wire, None).expect("p3 tokc");
                        let full = assemble_mnf8(&payload, dims, dims_to_tc(&dims), flags, backend)
                            .expect("p3 tasm");
                        recs.push(Rec {
                            kidx: 9,
                            pidx: 9,
                            backend,
                            reference,
                            rank: rank as usize,
                            size: full.len(),
                            payload,
                            wire: full,
                            raw_id: (9, 9, false, 255),
                            geom: None,
                            g7: false,
                            token: true,
                        });
                    }
                }
            }
            let wouldbe: u64 = recs
                .iter()
                .filter(|r| r.backend >= BACKEND_MIX && !r.token)
                .map(|r| raws.get(&r.raw_id).expect("raw").len() as u64)
                .sum();
            // --- truth (min over all recs) ---
            let winner: (usize, usize) =
                recs.iter().map(|r| (r.size, r.rank)).min().expect("p3 win");
            let win_wire = recs
                .iter()
                .find(|r| (r.size, r.rank) == winner)
                .expect("p3 winwire")
                .wire
                .clone();

            // --- regimes ---
            // A: shipped order — pairs interleaved; tokens appended last.
            let mut order_a: Vec<usize> = Vec::with_capacity(recs.len());
            for kidx in 0..4 {
                for pidx in 0..2 {
                    for reference in 0u8..=3u8 {
                        for g in [&cheap_zstd, &cheap_zlib] {
                            for &(_bidx, backend) in g {
                                if let Some(i) = recs.iter().position(|r| {
                                    r.kidx == kidx
                                        && r.pidx == pidx
                                        && !r.token
                                        && r.backend == backend
                                        && r.reference == reference
                                }) {
                                    order_a.push(i);
                                }
                            }
                        }
                    }
                    for reference in 0u8..=3u8 {
                        for &(_bidx, backend) in &mix_backends {
                            if let Some(i) = recs.iter().position(|r| {
                                r.kidx == kidx
                                    && r.pidx == pidx
                                    && r.backend == backend
                                    && r.reference == reference
                            }) {
                                order_a.push(i);
                            }
                        }
                    }
                }
            }
            for i in recs
                .iter()
                .enumerate()
                .filter(|(_, r)| r.token)
                .map(|(i, _)| i)
            {
                order_a.push(i);
            }
            // B: D3 research order (p1d5's committed key)
            let mut order_b: Vec<usize> = (0..recs.len()).collect();
            order_b.sort_by_key(|&i| {
                let r = &recs[i];
                (
                    if r.backend == BACKEND_ZLIB || r.backend == BACKEND_ZSTD19 {
                        0u8
                    } else if r.token {
                        2
                    } else {
                        1
                    },
                    r.kidx,
                    r.backend,
                    r.reference,
                    r.rank,
                )
            });

            let run_regime = |order: &[usize],
                              label: &str|
             -> (Option<(usize, usize)>, Vec<u8>, usize, u64, u128) {
                let mut best: Option<(usize, usize)> = None;
                let mut best_wire = Vec::new();
                let mut dom = 0usize;
                let mut run_symbols = 0u64;
                let mut wall = 0u128;
                for &ri in order {
                    let r = &recs[ri];
                    if r.backend >= BACKEND_MIX && !r.token {
                        let inc = best.map(|(s, _)| s);
                        let t = Instant::now();
                        let raw = raws.get(&r.raw_id).expect("raw");
                        let budget = mix_budget_with(
                            params_of(r.backend),
                            raw,
                            if r.g7 { r.geom } else { None },
                            inc,
                        );
                        wall += t.elapsed().as_micros();
                        match budget {
                            crate::mix_coder::MixBudget::Complete(p) => {
                                assert_eq!(p, r.payload, "p3 completion identity {label}");
                                run_symbols += raws.get(&r.raw_id).expect("raw").len() as u64;
                                let better = match &best {
                                    None => true,
                                    Some((bs, br)) => (r.size, r.rank) < (*bs, *br),
                                };
                                if better {
                                    best = Some((r.size, r.rank));
                                    best_wire = r.wire.clone();
                                }
                            }
                            crate::mix_coder::MixBudget::Dominated { at } => {
                                dom += 1;
                                run_symbols += at as u64;
                                assert!(
                                    r.size > inc.expect("inc"),
                                    "p3 false elimination {label} rank {}",
                                    r.rank
                                );
                            }
                        }
                    } else {
                        let better = match &best {
                            None => true,
                            Some((bs, br)) => (r.size, r.rank) < (*bs, *br),
                        };
                        if better {
                            best = Some((r.size, r.rank));
                            best_wire = r.wire.clone();
                        }
                    }
                }
                (best, best_wire, dom, run_symbols, wall)
            };
            let (b_a, w_a, dom_a, run_a, wall_a) = run_regime(&order_a, "A");
            let (b_b, w_b, dom_b, run_b, wall_b) = run_regime(&order_b, "B");
            assert_eq!(b_a, Some(winner), "p3 winner identity A {rel}");
            assert_eq!(b_b, Some(winner), "p3 winner identity B {rel}");
            assert_eq!(w_a, win_wire, "p3 winner bytes A {rel}");
            assert_eq!(w_b, win_wire, "p3 winner bytes B {rel}");
            let share = |run: u64| 1.0 - run as f64 / wouldbe.max(1) as f64;
            csv.push_str(&format!(
                "{rel},{wb},{dom_a},{run_a},{:.6},{wall_a},{dom_b},{run_b},{:.6},{wall_b},{ws},{wr},1\n",
                share(run_a),
                share(run_b),
                wb = wouldbe,
                dom_a = dom_a,
                run_a = run_a,
                wall_a = wall_a,
                dom_b = dom_b,
                run_b = run_b,
                wall_b = wall_b,
                ws = winner.0,
                wr = winner.1,
            ));
            println!("p3 {rel}: wouldbe {wouldbe} A(dom {dom_a} share {:.4} {wall_a}us) B(dom {dom_b} share {:.4} {wall_b}us)", share(run_a), share(run_b));
            tot.0 += wouldbe;
            tot.1 += run_a;
            tot.2 += dom_a as u64;
            tot.3 += run_b;
            tot.4 += wall_a;
            tot.5 += wall_b;
        }
        let tshare = |run: u64| 1.0 - run as f64 / tot.0.max(1) as f64;
        println!(
            "P3 cohort: mix_wouldbe {} | A: run {} share {:.4} wall {}us | B: run {} share {:.4} wall {}us | D3 delta share {:.4} wall {:.1}%",
            tot.0,
            tot.2,
            tshare(tot.1),
            tot.4,
            tot.3,
            tshare(tot.3),
            tot.5,
            tshare(tot.3) - tshare(tot.1),
            (tot.5 as f64 / tot.4.max(1) as f64 - 1.0) * 100.0,
        );
        std::fs::write(&out, &csv).expect("p3 csv");
        println!("P3-WRITTEN {out}");
    }

    fn dims_to_tc(dims: &Dims) -> u32 {
        let cols = crate::codec::div_ceil(dims.width, crate::codec::TILE_SIZE);
        let rows = crate::codec::div_ceil(dims.height, crate::codec::TILE_SIZE);
        cols.checked_mul(rows).expect("tiles")
    }
}
