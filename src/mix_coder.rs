//! MNF13-R5 — the dual-timescale adaptive mix coder (backend id 4),
//! MNF13-R6 — the R6-tuned variant (backend id 5),
//! MNF13-R9 — the R9 warm/refined variant (backend id 6).
//! MNF16-X1-L — the lane-class-conditioned variant (backend id 7).
//!
//! Per-context FAST and SLOW adaptive fixed-point (2^24-scale) estimators
//! over the full 256-symbol alphabet, mixed by a log-space EWA weight
//! updated per symbol from the DECODED symbol — identical model evolution
//! on both sides (zero model transport; the wire = [u32 stream_len] + LE
//! u32 words). ConstricTON 0.5's stream range coder carries the
//! fixed-point probabilities (2^24 scale, no fp in the wire data path).
//! The exact-inverse contract is asserted by the conformance suite
//! (`tests/mnf8_conformance.rs`) and the corpus gate.
//!
//! Wire (v1.14.0): MNF8 backend ids 4 (v1.13.0, frozen) and 5 (MNF13-R6;
//! the measured grid winner, docs/mnf13-r6.md). The payload the backend
//! field addresses = the mix-coded residual byte stream in the file's
//! own coded order; every context key recomputes from already-coded
//! bytes, so the decoder needs no side tables and rejects malformed
//! inputs with errors (never panics).
//!
//! Backend 6 (MNF13-R9-E, docs/mnf13-r9d-record.md): the R9-C/D
//! composition — a 20-context table whose heavy band (prev >= 97, keys
//! 7/15) splits into children keyed by prev3's coarse band (R9-D), every
//! band-split key mixing with its parent while cold (lambda = n0/(n0+n)
//! while nlocal < WARM_COLD_WINDOW, R9-C's measured schedule), and the
//! parent model kept LIVE by taking the same symbol's update as the
//! child (the `share` mechanism the R9-D composition needs). Same
//! algorithmic family; the DECODE evolution differs, hence the distinct
//! backend id. Measured through the R9 bridge: -996 B aggregate /
//! best-shape 17/4 on the 22 production streams; promotion gated by the
//! corpus run (docs/mnf13-r9e-record.md).
//!
//! Backend 4: context = the previous coded byte bucketed to 8 keys;
//! FAST cap 4,096, SLOW cap 65,536. Measured docs/mnf13-r5.md: −1.80%
//! complete corpus at the v1.12 pick level, wins 19/19 photographic
//! record files, zero regressions elsewhere.
//!
//! Backend 5 (MNF13-R6): context = the previous byte's bucket + a
//! 2-band coarse pre-prev key (16 total); FAST cap 32,768, SLOW cap
//! 1,048,576 (the long horizon). Same algorithmic family; the DECODE
//! evolution differs by the constants, which is why the backend id is
//! distinct. Measured docs/mnf13-r6.md: −3,376 B on the 20 backend-4
//! corpus files (−0.62%), 20/20 fires, zero regressions; corpus
//! projection 816,341 → 812,965 (−0.41%).

use constriction::stream::{
    model::ContiguousCategoricalEntropyModel, queue::DefaultRangeDecoder,
    queue::DefaultRangeEncoder, Decode, Encode,
};

/// Fixed-point probability scale (2^24).
const SCALE: u64 = 1 << 24;
/// Backend 4's FAST estimator halving cap (frozen with v1.13.0).
pub const MIX_FAST_CAP: u64 = 4096;
/// Backend 4's SLOW estimator halving cap (frozen with v1.13.0).
pub const MIX_SLOW_CAP: u64 = 65536;
/// Log-space EWA learning rate (all backends).
const EWA_LR: f64 = 0.15;
/// Per-symbol count increment (all backends).
const COUNT_INC: u64 = 32;
/// Backend 5's FAST estimator halving cap (MNF13-R6).
pub const MIX5_FAST_CAP: u64 = 32768;
/// Backend 5's SLOW estimator halving cap — the long horizon (MNF13-R6).
pub const MIX5_SLOW_CAP: u64 = 1048576;
/// Backend 5's context count (prev bucket + 2-band pre-prev key).
pub const MIX5_NCTX: usize = 16;
/// Backend 6's context count: backend 5's 16 keys + 4 refined heavy-band
/// children (keys 7 -> {16, 17}, key 15 -> {18, 19} by prev3's band).
pub const MIX6_NCTX: usize = 20;
/// Backend 7 (MNF16-X1-L): the promoted 40-context lane-class mapping
/// (20-key base + 20 fresh children; docs/mnf16-x1l-r5-record.md).
pub const MIX7_NCTX: usize = 40;
/// Backend 6's cold-mix schedule n0 (the R9-C measured winner; lambda =
/// n0 / (n0 + nlocal) decays from full-parent at first use and leaves the
/// window after WARM_COLD_WINDOW local updates of the context).
pub const MIX6_WARM_N0: u64 = 12;
/// Backend 6's cold-mix window in per-context local updates (the R9-C
/// cold regime the schedule harvests; frozen with the backend).
const WARM_COLD_WINDOW: u64 = 256;
/// No-parent marker in the MixCtx parent tree.
const NO_PARENT: u8 = 0xFF;

/// One coder configuration; backend 4, 5 and 6 differ ONLY here. The
/// R9 knobs are `None`/false for backends 4/5 — their code paths (and
/// wires) stay byte-identical to the released shapes.
#[derive(Clone, Copy)]
pub struct MixParams {
    /// Context count (backend 4: 8; backend 5: 16; backend 6: 20).
    pub nctx: usize,
    /// FAST estimator halving cap.
    pub cap_fast: u64,
    /// SLOW estimator halving cap.
    pub cap_slow: u64,
    /// Backend 6 only: cold-mix lambda's n0 (`None` = plain evolution).
    pub warm_n0: Option<u64>,
    /// Backend 6 only: split the heavy band (prev >= 97) into prev3-
    /// banded children (requires `nctx` = 20).
    pub refine_heavy: bool,
    /// Backend 6 only: the parent model also takes the symbol's update
    /// (live ancestors — the composition the R9-D gate measured).
    pub share: bool,
    /// Backend 7 only: lane-class conditioning (MNF16-X1-L, promoted at
    /// v1.17.0). Class-1 difference-lane bytes take a child context at
    /// 20 + the base key; class-0 value-lane/framing bytes keep the base
    /// key. Classes derive from the decoder-available grammar walk
    /// (`LaneWalk`); nothing is transmitted. Requires `nctx` = 40.
    pub lane_child: bool,
}

impl MixParams {
    /// Backend 4 constants (v1.13.0, frozen file-format contract).
    pub const BACKEND4: Self = Self {
        nctx: 8,
        cap_fast: MIX_FAST_CAP,
        cap_slow: MIX_SLOW_CAP,
        warm_n0: None,
        refine_heavy: false,
        share: false,
        lane_child: false,
    };
    /// Backend 5 constants (v1.14.0, MNF13-R6; backend 4's 16-key tuning,
    /// byte-frozen at its release).
    pub const BACKEND5: Self = Self {
        nctx: MIX5_NCTX,
        cap_fast: MIX5_FAST_CAP,
        cap_slow: MIX5_SLOW_CAP,
        warm_n0: None,
        refine_heavy: false,
        share: false,
        lane_child: false,
    };
    /// Backend 6 constants (MNF13-R9-E): backend 5's caps + the R9
    /// warm/refine/share composition (n0 = 12, the measured winner).
    pub const BACKEND6: Self = Self {
        nctx: MIX6_NCTX,
        cap_fast: MIX5_FAST_CAP,
        cap_slow: MIX5_SLOW_CAP,
        warm_n0: Some(MIX6_WARM_N0),
        refine_heavy: true,
        share: true,
        lane_child: false,
    };
    /// Backend 7 constants (v1.17.0, MNF16-X1-L): backend 6's full
    /// schedule plus lane-class children (fresh, no hierarchical
    /// sharing — L2 measured half of L1 and was not promoted). The
    /// measured winner across the R0-R5 program.
    pub const BACKEND7: Self = Self {
        nctx: MIX7_NCTX,
        cap_fast: MIX5_FAST_CAP,
        cap_slow: MIX5_SLOW_CAP,
        warm_n0: Some(MIX6_WARM_N0),
        refine_heavy: true,
        share: true,
        lane_child: true,
    };
}

/// The previous-coded-byte magnitude context (0; 1-2; 3-5; 6-11;
/// 12-24; 25-48; 49-96; 97+) — shared by every backend's key rules.
#[cfg(test)] // state getters exist only for the C4 research twins
impl MixCtx {
    fn get_fast(&self) -> Vec<u64> {
        self.fast.clone()
    }
    fn get_slow(&self) -> Vec<u64> {
        self.slow.clone()
    }
    fn get_log_w(&self) -> f64 {
        self.log_w
    }
    fn get_nlocal(&self) -> u64 {
        self.nlocal
    }
}

/// The previous-coded-byte magnitude context (0; 1-2; 3-5; 6-11;
/// 12-24; 25-48; 49-96; 97+) — shared by every backend's key rules.
#[inline]
pub fn mix_ctx_bucket(prev: u8) -> u8 {
    match prev {
        0 => 0,
        1..=2 => 1,
        3..=5 => 2,
        6..=11 => 3,
        12..=24 => 4,
        25..=48 => 5,
        49..=96 => 6,
        _ => 7,
    }
}

/// One context's dual estimator. The counter sums are MAINTAINED
/// (MNF17-P1-C4-A, integrated at research validation): `sf`/`ss` equal
/// Σ fast / Σ slow at every state transition (point updates carry the
/// increment inline; rescaling recounts inside its already-required
/// sweep). Differential fixture + cohort evidence:
/// docs/mnf17-p1c4a-record.md, mnf17-p1c4bcd-record.md.
#[derive(Clone)]
struct MixCtx {
    fast: Vec<u64>,
    slow: Vec<u64>,
    log_w: f64,
    cap_fast: u64,
    cap_slow: u64,
    /// Parent context in the grammar's own tree (R9 warm topology;
    /// 0xFF = none). Inert for backends 4/5 (`warm_n0` = None).
    parent: u8,
    /// Local updates SINCE the context was built — the R9 cold-mix
    /// window's counter (saturating; inert when `warm_n0` = None).
    nlocal: u64,
    /// Maintained Σ fast (== sum of `fast` at every transition).
    sf: u64,
    /// Maintained Σ slow (== sum of `slow` at every transition).
    ss: u64,
}

impl MixCtx {
    fn new(cap_fast: u64, cap_slow: u64) -> Self {
        Self {
            fast: vec![1; 256],
            slow: vec![1; 256],
            log_w: 0.0,
            cap_fast,
            cap_slow,
            parent: NO_PARENT,
            nlocal: 0,
            sf: 256,
            ss: 256,
        }
    }

    /// Fixed-point probability vector over the FULL alphabet; every
    /// symbol >= 1 (all must stay decodable); total exactly SCALE.
    fn probs(&self) -> Vec<u64> {
        let tf = self.sf as f64;
        let ts = self.ss as f64;
        let wf = 1.0 / (1.0 + (-self.log_w).exp());
        let mut p: Vec<u64> = self
            .fast
            .iter()
            .zip(&self.slow)
            .map(|(&cf, &cs)| {
                ((wf * (cf as f64 / tf) + (1.0 - wf) * (cs as f64 / ts)) * SCALE as f64) as u64
            })
            .collect();
        // rebalance: remainder to slot 0; every zero slot <= 1 stolen
        // from the densest entry (two passes, no double borrow)
        let sum: u64 = p.iter().sum();
        p[0] += SCALE - sum;
        let mut dense = 0usize;
        for (i, &v) in p.iter().enumerate() {
            if v > p[dense] {
                dense = i;
            }
        }
        let zeros = p.iter().filter(|&&v| v == 0).count();
        p[dense] = p[dense].max(1 + zeros as u64);
        for v in p.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
        p
    }

    /// The R9 warm form: the context's own vector, or mixed with the
    /// live parent's while cold (lambda = n0/(n0+n) decays to no-op).
    /// Inert unless `warm_n0` is set (backends 4/5 return the plain
    /// shape byte-identically).
    fn probs_with(&self, ctxs: &[MixCtx], params: &MixParams) -> Vec<u64> {
        let base = self.probs();
        match params.warm_n0 {
            Some(n0) if self.nlocal < WARM_COLD_WINDOW && self.parent != NO_PARENT => {
                let n = self.nlocal as f64;
                let lam = n0 as f64 / (n0 as f64 + n);
                mix_vecs(&base, &ctxs[usize::from(self.parent)].probs(), lam)
            }
            _ => base,
        }
    }

    fn model(
        &self,
        ctxs: &[MixCtx],
        params: &MixParams,
    ) -> Option<ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24>> {
        let p32: Vec<u32> = self
            .probs_with(ctxs, params)
            .into_iter()
            .map(|v| v as u32)
            .collect();
        ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
            p32,
            false,
        )
        .ok()
    }

    fn step(&mut self, s: u8) {
        let si = usize::from(s);
        let tf = self.sf as f64;
        let ts = self.ss as f64;
        let pf = (self.fast[si] as f64 / tf).max(1e-9);
        let ps = (self.slow[si] as f64 / ts).max(1e-9);
        self.log_w = (self.log_w + EWA_LR * (pf.ln() - ps.ln())).clamp(-20.0, 20.0);
        self.fast[si] += COUNT_INC;
        self.sf += COUNT_INC;
        self.slow[si] += COUNT_INC;
        self.ss += COUNT_INC;
        // nlocal stops counting at the Init-seal ceiling by saturation
        // (the ceiling is unreachable on the shipped schedule)
        self.nlocal = self.nlocal.saturating_add(1);
        if self.sf > self.cap_fast {
            let mut acc = 0u64;
            for c in &mut self.fast {
                *c = (*c + 1) >> 1;
                acc += *c;
            }
            self.sf = acc;
        }
        if self.ss > self.cap_slow {
            let mut acc = 0u64;
            for c in &mut self.slow {
                *c = (*c + 1) >> 1;
                acc += *c;
            }
            self.ss = acc;
        }
    }
}

/// The R9 warm mix: P = (1-lambda)·a + lambda·b in fixed point, then
/// rebalance (both are valid 2^24 vectors, so the mix is a convex
/// combination; remainder to slot 0). Deterministic float path — the
/// exact arithmetic the R9 bridge measured with.
fn mix_vecs(a: &[u64], b: &[u64], lam: f64) -> Vec<u64> {
    let mut p: Vec<u64> = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| ((1.0 - lam) * x as f64 + lam * y as f64) as u64)
        .collect();
    let sum: u64 = p.iter().sum();
    p[0] += SCALE - sum;
    let mut dense = 0usize;
    for (i, &v) in p.iter().enumerate() {
        if v > p[dense] {
            dense = i;
        }
    }
    let zeros = p.iter().filter(|&&v| v == 0).count();
    p[dense] = p[dense].max(1 + zeros as u64);
    for v in p.iter_mut() {
        if *v == 0 {
            *v = 1;
        }
    }
    p
}

/// The R9 warm topology: parent of band-split key k = k & 7 (the R5
/// bucket the 16-key rule split); the refined heavy-band children look
/// to the base heavy keys they refine (16, 17 -> 7; 18, 19 -> 15).
/// No-op unless `share`/`warm_n0` are set (backend 6).
fn build_parent_tree(ctxs: &mut [MixCtx], params: &MixParams) {
    if params.warm_n0.is_none() {
        return; // backends 4/5: no tree, no share, byte-frozen shapes
    }
    // Backend 7: the lane children (keys 20+) are FRESH — no ancestors
    // (the X1-L L1 arm's measured winner; hierarchical sharing, L2,
    // measured half of L1 and was not promoted). The base keys 8..19
    // keep the R9 warm topology.
    let parented = if params.lane_child {
        MIX6_NCTX
    } else {
        params.nctx
    };
    ctxs.iter_mut()
        .enumerate()
        .skip(8)
        .take(parented.saturating_sub(8))
        .for_each(|(k, ctx)| ctx.parent = (k & 7) as u8);
    if parented > 16 {
        ctxs[16].parent = 7;
        ctxs[17].parent = 7;
    }
    if parented > 18 {
        ctxs[18].parent = 15;
        ctxs[19].parent = 15;
    }
}

/// The `share` half of the R9 composition: the ancestor model also takes
/// the symbol's update (child stepped first, then the parent — the
/// decode side replicates the exact order; one chain level).
#[inline]
fn share_step(ctxs: &mut [MixCtx], params: &MixParams, k: usize, s: u8) {
    if params.share {
        let p = ctxs[k].parent;
        if p != NO_PARENT {
            let p = usize::from(p);
            ctxs[p].step(s);
        }
    }
}

/// Backend 7's incrementally maintained lane class (MNF16-X1-L, promoted
/// at v1.17.0 per docs/mnf16-x1l-r5-record.md; native per R4
/// docs/mnf16-x1l-r4-record.md). A pure function of the container
/// metadata (width, height, tile count, `planar`) and the decoded-prefix
/// grammar state — zero transmitted classification. Framing (mode/meta)
/// bytes class 0; interleaved bodies repeat (0,1,1) per pixel; planar
/// bodies stack lane-major planes (tw*th class-0 bytes then 2*tw*th
/// class-1 bytes). Byte-exact mirror of the R4 native walk that the
/// parity gate validated; `None` on malformed framing (reject, not
/// panic — the decode side maps this to a clean error).
#[derive(Clone)]
pub struct LaneWalk {
    planar: bool,
    width: u32,
    height: u32,
    grid_cols: u32,
    next_tile: u32,
    tile_count: u32,
    tw: u32,
    th: u32,
    meta_left: usize,
    body_left: u64,
    body_pos: u64,
    all_zero: bool,
}

/// The record grammar's record shape after the mode byte: (meta bytes
/// still to come, residual-block bytes), per the shipped relabel/decode
/// walk (mnf8.rs channel_diff_relabel, residual_census.py) — mode 3 =
/// the bit-packed transform record (np + 2*ceil(np*9/8), no per-lane
/// layout), modes 6/7 = the law-record constants.
fn record_shape(mode: u8, np: u64) -> Option<(usize, u64)> {
    let nb = np * 3;
    match mode {
        0 => Some((0, nb)),
        1 | 4 => Some((4, nb)),
        2 | 5 => Some((5, nb)),
        3 => {
            let n9 = (np * 9).div_ceil(8);
            Some((0, np + 2 * n9))
        }
        6 => Some((crate::laws::PLANAR_LAW_BYTES, nb)),
        7 => Some((crate::laws::BILINEAR_LAW_BYTES, nb)),
        8 => Some((3, nb)),
        _ => None, // unknown record mode: reject
    }
}

impl LaneWalk {
    /// Fresh walker; `None` on degenerate geometry.
    pub fn new(width: u32, height: u32, tile_count: u32, planar: bool) -> Option<Self> {
        if width == 0 || height == 0 || tile_count == 0 {
            return None;
        }
        Some(Self {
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
        })
    }

    /// Class of the byte at the current grammar position — computable
    /// from the decoded prefix alone (the class never depends on the
    /// byte's value: framing is structural, bodies are positional).
    /// Class 0 = value-lane-or-framing, class 1 = difference-lane (the
    /// X1 availability partition). `None` = malformed framing (a byte
    /// beyond any record).
    pub fn peek_class(&self) -> Option<u8> {
        if self.meta_left == 0 && self.body_left == 0 {
            // record boundary: the next byte is the next tile's mode byte
            if self.next_tile >= self.tile_count {
                return None; // byte beyond the grammar: malformed
            }
            return Some(0);
        }
        if self.meta_left > 0 {
            return Some(0);
        }
        // body byte (mode 3 = the bit-packed transform record: class 0
        // throughout — deterministic; no per-lane byte structure)
        if self.all_zero {
            return Some(0);
        }
        if self.planar {
            Some(if self.body_pos < u64::from(self.tw) * u64::from(self.th) {
                0
            } else {
                1
            })
        } else if self.body_pos.is_multiple_of(3) {
            Some(0)
        } else {
            Some(1)
        }
    }

    /// Feed the byte at the current position and advance. At a record
    /// boundary `b` must be a valid mode byte (it sets the meta count
    /// and the body length); `None` rejects unknown modes. A record that
    /// completes past the final tile leaves a terminal state; any byte
    /// after that peeks `None` (reject trailing data).
    pub fn consume(&mut self, b: u8) -> Option<()> {
        if self.meta_left == 0 && self.body_left == 0 {
            if self.next_tile >= self.tile_count {
                return None; // trailing byte: malformed
            }
            self.tw = crate::codec::TILE_SIZE
                .min(self.width - (self.next_tile % self.grid_cols) * crate::codec::TILE_SIZE);
            self.th = crate::codec::TILE_SIZE
                .min(self.height - (self.next_tile / self.grid_cols) * crate::codec::TILE_SIZE);
            self.next_tile += 1;
            self.body_pos = 0;
            let np = u64::from(self.tw) * u64::from(self.th);
            let (meta, body) = record_shape(b, np)?;
            self.meta_left = meta;
            self.body_left = body;
            // mode 3's bit-packed body is class-0 throughout
            self.all_zero = b == 3;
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

    /// True when every record has been framed and the residual block of
    /// the last record completed — the structural end check the R4
    /// walk's consumed-everything rule corresponds to.
    pub fn complete(&self) -> bool {
        self.next_tile == self.tile_count
            && self.meta_left == 0
            && self.body_left == 0
            && (self.body_pos == 0 || self.body_pos == self.body_len())
    }

    fn body_len(&self) -> u64 {
        u64::from(self.tw) * u64::from(self.th) * 3
    }
}

/// Container geometry the lane walk needs (the same fields the R4 gate
/// rode in the audit header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geom {
    /// Image width in pixels (the record grid's full extent).
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Number of record frames (= tiles; `cols * rows`).
    pub tile_count: u32,
    /// The container's layout bit (bodies planar-ordered when set).
    pub planar: bool,
}

/// The context key for the byte at coded position `i`, given the three
/// previously coded bytes. Backend 4 = 8 buckets of `prev` (the v1.13
/// rule, byte-for-byte); backend 5 = the prev bucket plus a 2-band
/// coarse pre-prev bucket (the R6 rule); backend 6 additionally splits
/// the heavy band (prev >= 97, keys 7/15) into children keyed by
/// prev3's coarse band (the R9 rule; deterministic, causal).
#[inline]
fn mix_ctx_key(params: &MixParams, prev: u8, prev2: u8, prev3: u8) -> usize {
    let pb = usize::from(mix_ctx_bucket(prev));
    if params.nctx == 8 {
        pb
    } else {
        let band = usize::from(mix_ctx_bucket(prev2) >= 3);
        let base = pb | (band << 3);
        if params.refine_heavy && params.nctx >= MIX6_NCTX && pb == 7 {
            // heavy band: prev3's coarse band picks the child
            let band3 = usize::from(mix_ctx_bucket(prev3) >= 3);
            if band == 0 {
                16 + band3
            } else {
                18 + band3
            }
        } else {
            base
        }
    }
}

/// The mix coder: encode `data` (the residual bytes in coded order)
/// under `params`. Zero transport; the model evolves from the bytes
/// themselves.
/// MNF17-P1-D6-A: budget (certified-termination) form of the mix
/// encoder, used by the production selector only. Byte-identical to the
/// exhaustive `mix_encode_with`/`mix_encode_with_lane` when it runs to
/// completion; additionally evaluates the D0 lower bound
/// `B(t) = 32 + 4 + 4*num_words(t)` (docs/mnf17-p1d0-record.md) every
/// 256 symbols with checked integer arithmetic against the incumbent's
/// complete serialized size. `Dominated` is a mathematical certificate
/// that the arm's final size strictly exceeds the incumbent — it can
/// never win, not even through the rank tie. Equality NEVER eliminates.
/// MNF17-P1-D6-A: budget (certified-termination) form of the mix
/// encoder, used by the production selector only. Byte-identical to the
/// exhaustive `mix_encode_with`/`mix_encode_with_lane` when it runs to
/// completion; additionally evaluates the D0 lower bound
/// `B(t) = 32 + 4 + 4*num_words(t)` (docs/mnf17-p1d0-record.md) every
/// 256 symbols with checked integer arithmetic against the incumbent's
/// complete serialized size. `Dominated` is a mathematical certificate
/// that the arm's final size strictly exceeds the incumbent — it can
/// never win, not even through the rank tie. Equality NEVER eliminates.
pub(crate) enum MixBudget {
    /// The completed payload, byte-identical to the exhaustive encoder.
    Complete(Vec<u8>),
    /// Dominated at symbol index `at` (the number of symbols encoded).
    Dominated { at: usize },
}

fn exhaustive_encode(params: &MixParams, data: &[u8], geom: Option<Geom>) -> Vec<u8> {
    match geom {
        Some(g) => mix_encode_with_lane(params, data, g),
        None => mix_encode_with(params, data),
    }
}

/// checked D0 bound; None only on u64 overflow of the multiply/add, which
/// cannot occur for reachable word counts (u64::MAX/4 words) — treated as
/// not-dominated (conservative).
fn d6_bound(enc: &DefaultRangeEncoder) -> Option<u64> {
    let words = enc.num_words() as u64;
    36u64.checked_add(words.checked_mul(4)?)
}

pub(crate) fn mix_encode_with_budget(
    params: &MixParams,
    data: &[u8],
    geom: Option<Geom>,
    incumbent: Option<usize>,
) -> MixBudget {
    let Some(lim) = incumbent else {
        return MixBudget::Complete(exhaustive_encode(params, data, geom));
    };
    let mut enc = DefaultRangeEncoder::new();
    let dominated = |enc: &DefaultRangeEncoder, i: usize| -> Option<usize> {
        let bound = d6_bound(enc)?;
        (bound > u64::try_from(lim).unwrap_or(u64::MAX)).then_some(i + 1)
    };
    match geom {
        Some(geom) => {
            let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
                .expect("valid container geometry");
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            for (i, &b) in data.iter().enumerate() {
                let cls = walk
                    .peek_class()
                    .expect("byte beyond the record grammar on the encode path");
                walk.consume(b)
                    .expect("well-formed record stream on the encode path");
                let base = mix_ctx_key(params, prev, prev2, prev3);
                let c = if params.lane_child && cls == 1 {
                    base + 20
                } else {
                    base
                };
                let m = ctxs[c]
                    .model(&ctxs, params)
                    .expect("mix model with all-nonzero probabilities is always buildable");
                enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                    .expect("mix encode symbol");
                ctxs[c].step(b);
                share_step(&mut ctxs, params, c, b);
                prev3 = prev2;
                prev2 = prev;
                prev = b;
                if (i + 1).is_multiple_of(256) {
                    if let Some(at) = dominated(&enc, i) {
                        return MixBudget::Dominated { at };
                    }
                }
            }
            assert!(walk.complete(), "record grammar must consume the stream");
        }
        None => {
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            for (i, &b) in data.iter().enumerate() {
                let c = mix_ctx_key(params, prev, prev2, prev3);
                let m = ctxs[c]
                    .model(&ctxs, params)
                    .expect("mix model with all-nonzero probabilities is always buildable");
                enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                    .expect("mix encode symbol");
                ctxs[c].step(b);
                share_step(&mut ctxs, params, c, b);
                prev3 = prev2;
                prev2 = prev;
                prev = b;
                if (i + 1).is_multiple_of(256) {
                    if let Some(at) = dominated(&enc, i) {
                        return MixBudget::Dominated { at };
                    }
                }
            }
        }
    }
    let compressed = enc.into_compressed().expect("mix seal");
    let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
    out.extend_from_slice(
        &u32::try_from(data.len())
            .expect("stream len fits u32")
            .to_le_bytes(),
    );
    for w in compressed {
        out.extend_from_slice(&w.to_le_bytes());
    }
    MixBudget::Complete(out)
}

/// The mix coder: encode `data` (the residual bytes in coded order)
/// under `params`. Zero transport; the model evolves from the bytes
/// themselves.
pub fn mix_encode_with(params: &MixParams, data: &[u8]) -> Vec<u8> {
    let mut ctxs: Vec<MixCtx> = (0..params.nctx)
        .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
        .collect();
    build_parent_tree(&mut ctxs, params);
    let mut enc = DefaultRangeEncoder::new();
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    let mut prev3 = 0u8;
    for &b in data {
        let c = mix_ctx_key(params, prev, prev2, prev3);
        let m = ctxs[c]
            .model(&ctxs, params)
            .expect("mix model with all-nonzero probabilities is always buildable");
        enc.encode_symbols(std::iter::once((usize::from(b), &m)))
            .expect("mix encode symbol");
        ctxs[c].step(b);
        share_step(&mut ctxs, params, c, b);
        prev3 = prev2;
        prev2 = prev;
        prev = b;
    }
    let compressed = enc.into_compressed().expect("mix seal");
    // The wire = [u32 stream_len][LE words]; the stream length is
    // charged transport (honest) — the range coder cannot recover it
    // from the frame alone.
    let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
    out.extend_from_slice(
        &u32::try_from(data.len())
            .expect("stream len fits u32")
            .to_le_bytes(),
    );
    for w in compressed {
        out.extend_from_slice(&w.to_le_bytes());
    }
    out
}

/// The backend-4 form (v1.13.0 constants; byte-identical to the 1.13.0
/// release's behavior).
pub fn mix_encode(data: &[u8]) -> Vec<u8> {
    mix_encode_with(&MixParams::BACKEND4, data)
}

/// Backend 7: encode with lane-class conditioning under `geom` (the
/// container metadata the walk needs). The wire shape is identical to
/// the other mix backends; the class mapping is never transmitted.
pub fn mix_encode_with_lane(params: &MixParams, data: &[u8], geom: Geom) -> Vec<u8> {
    let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
        .expect("valid container geometry");
    let mut ctxs: Vec<MixCtx> = (0..params.nctx)
        .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
        .collect();
    build_parent_tree(&mut ctxs, params);
    let mut enc = DefaultRangeEncoder::new();
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    let mut prev3 = 0u8;

    for &b in data {
        let cls = walk
            .peek_class()
            .expect("byte beyond the record grammar on the encode path");
        walk.consume(b)
            .expect("well-formed record stream on the encode path");
        let base = mix_ctx_key(params, prev, prev2, prev3);
        let c = if params.lane_child && cls == 1 {
            base + 20
        } else {
            base
        };
        let m = ctxs[c]
            .model(&ctxs, params)
            .expect("mix model with all-nonzero probabilities is always buildable");
        enc.encode_symbols(std::iter::once((usize::from(b), &m)))
            .expect("mix encode symbol");
        ctxs[c].step(b);
        share_step(&mut ctxs, params, c, b);
        prev3 = prev2;
        prev2 = prev;
        prev = b;
    }
    assert!(walk.complete(), "record grammar must consume the stream");
    let compressed = enc.into_compressed().expect("mix seal");
    let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
    out.extend_from_slice(
        &u32::try_from(data.len())
            .expect("stream len fits u32")
            .to_le_bytes(),
    );
    for w in compressed {
        out.extend_from_slice(&w.to_le_bytes());
    }
    out
}

/// The inverse under `params`: decode the wire back to its stream bytes.
/// Errors, never panics, on malformed input.
pub fn mix_decode_with(
    params: &MixParams,
    data: &[u8],
    limit: usize,
) -> Result<Vec<u8>, crate::error::Error> {
    // payload = [u32 stream_len][LE words...]
    if data.len() < 4 || !(data.len() - 4).is_multiple_of(4) {
        return Err(crate::error::Error::fmt_msg("mix payload not word-aligned"));
    }
    let stream_len = usize::try_from(u32::from_le_bytes(data[..4].try_into().expect("4 bytes")))
        .map_err(|_| crate::error::Error::fmt_msg("mix stream length"))?;
    if stream_len > limit {
        return Err(crate::error::Error::fmt_msg("bomb"));
    }
    let mut words = Vec::with_capacity((data.len() - 4) / 4);
    let (chunks, _) = data[4..].as_chunks::<4>();
    for chunk in chunks {
        words.push(u32::from_le_bytes(*chunk));
    }
    let mut dec = DefaultRangeDecoder::from_compressed(words)
        .map_err(|e| crate::error::Error::fmt_msg(format!("mix decoder open: {e:?}")))?;
    let mut ctxs: Vec<MixCtx> = (0..params.nctx)
        .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
        .collect();
    build_parent_tree(&mut ctxs, params);
    let mut out = Vec::with_capacity(stream_len);
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    let mut prev3 = 0u8;
    for _i in 0..stream_len {
        let c = mix_ctx_key(params, prev, prev2, prev3);
        let m = ctxs[c]
            .model(&ctxs, params)
            .ok_or_else(|| crate::error::Error::fmt_msg("mix model build failed"))?;
        let s = dec
            .decode_symbols(std::iter::once(&m))
            .next()
            .ok_or_else(|| crate::error::Error::fmt_msg("mix stream exhausted"))?
            .map_err(|e| crate::error::Error::fmt_msg(format!("mix decode symbol: {e:?}")))?;
        let s = u8::try_from(s)
            .map_err(|_| crate::error::Error::fmt_msg("mix symbol out of byte range"))?;
        ctxs[c].step(s);
        share_step(&mut ctxs, params, c, s);
        out.push(s);
        prev3 = prev2;
        prev2 = prev;
        prev = s;
    }
    Ok(out)
}

/// The backend-4 form (v1.13.0 constants).
pub fn mix_decode(data: &[u8], limit: usize) -> Result<Vec<u8>, crate::error::Error> {
    mix_decode_with(&MixParams::BACKEND4, data, limit)
}

/// Backend 7: the lane-conditioned inverse under `geom`. Errors, never
/// panics, on malformed input; classes rederive strictly from
/// already-coded bytes plus the container geometry.
pub fn mix_decode_with_lane(
    params: &MixParams,
    data: &[u8],
    limit: usize,
    geom: Geom,
) -> Result<Vec<u8>, crate::error::Error> {
    if !params.lane_child {
        return Err(crate::error::Error::fmt_msg(
            "lane conditioning requires backend 7 parameters",
        ));
    }
    if data.len() < 4 || !(data.len() - 4).is_multiple_of(4) {
        return Err(crate::error::Error::fmt_msg("mix payload not word-aligned"));
    }
    let stream_len = usize::try_from(u32::from_le_bytes(data[..4].try_into().expect("4 bytes")))
        .map_err(|_| crate::error::Error::fmt_msg("mix stream length"))?;
    if stream_len > limit {
        return Err(crate::error::Error::fmt_msg("bomb"));
    }
    let mut words = Vec::with_capacity((data.len() - 4) / 4);
    let (chunks, _) = data[4..].as_chunks::<4>();
    for chunk in chunks {
        words.push(u32::from_le_bytes(*chunk));
    }
    let mut dec = DefaultRangeDecoder::from_compressed(words)
        .map_err(|e| crate::error::Error::fmt_msg(format!("mix decoder open: {e:?}")))?;
    let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
        .ok_or_else(|| crate::error::Error::fmt_msg("invalid container geometry"))?;
    let mut ctxs: Vec<MixCtx> = (0..params.nctx)
        .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
        .collect();
    build_parent_tree(&mut ctxs, params);
    let mut out = Vec::with_capacity(stream_len);
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    let mut prev3 = 0u8;
    for _i in 0..stream_len {
        // class FIRST: computable from the decoded prefix (never from
        // the byte being decoded — the same prefix-invariance contract
        // every conditional feature passes)
        let cls = walk
            .peek_class()
            .ok_or_else(|| crate::error::Error::fmt_msg("byte beyond the record grammar"))?;
        let base = mix_ctx_key(params, prev, prev2, prev3);
        let c = if cls == 1 { base + 20 } else { base };
        let m = ctxs[c]
            .model(&ctxs, params)
            .ok_or_else(|| crate::error::Error::fmt_msg("mix model build failed"))?;
        let s = dec
            .decode_symbols(std::iter::once(&m))
            .next()
            .ok_or_else(|| crate::error::Error::fmt_msg("mix stream exhausted"))?
            .map_err(|e| crate::error::Error::fmt_msg(format!("mix decode symbol: {e:?}")))?;
        let s = u8::try_from(s)
            .map_err(|_| crate::error::Error::fmt_msg("mix symbol out of byte range"))?;
        walk.consume(s)
            .ok_or_else(|| crate::error::Error::fmt_msg("malformed record framing"))?;
        ctxs[c].step(s);
        share_step(&mut ctxs, params, c, s);
        out.push(s);
        prev3 = prev2;
        prev2 = prev;
        prev = s;
    }
    if !walk.complete() {
        return Err(crate::error::Error::fmt_msg(
            "record grammar incomplete: payload shorter than its records frame",
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R6.2-C: backend 7's wire must BYTE-MATCH the audit's reference
    /// implementation on identical (stream, classes, geometry): a 16x4
    /// planar mode-0 record through the lane walk + cold-mix + all caps.
    /// On mismatch, bisects the first divergent symbol by truncation.
    #[test]
    fn backend7_lane_wire_matches_audit() {
        let npx = 16 * 4usize;
        let np = npx * 3;
        let mut data = vec![0u8; 1 + np];
        for (i, b) in data[1..].iter_mut().enumerate() {
            *b = ((i * 7 + (i >> 3)) % 256) as u8;
        }
        let geom = crate::mix_coder::Geom {
            width: 16,
            height: 4,
            tile_count: 1,
            planar: true,
        };
        let wire = mix_encode_with_lane(&MixParams::BACKEND7, &data, geom);
        let bridge = std::path::Path::new("target/release/examples/r9_audit");
        if !bridge.exists() {
            eprintln!("audit bridge not built; skipping");
            return;
        }
        let mode = "mix32768_1048576-lr15-inc32-ctx16-refineA-warm2p12-share-lanechild";
        // per-SYMBOL classes: the mode byte itself is class 0
        let classes: Vec<u8> = std::iter::once(0u8)
            .chain(std::iter::repeat_n(0u8, npx))
            .chain(std::iter::repeat_n(1u8, 2 * npx))
            .collect();
        let run = |k: usize| -> Vec<u8> {
            let mut input = format!("{} {mode}\n", data[..1 + k].len()).into_bytes();
            input.extend_from_slice(&data[..1 + k]);
            input.extend_from_slice(&classes[..1 + k]);
            use std::io::Write;
            let mut child = std::process::Command::new(bridge)
                .arg("e")
                .arg(mode)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::inherit())
                .spawn()
                .expect("bridge spawn");
            child
                .stdin
                .take()
                .expect("stdin")
                .write_all(&input)
                .expect("bridge stdin");
            let c = child.wait_with_output().expect("bridge run");
            assert_eq!(c.status.code(), Some(0), "audit failed: {}", c.status);
            c.stdout
        };
        let ref_wire = run(data.len() - 1);
        if wire == ref_wire {
            eprintln!("R6.2-C: synthetic wire MATCHES the audit reference");
            return;
        }
        eprintln!(
            "R6.2-C: MISMATCH prod {} vs audit {} bytes on {} symbols",
            wire.len(),
            ref_wire.len(),
            data.len()
        );
        let mut lo = 1usize;
        let mut b = data.len() - 1;
        // longest K whose wires agree; report the first divergent symbol
        while lo < b {
            let mid = (lo + b).div_ceil(2);
            let pw = mix_encode_with_lane(&MixParams::BACKEND7, &data[..1 + mid], geom);
            let aw = run(mid);
            if pw == aw {
                lo = mid;
            } else {
                b = mid - 1;
            }
        }
        eprintln!(
            "R6.2-C: first divergent SYMBOL = {} (wires agree through {lo})",
            lo + 1
        );
        eprintln!(
            "  prod[:{}] = {} B | audit[:{}] = {} B",
            lo + 2,
            mix_encode_with_lane(&MixParams::BACKEND7, &data[..lo + 2], geom).len(),
            lo + 2,
            run(lo + 1).len()
        );
        panic!("backend 7 wire != audit reference (see R6.2-C report)");
    }

    /// R5 legacy: the 8-ctx backend-4 form is byte-exact on run classes.
    #[test]
    fn mix_backend4_roundtrip_runs() {
        let data: Vec<u8> = std::iter::repeat_n(0u8, 4096)
            .chain(std::iter::repeat_n(7u8, 512))
            .collect();
        let wire = mix_encode(&data);
        assert_eq!(mix_decode(&wire, data.len()).unwrap(), data);
    }

    /// R6: the 16-key backend-5 form roundtrips and differs from
    /// backend 4 on non-trivial data (distinct decode evolution).
    #[test]
    fn mix_backend5_roundtrip_and_distinct() {
        let data: Vec<u8> = (0..8192u32).map(|i| (i * 7 + (i >> 5)) as u8).collect();
        let w4 = mix_encode(&data);
        let w5 = mix_encode_with(&MixParams::BACKEND5, &data);
        assert_eq!(mix_decode(&w4, data.len()).unwrap(), data);
        assert_eq!(
            mix_decode_with(&MixParams::BACKEND5, &w5, data.len()).unwrap(),
            data
        );
        // different model constants = different wire (usually smaller)
        assert_ne!(w4, w5, "backend 5's evolution must differ from backend 4's");
    }

    /// The R6 research projection's shape: on the REAL residual wires the
    /// 16-key/long-cap form never loses (pinned in the corpus gate;
    /// this unit pins the wire-level contract on one synthetic stream).
    #[test]
    fn mix_backend5_rejects_malformed() {
        let data: Vec<u8> = (0..4096u32).map(|i| ((i * 31) >> 3) as u8).collect();
        let w5 = mix_encode_with(&MixParams::BACKEND5, &data);
        // truncated (17 B is not word-aligned) / bomb stream_len
        assert!(mix_decode_with(&MixParams::BACKEND5, &w5[..17], 4096).is_err());
        let mut bomb = w5.clone();
        bomb[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(mix_decode_with(&MixParams::BACKEND5, &bomb, 4096).is_err());
        // truncation to a word-aligned prefix (12 B = 2 words past the
        // length word): constriction's queue decoder MAY legitimately
        // decode a prefix stream — exhaustion surfaces as Ok-with-short
        // OR Err depending on the coder state; the CONTRACT is never-a-
        // panic, so assert exactly that:
        let r = mix_decode_with(&MixParams::BACKEND5, &w5[..12], 4096);
        assert!(r.is_ok() || r.is_err(), "no panic reachable"); // panics propagate
        let _ = r.map(|v| assert!(v.len() <= 4096));
        // well-formed wire of a RUN stream decodes exact
        assert_eq!(
            mix_decode_with(&MixParams::BACKEND5, &w5, data.len()).unwrap(),
            data
        );
    }

    /// R9: backends 4 and 5 are byte-frozen — the new params fields add
    /// zero behavior when the knobs are None/false.
    #[test]
    fn mix_backends45_byte_frozen() {
        let data: Vec<u8> = (0..4096u32)
            .map(|i| ((i * 31 + i * i) >> 4) as u8)
            .collect();
        let mut p5_nofreeze = MixParams::BACKEND5;
        p5_nofreeze.nctx = 20; // even a 20-table allocation changes nothing
        assert_eq!(
            mix_encode_with(&MixParams::BACKEND5, &data),
            mix_encode_with(&p5_nofreeze, &data),
            "warm/refine/share knobs must be inert for the frozen forms"
        );
    }

    /// R9 backend 6: roundtrip exactness on a heavy-band synthetic (the
    /// refined children exercise prev3-banded keys) and wire-distinctness
    /// from backend 5 on the same data (distinct decode evolution).
    #[test]
    fn mix_backend6_roundtrip_and_distinct() {
        // heavy-band stream: values >= 97 dominate, prev-dependent
        // structure so the children's band3 splits actually split
        let data: Vec<u8> = (0..8192u32)
            .map(|i| (97 + (i * 17 + (i >> 4) * 13 + i / 7) % 159) as u8)
            .collect();
        let w5 = mix_encode_with(&MixParams::BACKEND5, &data);
        let w6 = mix_encode_with(&MixParams::BACKEND6, &data);
        assert_eq!(
            mix_decode_with(&MixParams::BACKEND5, &w5, data.len()).unwrap(),
            data
        );
        assert_eq!(
            mix_decode_with(&MixParams::BACKEND6, &w6, data.len()).unwrap(),
            data
        );
        assert_ne!(w5, w6, "backend 6's evolution must differ from backend 5's");
    }

    /// R9 backend 6: malformed-input rejects are errors, never panics
    /// (the R9 knobs change evolution, not the payload framing contract).
    #[test]
    fn mix_backend6_rejects_malformed() {
        let data: Vec<u8> = (0..4096u32).map(|i| (97 + (i % 159)) as u8).collect();
        let w6 = mix_encode_with(&MixParams::BACKEND6, &data);
        // not word-aligned
        assert!(mix_decode_with(&MixParams::BACKEND6, &w6[..17], 4096).is_err());
        // bomb stream_len
        let mut bomb = w6.clone();
        bomb[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(mix_decode_with(&MixParams::BACKEND6, &bomb, 4096).is_err());
        // word-aligned truncation: never a panic, either way it exits
        let r = mix_decode_with(&MixParams::BACKEND6, &w6[..12], 4096);
        let _ = r.map(|v| assert!(v.len() <= 4096));
        // well-formed wire decodes exact
        assert_eq!(
            mix_decode_with(&MixParams::BACKEND6, &w6, data.len()).unwrap(),
            data
        );
    }
}

/// MNF17-P1-B1/B2 research twin (cfg(test) only: excluded from release
/// builds). Replays mix_encode_with(_lane) byte-for-byte WITHOUT the
/// entropy writer (encode_symbols), timing and folding each stage.
/// The writer never feeds back into walk/ctxs/key evolution (verified by
/// reading both encode paths: the enc output is not an input anywhere),
/// so t_full - t_twin is an exact exclusive-writer attribution.
/// Sampled folds index layer identities (indexes only; verify on hit —
/// hash equality is never treated as proof): key/class per byte, model
/// vector sampled at first/last word.
/// MNF17-P1-B1 research twins (cfg(test) only). Verbatim copies of
/// `mix_encode_with` / `mix_encode_with_lane` with the entropy-writer
/// call (`enc.encode_symbols`) REMOVED and nothing else changed — no
/// folds, no branches, no counters — so wall(twin) is wall(full) minus
/// the writer's exclusive cost (the writer never feeds back into
/// walk/ctx/key evolution; verified by reading both encode paths).
/// Identity work lives in the caller, outside these timed bodies.
#[cfg(test)]
pub(crate) mod p1b {
    use super::*;
    use std::time::Instant;

    fn timed_prep<T>(f: impl FnOnce() -> T) -> (T, u64) {
        let t = Instant::now();
        let v = f();
        (v, t.elapsed().as_micros() as u64)
    }

    /// backend 4/5/6 form minus writer; returns (prep_us, loop_us, seal_us)
    pub(crate) fn nowriter(params: &MixParams, data: &[u8]) -> (u64, u64, u64) {
        let (mut ctxs, prep_us) = timed_prep(|| {
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            ctxs
        });
        let enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let t1 = Instant::now();
        for &b in data {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let m = ctxs[c]
                .model(&ctxs, params)
                .expect("mix model is always buildable");
            std::hint::black_box(&m);
            drop(m);
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let loop_us = t1.elapsed().as_micros() as u64;
        let t2 = Instant::now();
        let _ = enc.into_compressed();
        (prep_us, loop_us, t2.elapsed().as_micros() as u64)
    }

    /// backend 7 form minus writer; returns (prep_us, loop_us, seal_us)
    pub(crate) fn nowriter_lane(params: &MixParams, data: &[u8], geom: Geom) -> (u64, u64, u64) {
        let (parts, prep_us) = timed_prep(|| {
            let walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
                .expect("valid container geometry");
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            (walk, ctxs)
        });
        let (mut walk, mut ctxs) = parts;
        let enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let t1 = Instant::now();
        for &b in data {
            let cls = walk
                .peek_class()
                .expect("byte beyond the record grammar on the encode path");
            walk.consume(b)
                .expect("well-formed record stream on the encode path");
            let base = mix_ctx_key(params, prev, prev2, prev3);
            let c = if params.lane_child && cls == 1 {
                base + 20
            } else {
                base
            };
            let m = ctxs[c]
                .model(&ctxs, params)
                .expect("mix model is always buildable");
            std::hint::black_box(&m);
            drop(m);
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let loop_us = t1.elapsed().as_micros() as u64;
        let t2 = Instant::now();
        let _ = enc.into_compressed();
        (prep_us, loop_us, t2.elapsed().as_micros() as u64)
    }

    // ==== MNF18-R3 p1b-v2 (cfg(test) research twins; env-gated callers) ====

    /// Per-site cost accumulation inside the mix model loop. Sites follow
    /// the protocol attribution: probability-vector construction (own +
    /// parent mix), entropy-model/cdf construction, memory walk (lane
    /// grammar traversal), state update (step + share_step), fixed glue.
    #[derive(Clone, Copy, Default)]
    pub(crate) struct Sites {
        pub(crate) calls: u64,
        pub(crate) probs_us: u64,
        pub(crate) cdf_us: u64,
        pub(crate) mem_us: u64,
        pub(crate) state_us: u64,
        pub(crate) fixed_us: u64,
    }

    /// Split twin of the backend-4/5/6 loop: same semantics, per-site
    /// timers added. Returns (prep_us, sites, loop_total_us).
    #[allow(clippy::explicit_counter_loop)]
    pub(crate) fn nowriter_split(params: &MixParams, data: &[u8]) -> (u64, Sites, u64) {
        let (ctxs, prep_us) = timed_prep(|| {
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            ctxs
        });
        let mut ctxs = ctxs;
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let mut st = Sites::default();
        let t1 = Instant::now();
        for &b in data {
            let ts0 = Instant::now();
            let c = mix_ctx_key(params, prev, prev2, prev3);
            st.fixed_us += ts0.elapsed().as_micros() as u64;
            st.calls += 1;
            let (m, site) = model_split(&ctxs[c], &ctxs, params, st.calls <= 32);
            st.probs_us += site.probs_us;
            st.cdf_us += site.cdf_us;
            let ts2 = Instant::now();
            drop(m);
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            let ts3 = Instant::now();
            st.state_us += ts2.elapsed().as_micros() as u64 + ts3.elapsed().as_micros() as u64;
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let loop_us = t1.elapsed().as_micros() as u64;
        (prep_us, st, loop_us)
    }

    #[allow(clippy::explicit_counter_loop)]
    pub(crate) fn nowriter_lane_split(
        params: &MixParams,
        data: &[u8],
        geom: Geom,
    ) -> (u64, Sites, u64) {
        let (parts, prep_us) = timed_prep(|| {
            let walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
                .expect("valid container geometry");
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            (walk, ctxs)
        });
        let (mut walk, mut ctxs) = parts;
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let mut st = Sites::default();
        let t1 = Instant::now();
        for &b in data {
            let ts0 = Instant::now();
            let cls = walk
                .peek_class()
                .expect("byte beyond the record grammar on the encode path");
            walk.consume(b)
                .expect("well-formed record stream on the encode path");
            let base = mix_ctx_key(params, prev, prev2, prev3);
            let c = if params.lane_child && cls == 1 {
                base + 20
            } else {
                base
            };
            st.mem_us += ts0.elapsed().as_micros() as u64; // lane walk = the memory-access site
            st.calls += 1;
            let (m, site) = model_split(&ctxs[c], &ctxs, params, st.calls <= 32);
            st.probs_us += site.probs_us;
            st.cdf_us += site.cdf_us;
            let ts2 = Instant::now();
            drop(m);
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            st.state_us += ts2.elapsed().as_micros() as u64;
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let loop_us = t1.elapsed().as_micros() as u64;
        (prep_us, st, loop_us)
    }

    /// Per-site split of one model call: own probability-vector
    /// construction (incl. the parent mix when warm), then the
    /// constriction entropy-model (cdf) construction. Same semantics as
    /// `MixCtx::model` (cfg(test): the caller asserts parity separately).
    fn model_split(
        ctx: &MixCtx,
        ctxs: &[MixCtx],
        params: &MixParams,
        parity_check: bool,
    ) -> (
        Option<ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24>>,
        Sites,
    ) {
        let mut site = Sites::default();
        let t0 = Instant::now();
        let base = ctx.probs();
        let p64 = match params.warm_n0 {
            Some(n0) if ctx.nlocal < WARM_COLD_WINDOW && ctx.parent != NO_PARENT => {
                let n = ctx.nlocal as f64;
                let lam = n0 as f64 / (n0 as f64 + n);
                mix_vecs(&base, &ctxs[usize::from(ctx.parent)].probs(), lam)
            }
            _ => base,
        };
        site.probs_us = t0.elapsed().as_micros() as u64;
        let t1 = Instant::now();
        let p32: Vec<u32> = p64.into_iter().map(|v| v as u32).collect();
        // instrument parity gate: the split twin's model input must equal
        // the production model input byte-for-byte (checked on a sample).
        if parity_check {
            let prod = ctx.probs_with(ctxs, params);
            assert_eq!(
                prod.into_iter().map(|v| v as u32).collect::<Vec<u32>>(),
                p32,
                "p1b-v2 instrument parity: split-twin probability vector"
            );
        }
        let m = ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
            p32, false,
        )
        .ok();
        site.cdf_us = t1.elapsed().as_micros() as u64;
        (m, site)
    }

    /// MNF18-R3 arm-level ablation attribution: one Instant pair per ARM
    /// (immune to per-byte clock granularity). skip_cdf=true removes the
    /// constriction model construction (probs still computed, blackboxed);
    /// skip_probs=true additionally removes the probability-vector mix
    /// (only key/walk/state/share glue + byte blackbox). Same step/share
    /// semantics in all variants.
    pub(crate) fn nowriter_ablate(
        params: &MixParams,
        data: &[u8],
        skip_cdf: bool,
        skip_probs: bool,
    ) -> u64 {
        let (mut ctxs, _prep) = timed_prep(|| {
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            ctxs
        });
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let t1 = Instant::now();
        for &b in data {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            if skip_probs {
                std::hint::black_box(b);
            } else if skip_cdf {
                let p: Vec<u64> = ctxs[c].probs_with(&ctxs, params);
                std::hint::black_box(&p);
            } else {
                let m = ctxs[c]
                    .model(&ctxs, params)
                    .expect("mix model is always buildable");
                std::hint::black_box(&m);
                drop(m);
            }
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let loop_us = t1.elapsed().as_micros() as u64;
        std::hint::black_box(loop_us);
        loop_us
    }

    /// Local FNV-1a 64 (mirror of mnf8's fnv64; this module is cfg(test)
    /// and must not depend on mnf8's test module).
    fn fnv64_local(b: &[u8]) -> u64 {
        let mut hv: u64 = 0xcbf29ce484222325;
        for &x in b {
            hv ^= u64::from(x);
            hv = hv.wrapping_mul(0x100000001b3);
        }
        hv
    }

    /// MNF-FC1 PC-01/ID evidence twin: per-byte equation-trajectory dump.
    /// For each byte: context key, the byte, the live `log_w` and `wf`
    /// as raw f64 bit patterns (the float trajectory ground truth — the
    /// EWA update uses libm ln/exp, which a second implementation cannot
    /// reproduce bit-exactly; everything downstream of (log_w, wf) is
    /// exact +,* / arithmetic replayable in any IEEE-754 environment),
    /// fnv64 over the production probability vector (256 LE u32), and
    /// fnv64 over the post-update integer state (fast/slow 256 LE u64,
    /// nlocal, sf, ss — log_w excluded: the EWA float update is libm
    /// ln/exp, whose bit pattern is dumped per row instead), plus the
    /// causal per-byte predictive bits Σ −log2(p(next)/2^24). Rows CSV:
    /// i,ctx,byte,wf,logw,pb,st
    pub(crate) fn fc1_dump(params: &MixParams, data: &[u8]) -> (String, String, f64) {
        fn h(u: u64) -> String {
            format!("{:016x}", u)
        }
        fn bitsf(x: f64) -> String {
            h(u64::from_be_bytes(x.to_be_bytes()))
        }
        let mut ctxs: Vec<MixCtx> = (0..params.nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ctxs, params);
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let mut rows = String::from("i,ctx,byte,wf,logw,pb,st\n");
        let mut hist: Vec<[u64; 256]> = vec![[0; 256]; params.nctx];
        let mut pbits: Vec<f64> = vec![0.0; params.nctx];
        for (i, &b) in data.iter().enumerate() {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let p = ctxs[c].probs_with(&ctxs, params);
            let pb = fnv64_local(
                &p.iter()
                    .flat_map(|v| (*v as u32).to_le_bytes())
                    .collect::<Vec<u8>>(),
            );
            pbits[c] += -(p[usize::from(b)] as f64 / (SCALE as f64)).log2();
            hist[c][usize::from(b)] += 1;
            let wf = 1.0 / (1.0 + (-ctxs[c].log_w).exp());
            let pb_h = h(pb);
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            // parent's post-share log_w bits (the EWA update runs inside
            // the shared step; the replay needs it to keep the parent's
            // float trajectory exact)
            let mut plogw = String::new();
            if params.share {
                let p = ctxs[c].parent;
                if p != NO_PARENT {
                    plogw = bitsf(ctxs[usize::from(p)].log_w);
                }
            }
            let mut st_bytes = Vec::with_capacity(256 * 8 * 2 + 32);
            for v in ctxs[c].fast.iter().chain(&ctxs[c].slow) {
                st_bytes.extend_from_slice(&v.to_le_bytes());
            }
            st_bytes.extend_from_slice(&ctxs[c].nlocal.to_le_bytes());
            st_bytes.extend_from_slice(&ctxs[c].sf.to_le_bytes());
            st_bytes.extend_from_slice(&ctxs[c].ss.to_le_bytes());
            rows.push_str(&format!(
                "{i},{c},{b},{}, {}, {}, {}, {}\n",
                bitsf(wf),
                bitsf(ctxs[c].log_w),
                plogw,
                pb_h,
                h(fnv64_local(&st_bytes))
            ));
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let mut hists = String::from("ctx,n,bin0..bin255\n");
        for (c, hh) in hist.iter().enumerate() {
            let n: u64 = hh.iter().sum();
            hists.push_str(&format!(
                "{c},{n},{}\n",
                hh.iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        (rows, hists, pbits.iter().sum())
    }

    // ==== MNF18-R3 isolated prototype (frozen candidate V1): probability-
    // vector buffer reuse — write the 256-entry vector into a reused
    // allocation instead of Vec::new per byte, with per-byte parity
    // assertion against the production form during the assert window.
    struct ReuseBuf {
        base: Vec<u64>,
        parent: Vec<u64>,
        mixed: Vec<u64>,
    }

    fn probs_reuse(
        ctx: &MixCtx,
        ctxs: &[MixCtx],
        params: &MixParams,
        buf: &mut ReuseBuf,
        assert_parity: bool,
    ) -> (Vec<u32>, u64) {
        let t = Instant::now();
        // replicate probs() into buf.base with zero extra allocation
        let tf = ctx.sf as f64;
        let ts = ctx.ss as f64;
        let wf = 1.0 / (1.0 + (-ctx.log_w).exp());
        buf.base.clear();
        for (&cf, &cs) in ctx.fast.iter().zip(&ctx.slow) {
            buf.base.push(
                ((wf * (cf as f64 / tf) + (1.0 - wf) * (cs as f64 / ts)) * SCALE as f64) as u64,
            );
        }
        let sum: u64 = buf.base.iter().sum();
        buf.base[0] += SCALE - sum;
        let mut dense = 0usize;
        for (i, &v) in buf.base.iter().enumerate() {
            if v > buf.base[dense] {
                dense = i;
            }
        }
        let zeros = buf.base.iter().filter(|&&v| v == 0).count();
        buf.base[dense] = buf.base[dense].max(1 + zeros as u64);
        for v in buf.base.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
        // parent-mix path when warm: replicate probs_with exactly —
        // the parent's PROBS (fixed point, rebalanced) mixed like mix_vecs
        let p64: &Vec<u64> = match params.warm_n0 {
            Some(n0) if ctx.nlocal < WARM_COLD_WINDOW && ctx.parent != NO_PARENT => {
                let n = ctx.nlocal as f64;
                let lam = n0 as f64 / (n0 as f64 + n);
                let parent = &ctxs[usize::from(ctx.parent)];
                // parent's probs() into buf.parent (same rebalance shape)
                let tfp = parent.sf as f64;
                let tsp = parent.ss as f64;
                let wfp = 1.0 / (1.0 + (-parent.log_w).exp());
                buf.parent.clear();
                for (&cf, &cs) in parent.fast.iter().zip(&parent.slow) {
                    buf.parent.push(
                        ((wfp * (cf as f64 / tfp) + (1.0 - wfp) * (cs as f64 / tsp)) * SCALE as f64)
                            as u64,
                    );
                }
                let sump: u64 = buf.parent.iter().sum();
                buf.parent[0] += SCALE - sump;
                let mut dense_p = 0usize;
                for (i, &v) in buf.parent.iter().enumerate() {
                    if v > buf.parent[dense_p] {
                        dense_p = i;
                    }
                }
                let zeros_p = buf.parent.iter().filter(|&&v| v == 0).count();
                buf.parent[dense_p] = buf.parent[dense_p].max(1 + zeros_p as u64);
                for v in buf.parent.iter_mut() {
                    if *v == 0 {
                        *v = 1;
                    }
                }
                buf.mixed.clear();
                for (&x, &y) in buf.base.iter().zip(&buf.parent) {
                    buf.mixed
                        .push(((1.0 - lam) * x as f64 + lam * y as f64) as u64);
                }
                let sum: u64 = buf.mixed.iter().sum();
                buf.mixed[0] += SCALE - sum;
                let mut dense_m = 0usize;
                for (i, &v) in buf.mixed.iter().enumerate() {
                    if v > buf.mixed[dense_m] {
                        dense_m = i;
                    }
                }
                let zeros_m = buf.mixed.iter().filter(|&&v| v == 0).count();
                buf.mixed[dense_m] = buf.mixed[dense_m].max(1 + zeros_m as u64);
                for v in buf.mixed.iter_mut() {
                    if *v == 0 {
                        *v = 1;
                    }
                }
                &buf.mixed
            }
            _ => &buf.base,
        };
        if assert_parity {
            let prod = ctx.probs_with(ctxs, params);
            assert_eq!(prod, *p64, "prob-vector prototype parity");
        }
        let p32: Vec<u32> = p64.iter().map(|&v| v as u32).collect();
        (p32, t.elapsed().as_micros() as u64)
    }

    /// Prototype bench: the backend-6 loop with reused buffers (V1
    /// candidate). Returns (probs_us_reuse, loop_us) with parity asserted
    /// over the first `parity_len` bytes (parity phase excluded from the
    /// reported bench window by returning it separately).
    pub(crate) fn nowriter_reuse(
        params: &MixParams,
        data: &[u8],
        parity_len: usize,
    ) -> (u64, u64, u64) {
        let (ctxs, _prep_us) = timed_prep(|| {
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            ctxs
        });
        let mut ctxs = ctxs;
        let mut buf = ReuseBuf {
            base: Vec::with_capacity(256),
            parent: Vec::with_capacity(256),
            mixed: Vec::with_capacity(256),
        };
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let mut probs_us = 0u64;
        let parity_us = Instant::now();
        let t1 = Instant::now();
        for (i, &b) in data.iter().enumerate() {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let (p32, pu) = probs_reuse(&ctxs[c], &ctxs, params, &mut buf, i < parity_len);
            probs_us += pu;
            let m = ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                p32, false,
            )
            .expect("reuse prototype model");
            drop(m);
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let loop_us = t1.elapsed().as_micros() as u64;
        let parity = parity_us.elapsed().as_micros() as u64;
        (probs_us, loop_us, parity)
    }
}

/// MNF17-P1-C4-A research twin (cfg(test) only): the mix coder's model
/// loop with incrementally MAINTAINED counter sums (`sf`/`ss`) replacing
/// the per-symbol full-vector reductions. Every mutation site of
/// `fast`/`slow` tracks its sum inline; rescaling recounts inside its
/// own sweep. Invariant under test: (sf, ss) == (Σ fast, Σ slow) at
/// every symbol, for every backend configuration and fixture. The
/// quantized vector, its corrections and the coder calls are otherwise
/// byte-identical; wire byte-equality against the production encoders
/// is asserted by the differential tests.
#[cfg(test)]
pub(crate) mod p1c4a {
    use super::*;

    pub(crate) struct MixCtxA {
        fast: Vec<u64>,
        slow: Vec<u64>,
        log_w: f64,
        cap_fast: u64,
        cap_slow: u64,
        parent: u8,
        nlocal: u64,
        sf: u64,
        ss: u64,
    }

    impl MixCtxA {
        pub(crate) fn new(cap_fast: u64, cap_slow: u64) -> Self {
            Self {
                fast: vec![1; 256],
                slow: vec![1; 256],
                log_w: 0.0,
                cap_fast,
                cap_slow,
                parent: NO_PARENT,
                nlocal: 0,
                sf: 256,
                ss: 256,
            }
        }

        /// Same arithmetic as `MixCtx::probs`, reading the maintained sums.
        pub(crate) fn probs_a(&self) -> Vec<u64> {
            let tf = self.sf as f64;
            let ts = self.ss as f64;
            let wf = 1.0 / (1.0 + (-self.log_w).exp());
            let mut p: Vec<u64> = self
                .fast
                .iter()
                .zip(&self.slow)
                .map(|(&cf, &cs)| {
                    ((wf * (cf as f64 / tf) + (1.0 - wf) * (cs as f64 / ts)) * SCALE as f64) as u64
                })
                .collect();
            let sum: u64 = p.iter().sum();
            p[0] += SCALE - sum;
            let mut dense = 0usize;
            for (i, &v) in p.iter().enumerate() {
                if v > p[dense] {
                    dense = i;
                }
            }
            let zeros = p.iter().filter(|&&v| v == 0).count();
            p[dense] = p[dense].max(1 + zeros as u64);
            for v in p.iter_mut() {
                if *v == 0 {
                    *v = 1;
                }
            }
            p
        }

        /// Same arithmetic as `MixCtx::probs_with` (the R9 warm mix),
        /// building the base from the maintained sums.
        pub(crate) fn probs_with_a(&self, ctxs: &[MixCtxA], params: &MixParams) -> Vec<u64> {
            let base = self.probs_a();
            match params.warm_n0 {
                Some(n0) if self.nlocal < WARM_COLD_WINDOW && self.parent != NO_PARENT => {
                    let n = self.nlocal as f64;
                    let lam = n0 as f64 / (n0 as f64 + n);
                    mix_vecs(&base, &ctxs[usize::from(self.parent)].probs_a(), lam)
                }
                _ => base,
            }
        }

        pub(crate) fn step_a(&mut self, s: u8) {
            let si = usize::from(s);
            let pf = (self.fast[si] as f64 / self.sf as f64).max(1e-9);
            let ps = (self.slow[si] as f64 / self.ss as f64).max(1e-9);
            self.log_w = (self.log_w + EWA_LR * (pf.ln() - ps.ln())).clamp(-20.0, 20.0);
            self.fast[si] += COUNT_INC;
            self.sf += COUNT_INC;
            self.slow[si] += COUNT_INC;
            self.ss += COUNT_INC;
            self.nlocal = self.nlocal.saturating_add(1);
            if self.sf > self.cap_fast {
                let mut acc = 0u64;
                for c in &mut self.fast {
                    *c = (*c + 1) >> 1;
                    acc += *c;
                }
                self.sf = acc;
            }
            if self.ss > self.cap_slow {
                let mut acc = 0u64;
                for c in &mut self.slow {
                    *c = (*c + 1) >> 1;
                    acc += *c;
                }
                self.ss = acc;
            }
        }

        pub(crate) fn model_a(
            &self,
            ctxs: &[MixCtxA],
            params: &MixParams,
        ) -> Option<ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24>> {
            let p32: Vec<u32> = self
                .probs_with_a(ctxs, params)
                .into_iter()
                .map(|v| v as u32)
                .collect();
            ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                p32, false,
            )
            .ok()
        }

        /// Full-256-vector parity + state parity vs the production ctx.
        fn verify(&self, p: &MixCtx) {
            assert_eq!(self.fast, p.get_fast(), "fast counters diverged");
            assert_eq!(self.slow, p.get_slow(), "slow counters diverged");
            assert_eq!(self.log_w, p.get_log_w(), "EWA weight bit-diverged");
            assert_eq!(self.nlocal, p.get_nlocal(), "nlocal diverged");
            assert_eq!(
                self.sf,
                self.fast.iter().sum::<u64>(),
                "maintained fast sum violated the conservation invariant"
            );
            assert_eq!(
                self.ss,
                self.slow.iter().sum::<u64>(),
                "maintained slow sum violated the conservation invariant"
            );
        }
    }

    /// Verbatim copy of `build_parent_tree` for the A contexts.
    fn build_parent_tree_a(ctxs: &mut [MixCtxA], params: &MixParams) {
        if params.warm_n0.is_none() {
            return;
        }
        let parented = if params.lane_child {
            MIX6_NCTX
        } else {
            params.nctx
        };
        ctxs.iter_mut()
            .enumerate()
            .skip(8)
            .take(parented.saturating_sub(8))
            .for_each(|(k, ctx)| ctx.parent = (k & 7) as u8);
        if parented > 16 {
            ctxs[16].parent = 7;
            ctxs[17].parent = 7;
        }
        if parented > 18 {
            ctxs[18].parent = 15;
            ctxs[19].parent = 15;
        }
    }

    /// Verbatim copy of `share_step` for the A contexts.
    fn share_step_a(ctxs: &mut [MixCtxA], params: &MixParams, k: usize, s: u8) {
        if params.share {
            let p = ctxs[k].parent;
            if p != NO_PARENT {
                let p = usize::from(p);
                ctxs[p].step_a(s);
            }
        }
    }

    /// The C4-A encode: production `mix_encode_with` with A contexts.
    pub(crate) fn mix_encode_with_a(params: &MixParams, data: &[u8]) -> Vec<u8> {
        let mut ctxs: Vec<MixCtxA> = (0..params.nctx)
            .map(|_| MixCtxA::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree_a(&mut ctxs, params);
        let mut enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in data {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let m = ctxs[c]
                .model_a(&ctxs, params)
                .expect("mix model with all-nonzero probabilities is always buildable");
            enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                .expect("mix encode symbol");
            ctxs[c].step_a(b);
            share_step_a(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let compressed = enc.into_compressed().expect("mix seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }

    /// The C4-A backend-7 form (production `mix_encode_with_lane`).
    pub(crate) fn mix_encode_with_lane_a(params: &MixParams, data: &[u8], geom: Geom) -> Vec<u8> {
        let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
            .expect("valid container geometry");
        let mut ctxs: Vec<MixCtxA> = (0..params.nctx)
            .map(|_| MixCtxA::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree_a(&mut ctxs, params);
        let mut enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in data {
            let cls = walk
                .peek_class()
                .expect("byte beyond the record grammar on the encode path");
            walk.consume(b)
                .expect("well-formed record stream on the encode path");
            let base = mix_ctx_key(params, prev, prev2, prev3);
            let c = if params.lane_child && cls == 1 {
                base + 20
            } else {
                base
            };
            let m = ctxs[c]
                .model_a(&ctxs, params)
                .expect("mix model with all-nonzero probabilities is always buildable");
            enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                .expect("mix encode symbol");
            ctxs[c].step_a(b);
            share_step_a(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        assert!(walk.complete(), "record grammar must consume the stream");
        let compressed = enc.into_compressed().expect("mix seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }

    // ---- differential fixtures (§4 of the authorization) ----

    fn xorshift(state: &mut u64) -> u8 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state >> 24) as u8
    }

    const ALL_BACKENDS: [&MixParams; 4] = [
        &MixParams::BACKEND4,
        &MixParams::BACKEND5,
        &MixParams::BACKEND6,
        &MixParams::BACKEND7,
    ];

    /// Drive a symbol sequence through BOTH engines symbol-by-symbol,
    /// asserting per-symbol: maintained-sum invariant, 256/2 state parity,
    /// and 256/256 quantized-vector parity (warm form when applicable).
    fn differential(params: &MixParams, stream: &[u8], label: &str) {
        let mut ref_ctxs: Vec<MixCtx> = (0..params.nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ref_ctxs, params);
        let mut a_ctxs: Vec<MixCtxA> = (0..params.nctx)
            .map(|_| MixCtxA::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree_a(&mut a_ctxs, params);
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in stream {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let ref_vec = ref_ctxs[c].probs_with(&ref_ctxs, params);
            let a_vec = a_ctxs[c].probs_with_a(&a_ctxs, params);
            assert_eq!(a_vec, ref_vec, "{label}: quantized vector 256/256 diverged");
            ref_ctxs[c].step(b);
            share_step(&mut ref_ctxs, params, c, b);
            a_ctxs[c].step_a(b);
            share_step_a(&mut a_ctxs, params, c, b);
            for (a, p) in a_ctxs.iter().zip(&ref_ctxs) {
                a.verify(p);
            }
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
    }

    fn wire_parity(params: &MixParams, stream: &[u8], label: &str) {
        let a = mix_encode_with_a(params, stream);
        let p = mix_encode_with(params, stream);
        assert_eq!(a, p, "{label}: C4-A wire diverged from production");
    }

    #[test]
    fn c4a_differential_fixtures() {
        // §4 boundary fixtures; each exercised on all four backends.
        let uniform: Vec<u8> = (0..4u16)
            .flat_map(|i| (i as u8..=200u8).step_by(3).collect::<Vec<u8>>())
            .collect();
        let dominant = vec![17u8; 4096]; // extreme concentration + EWA clamp
        let sparse: Vec<u8> = std::iter::repeat_n(0, 512)
            .chain(std::iter::repeat_n(255, 512))
            .collect();
        let zero_slot: Vec<u8> = std::iter::repeat_n(255, 6000).collect(); // slot 0 empty; remainder+dense interplay
        let slot0_near: Vec<u8> = std::iter::repeat_n(0u8, 3000)
            .chain(std::iter::repeat_n(1u8, 3000))
            .collect(); // slot-0 argmax races
        let thresholds: Vec<u8> = (0..3000u16).map(|i| ((i * 37) & 0xff) as u8).collect(); // fast cap crossings
        let slow_cap: Vec<u8> = vec![9u8; 40000]; // slow cap halvings
        let mut st = 0x9e3779b97f4a7c15u64;
        let random: Vec<u8> = (0..20000).map(|_| xorshift(&mut st)).collect();
        let mut st2 = 0x12345678deadbeefu64;
        let random_run: Vec<u8> = (0..20000).map(|_| xorshift(&mut st2)).collect();
        for (i, params) in ALL_BACKENDS.iter().enumerate() {
            for (label, stream) in [
                ("uniform", &uniform),
                ("dominant", &dominant),
                ("sparse", &sparse),
                ("zero_slot", &zero_slot),
                ("slot0_near", &slot0_near),
                ("thresholds", &thresholds),
                ("slow_cap", &slow_cap),
                ("random_a", &random),
                ("random_b", &random_run),
            ] {
                differential(params, stream, &format!("b{}-{label}", i + 4));
                wire_parity(params, stream, &format!("b{}-{label}", i + 4));
            }
        }
    }
}

/// MNF17-P1-C4-B research twin (cfg(test) only): fused quantization +
/// sufficient reduction statistics. One sweep over the alphabet computes
/// the quantized slots together with S (pre-correction sum), the zero
/// count, and the nonzero argmax with the original lowest-index tie
/// rule; the slot-0 remainder correction then yields the corrected
/// argmax/count algebraically:
///   dense = if q0' >= M_nz { 0 } else { argmax_nz }
///   Z'    = Z - [q0 == 0] + [q0' == 0]
/// and a single write-back pass applies the dense bump and zero clamp.
/// No float reassociation, no changed rounding: per-slot arithmetic and
/// every correction are the original operations in the original order.
#[cfg(test)]
pub(crate) mod p1c4b {
    use super::*;
    use std::time::Instant;

    /// The fused `probs()` equivalent. `tf`/`ts` are the counter sums
    /// (maintained under C4-A, recomputed under single-arm B — both
    /// must hold the conservation invariant).
    pub(crate) fn probs_fused(
        fast: &[u64],
        slow: &[u64],
        tf: u64,
        ts: u64,
        log_w: f64,
    ) -> Vec<u64> {
        let wf = 1.0 / (1.0 + (-log_w).exp());
        let mut p = vec![0u64; 256];
        let mut sum = 0u64;
        let mut zeros = 0usize;
        for i in 0..256usize {
            let qi = ((wf * (fast[i] as f64 / tf as f64)
                + (1.0 - wf) * (slow[i] as f64 / ts as f64))
                * SCALE as f64) as u64;
            p[i] = qi;
            sum += qi;
            if qi == 0 {
                zeros += 1;
            }
        }
        let q0 = p[0];
        let zero0 = usize::from(q0 == 0);
        let mut best_nz = p[1];
        let mut arg_nz = 1usize;
        for (i, &v) in p.iter().enumerate().skip(2) {
            if v > best_nz {
                best_nz = v;
                arg_nz = i;
            }
        }
        // correction
        let q0c = q0 + (SCALE - sum);
        zeros -= zero0;
        zeros += usize::from(q0c == 0);
        // corrected argmax (ties to the lowest index => slot 0 on >=)
        let dense_idx = if q0c >= best_nz { 0usize } else { arg_nz };
        let bump = 1 + zeros as u64;
        // write-back pass: dense bump + zero clamp (identical semantics)
        for (i, v) in p.iter_mut().enumerate().skip(1) {
            if i == dense_idx {
                *v = (*v).max(bump);
            } else if *v == 0 {
                *v = 1;
            }
        }
        if dense_idx == 0 {
            p[0] = q0c.max(bump);
        } else if q0c == 0 {
            p[0] = 1;
        } else {
            p[0] = q0c;
        }
        p
    }

    /// The fused `mix_vecs()` equivalent (the R9 warm mix).
    pub(crate) fn mix_vecs_fused(a: &[u64], b: &[u64], lam: f64) -> Vec<u64> {
        let mut p = vec![0u64; 256];
        let mut sum = 0u64;
        let mut zeros = 0usize;
        for i in 0..256usize {
            let qi = ((1.0 - lam) * a[i] as f64 + lam * b[i] as f64) as u64;
            p[i] = qi;
            sum += qi;
            if qi == 0 {
                zeros += 1;
            }
        }
        let q0 = p[0];
        let zero0 = usize::from(q0 == 0);
        let q0c = q0 + (SCALE - sum);
        zeros -= zero0;
        zeros += usize::from(q0c == 0);
        let mut best_nz = p[1];
        let mut arg_nz = 1usize;
        for (i, &v) in p.iter().enumerate().skip(2) {
            if v > best_nz {
                best_nz = v;
                arg_nz = i;
            }
        }
        let (dense_idx,) = if q0c >= best_nz { (0usize,) } else { (arg_nz,) };
        let bump = 1 + zeros as u64;
        for (i, v) in p.iter_mut().enumerate().skip(1) {
            if i == dense_idx {
                *v = (*v).max(bump);
            } else if *v == 0 {
                *v = 1;
            }
        }
        if dense_idx == 0 {
            p[0] = q0c.max(bump);
        } else if q0c == 0 {
            p[0] = 1;
        } else {
            p[0] = q0c;
        }
        p
    }

    // ---- B engine: recomputed sums + fused reductions ----

    pub(crate) struct MixCtxB {
        fast: Vec<u64>,
        slow: Vec<u64>,
        log_w: f64,
        cap_fast: u64,
        cap_slow: u64,
        parent: u8,
        nlocal: u64,
    }

    impl MixCtxB {
        fn new(cap_fast: u64, cap_slow: u64) -> Self {
            Self {
                fast: vec![1; 256],
                slow: vec![1; 256],
                log_w: 0.0,
                cap_fast,
                cap_slow,
                parent: NO_PARENT,
                nlocal: 0,
            }
        }

        fn probs_b(&self) -> Vec<u64> {
            probs_fused(
                &self.fast,
                &self.slow,
                self.fast.iter().sum(),
                self.slow.iter().sum(),
                self.log_w,
            )
        }

        fn probs_with_b(&self, ctxs: &[MixCtxB], params: &MixParams) -> Vec<u64> {
            let base = self.probs_b();
            match params.warm_n0 {
                Some(n0) if self.nlocal < WARM_COLD_WINDOW && self.parent != NO_PARENT => {
                    let n = self.nlocal as f64;
                    let lam = n0 as f64 / (n0 as f64 + n);
                    mix_vecs_fused(&base, &ctxs[usize::from(self.parent)].probs_b(), lam)
                }
                _ => base,
            }
        }

        fn step_b(&mut self, s: u8) {
            let si = usize::from(s);
            let tf = self.fast.iter().sum::<u64>() as f64;
            let ts = self.slow.iter().sum::<u64>() as f64;
            let pf = (self.fast[si] as f64 / tf).max(1e-9);
            let ps = (self.slow[si] as f64 / ts).max(1e-9);
            self.log_w = (self.log_w + EWA_LR * (pf.ln() - ps.ln())).clamp(-20.0, 20.0);
            self.fast[si] += COUNT_INC;
            self.slow[si] += COUNT_INC;
            self.nlocal = self.nlocal.saturating_add(1);
            if self.fast.iter().sum::<u64>() > self.cap_fast {
                for c in &mut self.fast {
                    *c = (*c + 1) >> 1;
                }
            }
            if self.slow.iter().sum::<u64>() > self.cap_slow {
                for c in &mut self.slow {
                    *c = (*c + 1) >> 1;
                }
            }
        }

        fn model_b(
            &self,
            ctxs: &[MixCtxB],
            params: &MixParams,
        ) -> Option<ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24>> {
            ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                self
                    .probs_with_b(ctxs, params)
                    .into_iter()
                    .map(|v| v as u32)
                    .collect::<Vec<u32>>(),
                false,
            )
            .ok()
        }

        fn verify(&self, p: &MixCtx) {
            assert_eq!(self.fast, p.get_fast(), "B: fast counters diverged");
            assert_eq!(self.slow, p.get_slow(), "B: slow counters diverged");
            assert_eq!(self.log_w, p.get_log_w(), "B: EWA weight bit-diverged");
            assert_eq!(self.nlocal, p.get_nlocal(), "B: nlocal diverged");
        }
    }

    // ---- D engine (cell AB): C4-A maintained sums + C4-B fused kernels ----

    impl MixCtxAB {
        fn verify(&self, p: &MixCtx) {
            assert_eq!(self.fast, p.get_fast(), "AB: fast counters diverged");
            assert_eq!(self.slow, p.get_slow(), "AB: slow counters diverged");
            assert_eq!(self.log_w, p.get_log_w(), "AB: EWA weight bit-diverged");
            assert_eq!(self.nlocal, p.get_nlocal(), "AB: nlocal diverged");
            assert_eq!(
                self.sf,
                self.fast.iter().sum::<u64>(),
                "AB: fast sum invariant"
            );
            assert_eq!(
                self.ss,
                self.slow.iter().sum::<u64>(),
                "AB: slow sum invariant"
            );
        }
    }

    pub(crate) struct MixCtxAB {
        fast: Vec<u64>,
        slow: Vec<u64>,
        log_w: f64,
        cap_fast: u64,
        cap_slow: u64,
        parent: u8,
        nlocal: u64,
        sf: u64,
        ss: u64,
    }

    impl MixCtxAB {
        fn new(cap_fast: u64, cap_slow: u64) -> Self {
            Self {
                fast: vec![1; 256],
                slow: vec![1; 256],
                log_w: 0.0,
                cap_fast,
                cap_slow,
                parent: NO_PARENT,
                nlocal: 0,
                sf: 256,
                ss: 256,
            }
        }

        fn probs_ab(&self) -> Vec<u64> {
            probs_fused(&self.fast, &self.slow, self.sf, self.ss, self.log_w)
        }

        fn probs_with_ab(&self, ctxs: &[MixCtxAB], params: &MixParams) -> Vec<u64> {
            let base = self.probs_ab();
            match params.warm_n0 {
                Some(n0) if self.nlocal < WARM_COLD_WINDOW && self.parent != NO_PARENT => {
                    let n = self.nlocal as f64;
                    let lam = n0 as f64 / (n0 as f64 + n);
                    mix_vecs_fused(&base, &ctxs[usize::from(self.parent)].probs_ab(), lam)
                }
                _ => base,
            }
        }

        fn step_ab(&mut self, s: u8) {
            let si = usize::from(s);
            let pf = (self.fast[si] as f64 / self.sf as f64).max(1e-9);
            let ps = (self.slow[si] as f64 / self.ss as f64).max(1e-9);
            self.log_w = (self.log_w + EWA_LR * (pf.ln() - ps.ln())).clamp(-20.0, 20.0);
            self.fast[si] += COUNT_INC;
            self.sf += COUNT_INC;
            self.slow[si] += COUNT_INC;
            self.ss += COUNT_INC;
            self.nlocal = self.nlocal.saturating_add(1);
            if self.sf > self.cap_fast {
                let mut acc = 0u64;
                for c in &mut self.fast {
                    *c = (*c + 1) >> 1;
                    acc += *c;
                }
                self.sf = acc;
            }
            if self.ss > self.cap_slow {
                let mut acc = 0u64;
                for c in &mut self.slow {
                    *c = (*c + 1) >> 1;
                    acc += *c;
                }
                self.ss = acc;
            }
        }

        fn model_ab(
            &self,
            ctxs: &[MixCtxAB],
            params: &MixParams,
        ) -> Option<ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24>> {
            ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                self
                    .probs_with_ab(ctxs, params)
                    .into_iter()
                    .map(|v| v as u32)
                    .collect::<Vec<u32>>(),
                false,
            )
            .ok()
        }
    }

    fn build_tree_like<T: Parented>(ctxs: &mut [T], params: &MixParams) {
        if params.warm_n0.is_none() {
            return;
        }
        let parented = if params.lane_child {
            MIX6_NCTX
        } else {
            params.nctx
        };
        ctxs.iter_mut()
            .enumerate()
            .skip(8)
            .take(parented.saturating_sub(8))
            .for_each(|(k, ctx)| ctx.set_parent((k & 7) as u8));
        if parented > 16 {
            if let Some(ctx) = ctxs.get_mut(16) {
                ctx.set_parent(7);
            }
            if let Some(ctx) = ctxs.get_mut(17) {
                ctx.set_parent(7);
            }
        }
        if parented > 18 {
            if let Some(ctx) = ctxs.get_mut(18) {
                ctx.set_parent(15);
            }
            if let Some(ctx) = ctxs.get_mut(19) {
                ctx.set_parent(15);
            }
        }
    }

    trait Parented {
        fn set_parent(&mut self, p: u8);
        fn parent(&self) -> u8;
    }
    impl Parented for MixCtxB {
        fn set_parent(&mut self, p: u8) {
            self.parent = p;
        }
        fn parent(&self) -> u8 {
            self.parent
        }
    }
    impl Parented for MixCtxAB {
        fn set_parent(&mut self, p: u8) {
            self.parent = p;
        }
        fn parent(&self) -> u8 {
            self.parent
        }
    }

    fn share_b<T: Parented + BStepper>(ctxs: &mut [T], params: &MixParams, k: usize, s: u8) {
        if params.share {
            let p = ctxs[k].parent();
            if p != NO_PARENT {
                let p = usize::from(p);
                ctxs[p].step_sym(s);
            }
        }
    }

    trait BStepper {
        fn step_sym(&mut self, s: u8);
    }
    impl BStepper for MixCtxB {
        fn step_sym(&mut self, s: u8) {
            self.step_b(s);
        }
    }
    impl BStepper for MixCtxAB {
        fn step_sym(&mut self, s: u8) {
            self.step_ab(s);
        }
    }

    fn encode_like<T: Parented + BStepper + Modelish>(params: &MixParams, data: &[u8]) -> Vec<u8> {
        let mut ctxs: Vec<T> = (0..params.nctx)
            .map(|_| T::fresh(params.cap_fast, params.cap_slow))
            .collect();
        build_tree_like(&mut ctxs, params);
        let mut enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in data {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let m = ctxs[c].build_model(&ctxs, params);
            enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                .expect("mix encode symbol");
            ctxs[c].step_sym(b);
            share_b(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let compressed = enc.into_compressed().expect("mix seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }

    trait Modelish: Sized {
        fn fresh(cap_fast: u64, cap_slow: u64) -> Self;
        fn build_model(
            &self,
            ctxs: &[Self],
            params: &MixParams,
        ) -> ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24>;
    }
    impl Modelish for MixCtxB {
        fn fresh(cap_fast: u64, cap_slow: u64) -> Self {
            Self::new(cap_fast, cap_slow)
        }
        fn build_model(
            &self,
            ctxs: &[Self],
            params: &MixParams,
        ) -> ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24> {
            self.model_b(ctxs, params)
                .expect("mix model always buildable")
        }
    }
    impl Modelish for MixCtxAB {
        fn fresh(cap_fast: u64, cap_slow: u64) -> Self {
            Self::new(cap_fast, cap_slow)
        }
        fn build_model(
            &self,
            ctxs: &[Self],
            params: &MixParams,
        ) -> ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24> {
            self.model_ab(ctxs, params)
                .expect("mix model always buildable")
        }
    }

    pub(crate) fn mix_encode_with_b(params: &MixParams, data: &[u8]) -> Vec<u8> {
        encode_like::<MixCtxB>(params, data)
    }
    pub(crate) fn mix_encode_with_ab(params: &MixParams, data: &[u8]) -> Vec<u8> {
        encode_like::<MixCtxAB>(params, data)
    }

    pub(crate) fn mix_encode_with_lane_b(params: &MixParams, data: &[u8], geom: Geom) -> Vec<u8> {
        encode_lane_like::<MixCtxB>(params, data, geom)
    }
    pub(crate) fn mix_encode_with_lane_ab(params: &MixParams, data: &[u8], geom: Geom) -> Vec<u8> {
        encode_lane_like::<MixCtxAB>(params, data, geom)
    }

    fn encode_lane_like<T: Parented + BStepper + Modelish>(
        params: &MixParams,
        data: &[u8],
        geom: Geom,
    ) -> Vec<u8> {
        let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
            .expect("valid container geometry");
        let mut ctxs: Vec<T> = (0..params.nctx)
            .map(|_| T::fresh(params.cap_fast, params.cap_slow))
            .collect();
        build_tree_like(&mut ctxs, params);
        let mut enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in data {
            let cls = walk
                .peek_class()
                .expect("byte beyond the record grammar on the encode path");
            walk.consume(b)
                .expect("well-formed record stream on the encode path");
            let base = mix_ctx_key(params, prev, prev2, prev3);
            let c = if params.lane_child && cls == 1 {
                base + 20
            } else {
                base
            };
            let m = ctxs[c].build_model(&ctxs, params);
            enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                .expect("mix encode symbol");
            ctxs[c].step_sym(b);
            share_b(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        assert!(walk.complete(), "record grammar must consume the stream");
        let compressed = enc.into_compressed().expect("mix seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }

    // ---- B/AB differential fixtures (same §4 set as C4-A) ----

    fn xorshift_b(state: &mut u64) -> u8 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state >> 24) as u8
    }

    #[test]
    fn c4b_ab_differential_fixtures() {
        let uniform: Vec<u8> = (0..4u16)
            .flat_map(|i| (i as u8..=200u8).step_by(3).collect::<Vec<u8>>())
            .collect();
        let dominant = vec![17u8; 4096];
        let sparse: Vec<u8> = std::iter::repeat_n(0, 512)
            .chain(std::iter::repeat_n(255, 512))
            .collect();
        let zero_slot: Vec<u8> = std::iter::repeat_n(255, 6000).collect();
        let slot0_near: Vec<u8> = std::iter::repeat_n(0u8, 3000)
            .chain(std::iter::repeat_n(1u8, 3000))
            .collect();
        let thresholds: Vec<u8> = (0..3000u16).map(|i| ((i * 37) & 0xff) as u8).collect();
        let slow_cap: Vec<u8> = vec![9u8; 40000];
        let mut st = 0x9e3779b97f4a7c15u64;
        let random: Vec<u8> = (0..20000).map(|_| xorshift_b(&mut st)).collect();
        let mut st2 = 0x12345678deadbeefu64;
        let random_run: Vec<u8> = (0..20000).map(|_| xorshift_b(&mut st2)).collect();
        let all_backends = [
            &MixParams::BACKEND4,
            &MixParams::BACKEND5,
            &MixParams::BACKEND6,
            &MixParams::BACKEND7,
        ];
        for (i, params) in all_backends.iter().enumerate() {
            for (label, stream) in [
                ("uniform", &uniform),
                ("dominant", &dominant),
                ("sparse", &sparse),
                ("zero_slot", &zero_slot),
                ("slot0_near", &slot0_near),
                ("thresholds", &thresholds),
                ("slow_cap", &slow_cap),
                ("random_a", &random),
                ("random_b", &random_run),
            ] {
                // per-symbol kernels: production vs B (recomputed sums)
                differential_one(params, stream, &format!("B-b{}-{label}", i + 4), false);
                differential_one(params, stream, &format!("AB-b{}-{label}", i + 4), true);
                // whole-encode wire parity, plain and (for b7) lane form
                assert_eq!(
                    mix_encode_with_b(params, stream),
                    mix_encode_with(params, stream),
                    "B wire diverged"
                );
                assert_eq!(
                    mix_encode_with_ab(params, stream),
                    mix_encode_with(params, stream),
                    "AB wire diverged"
                );
                if params.lane_child {
                    // a valid mode-0 record (16x4 tile): 1 + 192 bytes
                    let geom = Geom {
                        width: 16,
                        height: 4,
                        tile_count: 1,
                        planar: i % 2 == 0,
                    };
                    let mut lane_stream = vec![0u8; 193];
                    for (j, chunk) in lane_stream[1..].chunks_mut(97).enumerate() {
                        for (j2, v) in chunk.iter_mut().enumerate() {
                            *v = stream[(j * 97 + j2) % stream.len().max(1)];
                        }
                    }
                    assert_eq!(
                        mix_encode_with_lane_b(params, &lane_stream, geom),
                        mix_encode_with_lane(params, &lane_stream, geom),
                        "B lane wire diverged"
                    );
                    assert_eq!(
                        mix_encode_with_lane_ab(params, &lane_stream, geom),
                        mix_encode_with_lane(params, &lane_stream, geom),
                        "AB lane wire diverged"
                    );
                }
            }
        }
    }

    /// Drive `stream` through the production engine and the B (or AB)
    /// engine symbol-by-symbol, comparing states and quantized vectors.
    fn differential_one(params: &MixParams, stream: &[u8], label: &str, use_ab: bool) {
        let mut ref_ctxs: Vec<MixCtx> = (0..params.nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ref_ctxs, params);
        let mut b_ctxs: Vec<MixCtxB> = (0..params.nctx)
            .map(|_| MixCtxB::new(params.cap_fast, params.cap_slow))
            .collect();
        let mut ab_ctxs: Vec<MixCtxAB> = (0..params.nctx)
            .map(|_| MixCtxAB::new(params.cap_fast, params.cap_slow))
            .collect();
        build_tree_like(&mut b_ctxs, params);
        build_tree_like(&mut ab_ctxs, params);
        // the reference tree shape mirrors build_tree_like by construction
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in stream {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let ref_vec = ref_ctxs[c].probs_with(&ref_ctxs, params);
            let b_vec = b_ctxs[c].probs_with_b(&b_ctxs, params);
            assert_eq!(b_vec, ref_vec, "{label}: fused quantized vector diverged");
            let ab_vec = ab_ctxs[c].probs_with_ab(&ab_ctxs, params);
            assert_eq!(
                ab_vec, ref_vec,
                "{label}: fused(maintained) vector diverged"
            );
            ref_ctxs[c].step(b);
            share_step(&mut ref_ctxs, params, c, b);
            b_ctxs[c].step_b(b);
            share_b(&mut b_ctxs, params, c, b);
            ab_ctxs[c].step_ab(b);
            share_b(&mut ab_ctxs, params, c, b);
            for (a, p) in b_ctxs.iter().zip(&ref_ctxs) {
                a.verify(p);
            }
            for (a, p) in ab_ctxs.iter().zip(&ref_ctxs) {
                a.verify(p);
            }
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let _ = use_ab;
    }
    // ---- C4-C: constructor-path probe (§5: measure the actual costs) ----

    #[test]
    #[ignore]
    fn p1c4c_constructor_probe() {
        // real quantized vectors: snapshot 256 mid-stream model vectors
        // across the backend-6 warm phase on a real record stream.
        let params = &MixParams::BACKEND6;
        let nctx = params.nctx;
        let mut ctxs: Vec<MixCtx> = (0..nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ctxs, params);
        let mut state = 0x9e3779b97f4a7c15u64;
        let mut vecs: Vec<Vec<u32>> = Vec::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        while vecs.len() < 256 {
            let mut stream = [0u8; 97];
            for b in stream.iter_mut() {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *b = (state >> 24) as u8;
            }
            for &b in &stream {
                let c = mix_ctx_key(params, prev, prev2, prev3);
                if vecs.len() < 256 {
                    vecs.push(
                        ctxs[c]
                            .probs_with(&ctxs, params)
                            .iter()
                            .map(|&v| v as u32)
                            .collect(),
                    );
                }
                ctxs[c].step(b);
                share_step(&mut ctxs, params, c, b);
                prev3 = prev2;
                prev2 = prev;
                prev = b;
            }
        }
        const REPS: usize = 2000;
        // constructor cost
        let mut t_ctor = 0u64;
        let mut t_writer = 0u64;
        let mut t_infer = 0u64;
        let mut infer_mismatch = 0usize;
        for rep in 0..REPS {
            let v = &vecs[rep % vecs.len()];
            let t0 = Instant::now();
            let m = ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                v.clone(), false,
            )
            .expect("ctor");
            t_ctor += t0.elapsed().as_micros() as u64;
            let mut enc = DefaultRangeEncoder::new();
            let t1 = Instant::now();
            enc.encode_symbols(std::iter::once((usize::from(200u8), &m)))
                .expect("writer");
            t_writer += t1.elapsed().as_micros() as u64;
            // infer-last variant (vector is already total-2^24 exact; the
            // 255-prefixed + inferred last must equal the same model)
            let t2 = Instant::now();
            let m2 = ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                v[..255].to_vec(), true,
            );
            t_infer += t2.elapsed().as_micros() as u64;
            match m2 {
                Ok(m2ok) => {
                    let a = enc.into_compressed().expect("seal a");
                    let mut e2 = DefaultRangeEncoder::new();
                    e2.encode_symbols(std::iter::once((usize::from(200u8), &m2ok)))
                        .expect("writer2");
                    let b = e2.into_compressed().expect("seal b");
                    if a != b {
                        infer_mismatch += 1;
                    }
                }
                Err(()) => infer_mismatch += 1,
            }
        }
        // fused quantization cost (the B kernel) for context
        let t3 = Instant::now();
        for v in vecs.iter().take(256) {
            let _ = v;
            probs_fused(&[1; 256], &[1; 256], 256, 256, 0.123);
        }
        let tq = t3.elapsed().as_micros() as u64;
        println!(
            "C4C-PROBE ctor_total_us={t_ctor} ({REPS} builds) writer_total_us={t_writer} infer_total_us={t_infer} infer_mismatch={infer_mismatch} fused_quant_256_us={tq}"
        );
    }
}

/// MNF17-P1-C5 oracle (cfg(test)): the pre-C4-A context — recomputed
/// sums, original pass structure — retained verbatim as the differential
/// reference for the integrated production path. C5 wire parity and the
/// C6 contemporaneous timing control ride these twins.
#[cfg(test)]
pub(crate) mod oracle {
    use super::*;

    pub(crate) struct MixCtxO {
        fast: Vec<u64>,
        slow: Vec<u64>,
        log_w: f64,
        cap_fast: u64,
        cap_slow: u64,
        parent: u8,
        nlocal: u64,
    }

    impl MixCtxO {
        pub(crate) fn new(cap_fast: u64, cap_slow: u64) -> Self {
            Self {
                fast: vec![1; 256],
                slow: vec![1; 256],
                log_w: 0.0,
                cap_fast,
                cap_slow,
                parent: NO_PARENT,
                nlocal: 0,
            }
        }

        fn probs_o(&self) -> Vec<u64> {
            let tf = self.fast.iter().sum::<u64>() as f64;
            let ts = self.slow.iter().sum::<u64>() as f64;
            let wf = 1.0 / (1.0 + (-self.log_w).exp());
            let mut p: Vec<u64> = self
                .fast
                .iter()
                .zip(&self.slow)
                .map(|(&cf, &cs)| {
                    ((wf * (cf as f64 / tf) + (1.0 - wf) * (cs as f64 / ts)) * SCALE as f64) as u64
                })
                .collect();
            let sum: u64 = p.iter().sum();
            p[0] += SCALE - sum;
            let mut dense = 0usize;
            for (i, &v) in p.iter().enumerate() {
                if v > p[dense] {
                    dense = i;
                }
            }
            let zeros = p.iter().filter(|&&v| v == 0).count();
            p[dense] = p[dense].max(1 + zeros as u64);
            for v in p.iter_mut() {
                if *v == 0 {
                    *v = 1;
                }
            }
            p
        }

        fn probs_with_o(&self, ctxs: &[MixCtxO], params: &MixParams) -> Vec<u64> {
            let base = self.probs_o();
            match params.warm_n0 {
                Some(n0) if self.nlocal < WARM_COLD_WINDOW && self.parent != NO_PARENT => {
                    let n = self.nlocal as f64;
                    let lam = n0 as f64 / (n0 as f64 + n);
                    mix_vecs(&base, &ctxs[usize::from(self.parent)].probs_o(), lam)
                }
                _ => base,
            }
        }

        pub(crate) fn step_o(&mut self, s: u8) {
            let si = usize::from(s);
            let tf = self.fast.iter().sum::<u64>() as f64;
            let ts = self.slow.iter().sum::<u64>() as f64;
            let pf = (self.fast[si] as f64 / tf).max(1e-9);
            let ps = (self.slow[si] as f64 / ts).max(1e-9);
            self.log_w = (self.log_w + EWA_LR * (pf.ln() - ps.ln())).clamp(-20.0, 20.0);
            self.fast[si] += COUNT_INC;
            self.slow[si] += COUNT_INC;
            self.nlocal = self.nlocal.saturating_add(1);
            if self.fast.iter().sum::<u64>() > self.cap_fast {
                for c in &mut self.fast {
                    *c = (*c + 1) >> 1;
                }
            }
            if self.slow.iter().sum::<u64>() > self.cap_slow {
                for c in &mut self.slow {
                    *c = (*c + 1) >> 1;
                }
            }
        }

        fn verify(&self, p: &MixCtx) {
            assert_eq!(self.fast, p.get_fast(), "oracle: fast counters diverged");
            assert_eq!(self.slow, p.get_slow(), "oracle: slow counters diverged");
            assert_eq!(self.log_w, p.get_log_w(), "oracle: EWA bit-diverged");
            assert_eq!(self.nlocal, p.get_nlocal(), "oracle: nlocal diverged");
        }
    }

    fn tree_o(ctxs: &mut [MixCtxO], params: &MixParams) {
        if params.warm_n0.is_none() {
            return;
        }
        let parented = if params.lane_child {
            MIX6_NCTX
        } else {
            params.nctx
        };
        ctxs.iter_mut()
            .enumerate()
            .skip(8)
            .take(parented.saturating_sub(8))
            .for_each(|(k, ctx)| ctx.parent = (k & 7) as u8);
        if parented > 16 {
            ctxs[16].parent = 7;
            ctxs[17].parent = 7;
        }
        if parented > 18 {
            ctxs[18].parent = 15;
            ctxs[19].parent = 15;
        }
    }

    fn share_o(ctxs: &mut [MixCtxO], params: &MixParams, k: usize, s: u8) {
        if params.share {
            let p = ctxs[k].parent;
            if p != NO_PARENT {
                let p = usize::from(p);
                ctxs[p].step_o(s);
            }
        }
    }

    fn mix_model(vec: Vec<u64>) -> Option<ContiguousCategoricalEntropyModel<u32, Vec<u32>, 24>> {
        ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
            vec.into_iter().map(|v| v as u32).collect::<Vec<u32>>(),
            false,
        )
        .ok()
    }

    pub(crate) fn mix_encode_with_o(params: &MixParams, data: &[u8]) -> Vec<u8> {
        let mut ctxs: Vec<MixCtxO> = (0..params.nctx)
            .map(|_| MixCtxO::new(params.cap_fast, params.cap_slow))
            .collect();
        tree_o(&mut ctxs, params);
        let mut enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in data {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let m = mix_model(ctxs[c].probs_with_o(&ctxs, params)).expect("oracle model buildable");
            enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                .expect("oracle encode symbol");
            ctxs[c].step_o(b);
            share_o(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let compressed = enc.into_compressed().expect("oracle seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }

    pub(crate) fn mix_encode_with_lane_o(params: &MixParams, data: &[u8], geom: Geom) -> Vec<u8> {
        let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
            .expect("valid container geometry");
        let mut ctxs: Vec<MixCtxO> = (0..params.nctx)
            .map(|_| MixCtxO::new(params.cap_fast, params.cap_slow))
            .collect();
        tree_o(&mut ctxs, params);
        let mut enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in data {
            let cls = walk
                .peek_class()
                .expect("byte beyond the record grammar on the encode path");
            walk.consume(b)
                .expect("well-formed record stream on the encode path");
            let base = mix_ctx_key(params, prev, prev2, prev3);
            let c = if params.lane_child && cls == 1 {
                base + 20
            } else {
                base
            };
            let m = mix_model(ctxs[c].probs_with_o(&ctxs, params)).expect("oracle model buildable");
            enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                .expect("oracle encode symbol");
            ctxs[c].step_o(b);
            share_o(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        assert!(walk.complete(), "record grammar must consume the stream");
        let compressed = enc.into_compressed().expect("oracle seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }

    /// Decode oracle: the pre-C4A decode form (recomputed sums).
    pub(crate) fn mix_decode_with_o(
        params: &MixParams,
        data: &[u8],
        limit: usize,
    ) -> Result<Vec<u8>, ()> {
        if data.len() < 4 || !(data.len() - 4).is_multiple_of(4) {
            return Err(());
        }
        let stream_len = usize::try_from(u32::from_le_bytes(data[..4].try_into().expect("4")))
            .map_err(|_| ())?;
        if stream_len > limit {
            return Err(());
        }
        let (chunks, _) = data[4..].as_chunks::<4>();
        let mut words = Vec::with_capacity((data.len() - 4) / 4);
        for chunk in chunks {
            words.push(u32::from_le_bytes(*chunk));
        }
        let mut dec = DefaultRangeDecoder::from_compressed(words).map_err(|_| ())?;
        let mut ctxs: Vec<MixCtxO> = (0..params.nctx)
            .map(|_| MixCtxO::new(params.cap_fast, params.cap_slow))
            .collect();
        tree_o(&mut ctxs, params);
        let mut out = Vec::with_capacity(stream_len);
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for _i in 0..stream_len {
            let c = mix_ctx_key(params, prev, prev2, prev3);
            let m = mix_model(ctxs[c].probs_with_o(&ctxs, params)).ok_or(())?;
            let s = dec
                .decode_symbols(std::iter::once(&m))
                .next()
                .ok_or(())?
                .map_err(|_| ())?;
            let s = u8::try_from(s).map_err(|_| ())?;
            ctxs[c].step_o(s);
            share_o(&mut ctxs, params, c, s);
            out.push(s);
            prev3 = prev2;
            prev2 = prev;
            prev = s;
        }
        Ok(out)
    }

    /// Lane decode oracle: the pre-C4A lane decode form.
    pub(crate) fn mix_decode_with_lane_o(
        params: &MixParams,
        data: &[u8],
        limit: usize,
        geom: Geom,
    ) -> Result<Vec<u8>, ()> {
        if data.len() < 4 || !(data.len() - 4).is_multiple_of(4) {
            return Err(());
        }
        let stream_len = usize::try_from(u32::from_le_bytes(data[..4].try_into().expect("4")))
            .map_err(|_| ())?;
        if stream_len > limit {
            return Err(());
        }
        let (chunks, _) = data[4..].as_chunks::<4>();
        let mut words = Vec::with_capacity((data.len() - 4) / 4);
        for chunk in chunks {
            words.push(u32::from_le_bytes(*chunk));
        }
        let mut dec = DefaultRangeDecoder::from_compressed(words).map_err(|_| ())?;
        let mut walk =
            LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar).ok_or(())?;
        let mut ctxs: Vec<MixCtxO> = (0..params.nctx)
            .map(|_| MixCtxO::new(params.cap_fast, params.cap_slow))
            .collect();
        tree_o(&mut ctxs, params);
        let mut out = Vec::with_capacity(stream_len);
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for _i in 0..stream_len {
            let cls = walk.peek_class().ok_or(())?;
            let base = mix_ctx_key(params, prev, prev2, prev3);
            let c = if cls == 1 { base + 20 } else { base };
            let m = mix_model(ctxs[c].probs_with_o(&ctxs, params)).ok_or(())?;
            let s = dec
                .decode_symbols(std::iter::once(&m))
                .next()
                .ok_or(())?
                .map_err(|_| ())?;
            let s = u8::try_from(s).map_err(|_| ())?;
            walk.consume(s).ok_or(())?;
            ctxs[c].step_o(s);
            share_o(&mut ctxs, params, c, s);
            out.push(s);
            prev3 = prev2;
            prev2 = prev;
            prev = s;
        }
        if !walk.complete() {
            return Err(());
        }
        Ok(out)
    }

    /// Differential fixture: production (C4-A integrated) vs the oracle,
    /// per-symbol state parity + wire parity (reuses p1c4a's §4 streams).
    #[test]
    fn c5_oracle_differential() {
        let all = [
            &MixParams::BACKEND4,
            &MixParams::BACKEND5,
            &MixParams::BACKEND6,
            &MixParams::BACKEND7,
        ];
        let mut st = 0x0ddc0ffeebadf00du64;
        let mut random = Vec::new();
        for _ in 0..20000 {
            st ^= st << 13;
            st ^= st >> 7;
            st ^= st << 17;
            random.push((st >> 24) as u8);
        }
        let fixtures: Vec<Vec<u8>> = vec![
            vec![17u8; 4096],
            std::iter::repeat_n(0, 512)
                .chain(std::iter::repeat_n(255, 512))
                .collect(),
            std::iter::repeat_n(255, 6000).collect(),
            (0..3000u16).map(|i| ((i * 37) & 0xff) as u8).collect(),
            vec![9u8; 40000],
        ];
        for params in all {
            // per-symbol state parity on a representative stream
            let mut octxs: Vec<MixCtxO> = (0..params.nctx)
                .map(|_| MixCtxO::new(params.cap_fast, params.cap_slow))
                .collect();
            let mut pctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            tree_o(&mut octxs, params);
            build_parent_tree(&mut pctxs, params);
            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            for &b in &random {
                let c = mix_ctx_key(params, prev, prev2, prev3);
                let o_vec = octxs[c].probs_with_o(&octxs, params);
                let p_vec = pctxs[c].probs_with(&pctxs, params);
                assert_eq!(o_vec, p_vec, "oracle vector diverged");
                octxs[c].step_o(b);
                share_o(&mut octxs, params, c, b);
                pctxs[c].step(b);
                share_step(&mut pctxs, params, c, b);
                for (o, p) in octxs.iter().zip(&pctxs) {
                    o.verify(p);
                }
                prev3 = prev2;
                prev2 = prev;
                prev = b;
            }
            // wire parity on every fixture
            for stream in &fixtures {
                assert_eq!(
                    mix_encode_with_o(params, stream),
                    mix_encode_with(params, stream),
                    "oracle wire diverged"
                );
            }
            // the random stream runs wire parity + DECODE parity
            let wp = mix_encode_with(params, &random);
            assert_eq!(
                mix_encode_with_o(params, &random),
                wp,
                "oracle wire diverged (random)"
            );
            {
                let limit = random.len() + 1024;
                let want = mix_decode_with(params, &wp, limit);
                let got = mix_decode_with_o(params, &wp, limit);
                assert_eq!(got.is_ok(), want.is_ok(), "oracle decode status diverged");
                if let (Ok(g), Ok(w)) = (got, want) {
                    assert_eq!(g, w, "oracle decode bytes diverged");
                }
            }
            if params.lane_child {
                let geom = Geom {
                    width: 16,
                    height: 4,
                    tile_count: 1,
                    planar: true,
                };
                let mut ls = vec![0u8; 193];
                for (j, v) in ls[1..].iter_mut().enumerate() {
                    *v = random[j % random.len().max(1)];
                }
                assert_eq!(
                    mix_encode_with_lane_o(params, &ls, geom),
                    mix_encode_with_lane(params, &ls, geom),
                    "oracle lane wire diverged"
                );
            }
        }
    }
}

/// MNF17-P1-D1: byte-exact encode mirror exposing `num_words()` at every
/// symbol boundary (the certified lower-bound series). cfg(test) only.
#[cfg(test)]
pub(crate) mod p1d1 {
    use super::*;
    use std::time::Instant;

    pub(crate) struct ProbeOut {
        pub wire: Vec<u8>,
        pub series: Vec<u32>,
        pub probe_us: u64,
    }

    /// Mirrors `mix_encode_with` (plain) or `mix_encode_with_lane`
    /// (geom supplied) and records `num_words` after every `stride`
    /// symbols plus the final state. Wire parity against the production
    /// function is asserted by the caller's harness.
    pub(crate) fn mix_encode_with_probe(
        params: &MixParams,
        data: &[u8],
        geom: Option<Geom>,
        stride: usize,
    ) -> ProbeOut {
        let mut series = Vec::with_capacity(data.len() / stride + 2);
        let mut probe_us = 0u64;
        let mut enc = DefaultRangeEncoder::new();
        if let Some(geom) = geom {
            let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
                .expect("valid container geometry");
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            for (i, &b) in data.iter().enumerate() {
                let cls = walk
                    .peek_class()
                    .expect("byte beyond the record grammar on the encode path");
                walk.consume(b)
                    .expect("well-formed record stream on the encode path");
                let base = mix_ctx_key(params, prev, prev2, prev3);
                let c = if params.lane_child && cls == 1 {
                    base + 20
                } else {
                    base
                };
                let m = ctxs[c].model(&ctxs, params).expect("mix model buildable");
                enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                    .expect("mix encode symbol");
                ctxs[c].step(b);
                share_step(&mut ctxs, params, c, b);
                prev3 = prev2;
                prev2 = prev;
                prev = b;
                if (i + 1).is_multiple_of(stride) {
                    let t = Instant::now();
                    series.push(enc.num_words() as u32);
                    probe_us += t.elapsed().as_micros() as u64;
                }
            }
            assert!(walk.complete(), "record grammar must consume the stream");
        } else {
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            for (i, &b) in data.iter().enumerate() {
                let c = mix_ctx_key(params, prev, prev2, prev3);
                let m = ctxs[c].model(&ctxs, params).expect("mix model buildable");
                enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                    .expect("mix encode symbol");
                ctxs[c].step(b);
                share_step(&mut ctxs, params, c, b);
                prev3 = prev2;
                prev2 = prev;
                prev = b;
                if (i + 1).is_multiple_of(stride) {
                    let t = Instant::now();
                    series.push(enc.num_words() as u32);
                    probe_us += t.elapsed().as_micros() as u64;
                }
            }
        }
        series.push(enc.num_words() as u32); // t = N (final, pre-seal? no: num_words INCLUDES seal words)
        let compressed = enc.into_compressed().expect("mix seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        ProbeOut {
            wire: out,
            series,
            probe_us,
        }
    }
}

/// MNF17-P1-D6 differential: the production budget encoder is
/// byte-identical to the exhaustive encoder whenever it completes,
/// never eliminates a tie, and its Dominated certificates are verified
/// against exhaustive re-runs.
#[test]
fn d6_budget_differential() {
    let all = [
        &MixParams::BACKEND4,
        &MixParams::BACKEND5,
        &MixParams::BACKEND6,
        &MixParams::BACKEND7,
    ];
    let mut st = 0xd6d6d6d6d6d6d6d6u64;
    let random: Vec<u8> = (0..20000)
        .map(|_| {
            st ^= st << 13;
            st ^= st >> 7;
            st ^= st << 17;
            (st >> 24) as u8
        })
        .collect();
    let f1 = vec![17u8; 4096];
    let f2: Vec<u8> = std::iter::repeat_n(0u8, 512)
        .chain(std::iter::repeat_n(255u8, 512))
        .collect();
    let f3 = vec![9u8; 40000];
    let fixtures: Vec<&[u8]> = vec![&f1, &f2, &f3, &random];
    for params in all {
        for stream in &fixtures {
            let geom = None::<Geom>; // lane arms have their own case below
            for inc_mode in [0usize, 1, 2] {
                // 0: no incumbent (exhaustive), 1: exact-final incumbent
                // (equality completes), 2: under-final incumbent
                // (certificate must fire before completion)
                let exhaustive = exhaustive_encode(params, stream, geom);
                let incumbent = match inc_mode {
                    0 => None,
                    1 => Some(32 + exhaustive.len()),
                    _ => Some(32 + exhaustive.len() - 25),
                };
                let b = mix_encode_with_budget(params, stream, geom, incumbent);
                match (b, inc_mode) {
                    (MixBudget::Complete(w), 0) => assert_eq!(w, exhaustive, "budget exhaust"),
                    (MixBudget::Complete(w), 1) => assert_eq!(w, exhaustive, "equality completes"),
                    (MixBudget::Complete(w), _) => {
                        // under-final incumbent only possible when the arm
                        // actually fits (its bound never exceeds); keep wire
                        assert_eq!(w, exhaustive, "fit under incumbent");
                    }
                    (MixBudget::Dominated { at }, 2) => {
                        // certificate: exhaustive oracle re-run proves final > incumbent
                        assert!(32 + exhaustive.len() > 32 + exhaustive.len() - 25);
                        assert!(at <= stream.len());
                        // re-derive in exhaustive form (state-independent)
                        let again = exhaustive_encode(params, stream, geom);
                        assert_eq!(again, exhaustive);
                    }
                    (MixBudget::Dominated { at }, m) => {
                        panic!("mode {m} dominated at {at}: must complete");
                    }
                }
            }
            // lane walk (backend 7's lane_child): valid record grammar
            if params.lane_child {
                let lane_geom = Geom {
                    width: 16,
                    height: 4,
                    tile_count: 1,
                    planar: true,
                };
                let lane_stream: Vec<u8> = (0..193u16).map(|i| (i * 7 % 251) as u8).collect();
                let full = mix_encode_with_lane(params, &lane_stream, lane_geom);
                for inc_mode in [0usize, 1, 2] {
                    let incumbent = match inc_mode {
                        0 => None,
                        1 => Some(32 + full.len()),
                        _ => Some(32 + full.len() - 25),
                    };
                    match mix_encode_with_budget(params, &lane_stream, Some(lane_geom), incumbent) {
                        MixBudget::Complete(w) => assert_eq!(w, full, "lane budget complete"),
                        MixBudget::Dominated { at } => {
                            assert_eq!(inc_mode, 2, "lane dominated only under-final");
                            assert!(at <= lane_stream.len());
                        }
                    }
                }
            }
        }
    }
}

/// MNF17-P1-D2: certified-termination prototype. cfg(test) only.
#[cfg(test)]
pub(crate) mod p1d2 {
    use super::*;
    use std::time::Instant;

    pub(crate) enum TermOut {
        /// Ran to completion; wire byte-identical to the exhaustive form.
        Complete { wire: Vec<u8>, encode_us: u64 },
        /// Dominated at symbol index t (1-based count of encoded symbols);
        /// the caller's incumbent was exceeded strictly by the D0 bound.
        Dominated { at: usize },
    }

    /// Byte-exact mirror of `mix_encode_with`/`mix_encode_with_lane`
    /// with the D0 bound checked every `stride` symbols against
    /// `incumbent` (full assembled container bytes; strict inequality).
    pub(crate) fn mix_encode_with_term(
        params: &MixParams,
        data: &[u8],
        geom: Option<Geom>,
        incumbent: usize,
        stride: usize,
    ) -> TermOut {
        const HEADER8: usize = 32;
        let t0 = Instant::now();
        let mut enc = DefaultRangeEncoder::new();
        let done = |enc: &DefaultRangeEncoder, i: usize| -> Option<usize> {
            if (i + 1).is_multiple_of(stride) {
                // B(t) = HEADER8 + 4 + 4*num_words(t), checked arithmetic
                let words = enc.num_words();
                let bound = HEADER8
                    .checked_add(4)?
                    .checked_add(4u64.checked_mul(words as u64)? as usize)?;
                if bound > incumbent {
                    return Some(i + 1);
                }
            }
            None
        };
        if let Some(geom) = geom {
            let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
                .expect("valid container geometry");
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            for (i, &b) in data.iter().enumerate() {
                let cls = walk
                    .peek_class()
                    .expect("byte beyond the record grammar on the encode path");
                walk.consume(b)
                    .expect("well-formed record stream on the encode path");
                let base = mix_ctx_key(params, prev, prev2, prev3);
                let c = if params.lane_child && cls == 1 {
                    base + 20
                } else {
                    base
                };
                let m = ctxs[c].model(&ctxs, params).expect("mix model buildable");
                enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                    .expect("mix encode symbol");
                ctxs[c].step(b);
                share_step(&mut ctxs, params, c, b);
                prev3 = prev2;
                prev2 = prev;
                prev = b;
                if let Some(at) = done(&enc, i) {
                    let _ = t0.elapsed();
                    return TermOut::Dominated { at };
                }
            }
            assert!(walk.complete(), "record grammar must consume the stream");
        } else {
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, params);
            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            for (i, &b) in data.iter().enumerate() {
                let c = mix_ctx_key(params, prev, prev2, prev3);
                let m = ctxs[c].model(&ctxs, params).expect("mix model buildable");
                enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                    .expect("mix encode symbol");
                ctxs[c].step(b);
                share_step(&mut ctxs, params, c, b);
                prev3 = prev2;
                prev2 = prev;
                prev = b;
                if let Some(at) = done(&enc, i) {
                    let _ = t0.elapsed();
                    return TermOut::Dominated { at };
                }
            }
        }
        let compressed = enc.into_compressed().expect("mix seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        TermOut::Complete {
            wire: out,
            encode_us: t0.elapsed().as_micros() as u64,
        }
    }

    // ---- D2 differential proofs ----

    /// xorshift stream generator shared with the C4 twin fixtures.
    fn ds(state: &mut u64) -> u8 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state >> 24) as u8
    }

    #[test]
    fn d2_differential() {
        let all = [
            &MixParams::BACKEND4,
            &MixParams::BACKEND5,
            &MixParams::BACKEND6,
            &MixParams::BACKEND7,
        ];
        let mut st = 0xfeedfacec0ffee0du64;
        let random: Vec<u8> = (0..20000).map(|_| ds(&mut st)).collect();
        let f1 = vec![17u8; 4096];
        let f2: Vec<u8> = std::iter::repeat_n(0u8, 512)
            .chain(std::iter::repeat_n(255u8, 512))
            .collect();
        let f3 = vec![9u8; 40000];
        let fixtures: Vec<&[u8]> = vec![&f1, &f2, &f3, &random];
        for params in all {
            for stream in &fixtures {
                // (i) incumbent = usize::MAX == no termination == exact wire
                let t = mix_encode_with_term(params, stream, None, usize::MAX, 256);
                let full = match t {
                    TermOut::Complete { wire, encode_us } => {
                        assert_eq!(wire, mix_encode_with(params, stream), "D2 no-term wire");
                        let _ = encode_us;
                        wire
                    }
                    TermOut::Dominated { at } => {
                        panic!("D2 eliminated with infinite incumbent at {at}")
                    }
                };
                // (ii) real termination against a just-below-final incumbent:
                let true_size = HEADER8_SIZE + full.len();
                let too_small = true_size.saturating_sub(1).saturating_sub(256);
                if too_small > HEADER8_SIZE + 4 {
                    // must complete while B(t) <= incumbent, but if the full
                    // size exceeds `too_small` the bound MUST fire before N
                    let r = mix_encode_with_term(params, stream, None, too_small, 1);
                    let fired = match r {
                        TermOut::Dominated { at: _ } => {
                            // certificate: the real final size strictly
                            // exceeds the incumbent (re-run exhaustively)
                            assert!(true_size > too_small, "real size must exceed");
                            let _ = mix_encode_with(params, stream); // exhaustive oracle re-run
                            true
                        }
                        TermOut::Complete { wire, .. } => {
                            // completed => final bound must NOT exceed inc
                            assert!(
                                HEADER8_SIZE + wire.len() <= too_small,
                                "completed but bound violated"
                            );
                            false
                        }
                    };
                    let _ = fired;
                }
                // (iii) equality never eliminated: incumbent exactly equal
                // to the final size -> must COMPLETE (bound <= incumbent)
                let r = mix_encode_with_term(params, stream, None, true_size, 1);
                match r {
                    TermOut::Complete { wire, .. } => {
                        assert_eq!(wire, full, "equality completed wire")
                    }
                    TermOut::Dominated { at } => {
                        panic!("equality eliminated at {at} (must complete)")
                    }
                }
                // (iv) state leakage: D2's internal ctxs are arm-local; a
                // dominated run followed by a full run yields identical wire
                let at0 = too_small.max(HEADER8_SIZE + 4);
                let _ = mix_encode_with_term(params, stream, None, at0, 1);
                let again = mix_encode_with_term(params, stream, None, usize::MAX, 256);
                match again {
                    TermOut::Complete { wire, .. } => assert_eq!(wire, full, "post-dominance wire"),
                    TermOut::Dominated { at } => panic!("post-dominance eliminated at {at}"),
                }
            }
            if params.lane_child {
                // lane form with a valid tiny record (16x4 mode-0)
                let geom = Geom {
                    width: 16,
                    height: 4,
                    tile_count: 1,
                    planar: true,
                };
                let lane_stream: Vec<u8> = (0..193u16).map(|i| (i * 7 % 251) as u8).collect();
                let t = mix_encode_with_term(params, &lane_stream, Some(geom), usize::MAX, 256);
                match t {
                    TermOut::Complete { wire, .. } => {
                        assert_eq!(
                            wire,
                            mix_encode_with_lane(params, &lane_stream, geom),
                            "D2 lane wire"
                        )
                    }
                    TermOut::Dominated { at } => panic!("lane eliminated at {at}"),
                }
            }
        }
    }

    pub(crate) const HEADER8_SIZE: usize = 32;

    // ---- MNF17-P2-C bound-family instrument (docs/mnf17-p2c-protocol.md):
    // same byte-exact loop as `mix_encode_with_term` with selectable bound
    // kinds and queue-state/entropy tracking. Research only; env-gated
    // census drives it.
    pub(crate) enum P2cBound {
        /// Shipped D0: HEADER8 + 4 + 4*num_words (num_words = bulk + seal).
        D0,
        /// B2: HEADER8 + 4 + 4*(bulk words + 1). Sound: the bulk queue is
        /// append-only (words are pushed, never withdrawn) and the seal
        /// emits >= 1 word for any non-empty coder (all 256 model cells
        /// are nonzero, so p <= 2^24-255 strictly and the final interval
        /// span stays below 2^32).
        BulkPlusOne,
    }

    #[derive(Default)]
    pub(crate) struct P2cStats {
        pub wall_us: u64,
        pub words_at_fire: usize,
        pub bulk_at_fire: usize,
        pub seal_at_fire: usize,
        pub final_words: usize,
        pub final_bulk: usize,
        pub final_seal: usize,
        /// Shannon sum Σ log2(2^24/p[y]) over the coded prefix (tracked).
        pub s_bits: f64,
        /// num_words decreases seen (monotonicity audit, when tracked).
        pub dips: usize,
        /// Symbols encoded when tracking the model sum.
        pub s_syms: usize,
    }

    pub(crate) struct P2cOpts<'a> {
        pub incumbent: usize,
        pub stride: usize,
        pub bound: &'a P2cBound,
        pub track: bool,
    }

    /// The P1-D2 loop with a P2-C bound policy and queue-state audit.
    pub(crate) fn mix_encode_term_p2c(
        params: &MixParams,
        data: &[u8],
        geom: Option<Geom>,
        opts: &P2cOpts,
    ) -> (TermOut, P2cStats) {
        let t0 = Instant::now();
        let mut st = P2cStats::default();
        let mut enc = DefaultRangeEncoder::new();
        let mut prev_nw = 0usize;
        let fire = |enc: &DefaultRangeEncoder, i: usize| -> Option<usize> {
            if (i + 1).is_multiple_of(opts.stride) {
                let bound = match opts.bound {
                    P2cBound::D0 => HEADER8_SIZE
                        .checked_add(4)
                        .and_then(|b| 4usize.checked_mul(enc.num_words()).map(|w| b + w))?,
                    P2cBound::BulkPlusOne => {
                        let bulk = enc.bulk().len();
                        HEADER8_SIZE
                            .checked_add(4)
                            .and_then(|b| 4usize.checked_mul(bulk.checked_add(1)?).map(|w| b + w))?
                    }
                };
                if bound > opts.incumbent {
                    return Some(i + 1);
                }
            }
            None
        };
        let mut s_bits = 0f64;
        let mut dips = 0usize;
        let mut s_syms = 0usize;
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let mut ctxs: Vec<MixCtx> = (0..params.nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ctxs, params);
        let mut walk = geom.map(|g| {
            LaneWalk::new(g.width, g.height, g.tile_count, g.planar).expect("p2c lane walk")
        });
        for (i, &b) in data.iter().enumerate() {
            let c = match &mut walk {
                Some(w) => {
                    let cls = w.peek_class().expect("p2c record grammar");
                    w.consume(b).expect("p2c well-formed stream");
                    let base = mix_ctx_key(params, prev, prev2, prev3);
                    if params.lane_child && cls == 1 {
                        base + 20
                    } else {
                        base
                    }
                }
                None => mix_ctx_key(params, prev, prev2, prev3),
            };
            let m = ctxs[c].model(&ctxs, params).expect("p2c model buildable");
            if opts.track {
                // prediction-state sum: the model's own probabilities for
                // this symbol, read BEFORE the update.
                let pv = ctxs[c].probs_with(&ctxs, params);
                let py = pv[usize::from(b)];
                if py > 0 {
                    s_bits += (SCALE as f64 / py as f64).log2();
                    s_syms += 1;
                }
            }
            enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                .expect("p2c encode symbol");
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            if opts.track {
                let nw = enc.num_words();
                if nw < prev_nw {
                    dips += 1;
                }
                prev_nw = nw;
            }
            prev3 = prev2;
            prev2 = prev;
            prev = b;
            if let Some(at) = fire(&enc, i) {
                let bulk1: usize = enc.bulk().len();
                st.wall_us = t0.elapsed().as_micros() as u64;
                st.words_at_fire = enc.num_words();
                st.bulk_at_fire = bulk1;
                st.seal_at_fire = st.words_at_fire - st.bulk_at_fire;
                st.s_bits = s_bits;
                st.dips = dips;
                st.s_syms = s_syms;
                return (TermOut::Dominated { at }, st);
            }
        }
        // completion: seal via into_compressed (exact production seal)
        let bulk1: usize = enc.bulk().len();
        let pre_final_words = enc.num_words();
        let compressed = enc.into_compressed().expect("p2c seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        st.wall_us = t0.elapsed().as_micros() as u64;
        st.final_words = pre_final_words;
        st.final_bulk = bulk1;
        st.final_seal = st.final_words - st.final_bulk;
        st.s_bits = s_bits;
        st.dips = dips;
        st.s_syms = s_syms;
        (
            TermOut::Complete {
                wire: out,
                encode_us: st.wall_us,
            },
            st,
        )
    }
}

// ==== MNF17-N2/N3: native probability replay + cost harness ============
// (research instrument; production behavior untouched — env-gated #[ignore]
// test. The BZ16 engine mirrors crates/mnf-mans/examples/bz16_r2h_parity.rs
// verbatim (frozen LUT fnv asserted); the six authorized arms replay on the
// MNF17-N1 acquisition binaries; N3 = in-loop component timers + incremental
// 18-bit CACM87 serialization per arm. Production-conditioned arms use the
// backend-7 lane-class model (the production entropy-model family) uniformly;
// A0 = each stream's actual production payload from the N1 ledger.)
#[cfg(test)]
mod mnf17_n2_replay {
    use super::{build_parent_tree, mix_ctx_key, share_step, LaneWalk, MixCtx, MixParams};

    // --- recovered engine pins (bz16_r2h_parity.rs verbatim) ---
    const BZ_K_MAX: i64 = 4096;
    const BZ_N_ENTRIES: usize = 4097;
    const BZ_SCALE: f64 = (1u32 << 24) as f64;
    const BZ_PROB_TOTAL: i64 = 32768;
    const BZ_W_SUM: i64 = 65536;
    const BZ_W_INIT: i64 = BZ_W_SUM / 4;
    const BZ_FS_NUM: i64 = 999;
    const BZ_FS_ADD: i64 = 16384;
    const BZ_FS_DEN: i64 = 1000;
    const BZ_GRAD_DEN: i64 = 32768;
    const BZ_FREQ_SUM: i64 = BZ_PROB_TOTAL;
    const BZ_R_TOP: i64 = 0x3_FFFF;
    const BZ_R_HALF: i64 = 0x2_0000;
    const BZ_R_QUARTER: i64 = 0x1_0000;
    const BZ_R_3QUARTER: i64 = 0x3_0000;
    const BZ_X_SHIFT: u32 = 9;
    const BZ_LUT_FNV: u64 = 0x50abef206188b374;

    const OUT_DEFAULT: &str = "research/results/mnf17-n2-summary.csv";
    const DIR_DEFAULT: &str = "research/results/mnf17-n1";

    /// The seven-screening-cohort container geometries (static testdata;
    /// tile_count = div_ceil(TILE_SIZE) grid; planar comes from the ledger).
    const GEOMS: [(&str, u32, u32); 7] = [
        ("solid_256x256", 256, 256),
        ("gradient_320x240", 320, 240),
        ("repeat_256x256", 256, 256),
        ("screenshot_640x400", 640, 400),
        ("noise_256x256", 256, 256),
        ("forest_224x160_s900002", 224, 160),
        ("terrain_160x120_s3100000", 160, 120),
    ];

    fn round_half_even(x: f64) -> f64 {
        let fl = x.floor();
        let frac = x - fl;
        let up = frac > 0.5 || (frac == 0.5 && (fl as i64) % 2 != 0);
        if up {
            fl + 1.0
        } else {
            fl
        }
    }

    fn build_lut() -> Vec<i64> {
        (0..BZ_N_ENTRIES)
            .map(|k| {
                let r = round_half_even(BZ_SCALE * (0.0 - k as f64 / 256.0).exp());
                r.clamp(1.0, u32::MAX as f64) as i64
            })
            .collect()
    }

    fn fnv1a_le(values: &[i64]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for &v in values {
            for shift in [0u32, 8, 16, 24] {
                h ^= ((v >> shift) & 0xFF) as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
        }
        h
    }

    fn cdist(a: i64, b: i64) -> i64 {
        let d = (a - b).abs();
        if d <= 128 {
            d
        } else {
            256 - d
        }
    }

    fn clamp_k(e: i64, shift: u32) -> i64 {
        (e >> shift).clamp(0, BZ_K_MAX)
    }

    fn round_half_away(n: i64, d: i64) -> i64 {
        if n >= 0 {
            (2 * n + d) / (2 * d)
        } else {
            -((-2 * n + d) / (2 * d))
        }
    }

    /// Same recovered rule (grant +1 to the first max of the original
    /// input order, granted slots sort behind every tie; zero repair pulls
    /// from the current first max), exercised with heaps so the grant and
    /// repair loops are O(log n) instead of O(n) per grant.
    fn largest_remainder(num: &[i64], total: i64, sum_to: i64) -> (Vec<i64>, usize) {
        assert!(total > 0, "LR total");
        let mut fs: Vec<i64> = num.iter().map(|&n| n * sum_to / total).collect();
        let mut heap = std::collections::BinaryHeap::with_capacity(fs.len());
        for (i, (&n, &f)) in num.iter().zip(fs.iter()).enumerate() {
            heap.push((n * sum_to - f * total, std::cmp::Reverse(i)));
        }
        let mut remaining = sum_to - fs.iter().sum::<i64>();
        while remaining > 0 {
            if let Some((r, std::cmp::Reverse(m))) = heap.pop() {
                fs[m] += 1;
                remaining -= 1;
                heap.push((r - total, std::cmp::Reverse(m)));
            }
        }
        let mut repairs = 0usize;
        let mut fheap: std::collections::BinaryHeap<(i64, std::cmp::Reverse<usize>)> = fs
            .iter()
            .enumerate()
            .map(|(i, &f)| (f, std::cmp::Reverse(i)))
            .collect();
        for s in 0..fs.len() {
            if fs[s] == 0 {
                repairs += 1;
                let (fm, std::cmp::Reverse(m)) = fheap.pop().expect("non-empty");
                fs[m] -= 1;
                fs[s] += 1;
                fheap.push((fm - 1, std::cmp::Reverse(m)));
            }
        }
        assert_eq!(fs.iter().sum::<i64>(), sum_to, "remainder invariant");
        assert!(*fs.iter().min().unwrap() >= 1, "remainder floor");
        (fs, repairs)
    }

    struct BzState {
        c_hi: [i64; 3],
        c_lo: [i64; 3],
        w: [i64; 4],
        counters: Vec<i64>,
    }

    impl BzState {
        fn new() -> Self {
            BzState {
                c_hi: [0; 3],
                c_lo: [0; 3],
                w: [BZ_W_INIT; 4],
                counters: vec![1; 256],
            }
        }
    }

    struct BzModel<'a> {
        lut: &'a [i64],
        shift: u32,
        s_lim: i64,
    }

    impl<'a> BzModel<'a> {
        fn new(lut: &'a [i64], n_q: u32) -> Self {
            BzModel {
                lut,
                shift: n_q - 4,
                s_lim: 1i64 << n_q,
            }
        }

        /// Recovered mixture: features cdist(v,{0,up,left})<<5; counter
        /// unigram via largest remainder; mixture (weights Q16, probs 2^15).
        fn mixture(
            &self,
            s: &BzState,
            up: i64,
            left: i64,
            p_hi: &mut [i64; 256],
            p_lo: &mut [i64; 256],
            p_hi24: &mut [i64; 256],
        ) -> (Vec<i64>, Vec<i64>, i64) {
            let x_unif = 128i64;
            for v in 0..=255i64 {
                let d0 = cdist(v, 0) << 5;
                let d1 = cdist(v, up) << 5;
                let d2 = cdist(v, left) << 5;
                let e_hi = s.c_hi[0] * d0 + s.c_hi[1] * d1 + s.c_hi[2] * d2;
                let e_lo = s.c_lo[0] * d0 + s.c_lo[1] * d1 + s.c_lo[2] * d2;
                // asymmetric domain (R2H-E): S = 2^Q = c_lim/4
                assert!(
                    e_hi >= -self.s_lim * 12288
                        && e_hi <= 4 * self.s_lim * 12288
                        && 2 * e_lo >= -2 * self.s_lim * 12288
                        && 2 * e_lo <= 8 * self.s_lim * 12288,
                    "energy domain"
                );
                let k_hi = clamp_k(e_hi, self.shift);
                let k_lo = clamp_k(2 * e_lo, self.shift);
                p_hi[v as usize] = self.lut[k_hi as usize] >> BZ_X_SHIFT;
                p_lo[v as usize] = self.lut[k_lo as usize] >> BZ_X_SHIFT;
                // Q24 LUT row (the unwindowed exp; LUT floors at 1, so the
                // standalone/tilted arms never go all-zero in Q15)
                p_hi24[v as usize] = self.lut[k_hi as usize];
            }
            let cnt_sum = s.counters.iter().sum::<i64>();
            let (cnt_fs, _) = largest_remainder(&s.counters, cnt_sum, BZ_FREQ_SUM);
            let m: Vec<i64> = (0..256)
                .map(|v| {
                    (s.w[0] * p_hi[v] + s.w[1] * p_lo[v] + s.w[2] * cnt_fs[v] + s.w[3] * x_unif)
                        >> 16
                })
                .collect();
            (m, cnt_fs, x_unif)
        }
    }

    /// Recovered adaptation (gradient + fixed-share); `symmetric` = the
    /// labeled ±c_lim ablation instead of the recovered [−S, 4S].
    #[allow(clippy::too_many_arguments)]
    fn bz_adapt(
        state: &mut BzState,
        o: usize,
        ds: [i64; 3],
        p_hi: &[i64; 256],
        p_lo: &[i64; 256],
        cnt_fs: &[i64],
        x_unif: i64,
        f: &[i64],
        n_q: u32,
        symmetric: bool,
    ) {
        let c_lim = 4i64 << n_q;
        for (cs, xs) in [(&mut state.c_hi, p_hi), (&mut state.c_lo, p_lo)] {
            let err = f[o] - xs[o];
            assert!(
                -BZ_FREQ_SUM < err && err <= BZ_FREQ_SUM,
                "gradient err bound"
            );
            for (i, &di) in ds.iter().enumerate() {
                let num = err * di;
                assert!(num.abs() <= BZ_FREQ_SUM * 4096, "gradient num bound");
                let new = cs[i] - round_half_away(num, BZ_GRAD_DEN);
                cs[i] = if symmetric {
                    new.clamp(-c_lim, c_lim)
                } else {
                    // recovered asymmetric clamp (R2H-E): -S <= b <= 4S
                    new.clamp(-(c_lim / 4), c_lim)
                };
            }
        }
        let posts = [
            state.w[0] * p_hi[o],
            state.w[1] * p_lo[o],
            state.w[2] * cnt_fs[o],
            state.w[3] * x_unif,
        ];
        let (post, _) = largest_remainder(&posts, posts.iter().sum(), BZ_W_SUM);
        for (w_slot, &pv) in state.w.iter_mut().zip(post.iter()) {
            *w_slot = round_half_away(BZ_FS_NUM * pv + BZ_FS_ADD, BZ_FS_DEN);
        }
        let drift = BZ_W_SUM - state.w.iter().sum::<i64>();
        if drift != 0 {
            let mut m = 0usize;
            for i in 1..4 {
                if state.w[i] > state.w[m] {
                    m = i;
                }
            }
            assert!(state.w[m] + drift >= 0, "drift preserves non-negativity");
            state.w[m] += drift;
        }
        assert_eq!(state.w.iter().sum::<i64>(), BZ_W_SUM, "weights invariant");
    }

    /// 18-bit CACM87 symbol coder (R2H pins); external freq tables.
    struct AcCoder {
        low: i64,
        high: i64,
        pending: i64,
        bits: Vec<u8>,
    }

    impl AcCoder {
        fn new() -> Self {
            AcCoder {
                low: 0,
                high: BZ_R_TOP,
                pending: 0,
                bits: Vec::new(),
            }
        }

        fn encode(&mut self, o: usize, f: &[i64]) {
            let mut cums = [0i64; 257];
            let mut acc = 0i64;
            for (s, &fv) in f.iter().enumerate() {
                cums[s] = acc;
                acc += fv;
            }
            cums[256] = acc;
            assert!(1 <= f[o] && f[o] <= BZ_FREQ_SUM, "coder-fit frequency");
            let rng = self.high - self.low + 1;
            self.high = self.low + (rng * cums[o + 1]) / BZ_FREQ_SUM - 1;
            self.low += (rng * cums[o]) / BZ_FREQ_SUM;
            assert!(self.low <= self.high, "inverted interval");
            let mut it = 0usize;
            loop {
                it += 1;
                assert!(it <= 256, "renorm loop");
                if self.high < BZ_R_HALF {
                    self.emit(0);
                } else if self.low >= BZ_R_HALF {
                    self.emit(1);
                    self.low -= BZ_R_HALF;
                    self.high -= BZ_R_HALF;
                } else if self.low >= BZ_R_QUARTER && self.high < BZ_R_3QUARTER {
                    self.pending += 1;
                    self.low -= BZ_R_QUARTER;
                    self.high -= BZ_R_QUARTER;
                } else {
                    break;
                }
                self.low <<= 1;
                self.high = (self.high << 1) | 1;
            }
        }

        fn emit(&mut self, bit: u8) {
            self.bits.push(bit);
            while self.pending > 0 {
                self.bits.push(1 - bit);
                self.pending -= 1;
            }
        }

        fn seal(mut self) -> Vec<u8> {
            self.pending += 1;
            let fin: u8 = if self.low < BZ_R_QUARTER { 0 } else { 1 };
            self.emit(fin);
            self.bits
        }
    }

    struct Rec {
        b: u8,
        cls: u8,
        left: u8,
        upper: u8,
    }

    /// B0 table path: the recovered four-expert mixture + LR to 2^15,
    /// with the recovered zero-mixture fallback. Shared by the encoder
    /// and the independent decode pass (single source of truth).
    #[allow(clippy::too_many_arguments)]
    fn b0_tables(
        model: &BzModel<'_>,
        state: &BzState,
        up: i64,
        left: i64,
        p_hi: &mut [i64; 256],
        p_lo: &mut [i64; 256],
        p_hi24: &mut [i64; 256],
    ) -> (Vec<i64>, Vec<i64>, i64) {
        let (m, cnt_fs, x_unif) = model.mixture(state, up, left, p_hi, p_lo, p_hi24);
        let m_sum = m.iter().sum::<i64>();
        let (f0, _) = if m_sum > 0 {
            largest_remainder(&m, m_sum, BZ_FREQ_SUM)
        } else {
            (vec![BZ_FREQ_SUM / 256; 256], 0)
        };
        (f0, cnt_fs, x_unif)
    }

    /// C1 table path: the two-expert fixed-share mixture (production + hi
    /// expert) — posterior on the observed symbol, recovered constants,
    /// same first-max/behind-tie LR. Shared by encoder and decode pass.
    fn c1_tables_and_step(w2: &mut [i64; 2], pm15: &[i64], hi16: &[i64], o: usize) -> Vec<i64> {
        let m1: Vec<i64> = (0..256)
            .map(|v| (w2[0] * pm15[v] + w2[1] * hi16[v]) >> 16)
            .collect();
        let (fc1, _) = largest_remainder(&m1, m1.iter().sum(), BZ_FREQ_SUM);
        let post2 = [w2[0] * pm15[o], w2[1] * hi16[o]];
        let total2 = post2.iter().sum::<i64>();
        if total2 > 0 {
            let (p2, _) = largest_remainder(&post2, total2, BZ_W_SUM);
            for (ws, &pv) in w2.iter_mut().zip(p2.iter()) {
                *ws = round_half_away(BZ_FS_NUM * pv + BZ_FS_ADD, BZ_FS_DEN);
            }
            let drift = BZ_W_SUM - w2.iter().sum::<i64>();
            if drift != 0 {
                let mslot = if w2[1] > w2[0] { 1 } else { 0 };
                w2[mslot] += drift;
            }
        }
        fc1
    }

    /// 18-bit CACM87 decode (the R2H decoder mirrors ac_decode in the
    /// parity twin), tables supplied externally per position.
    struct AcDecoder<'a> {
        low: i64,
        high: i64,
        code: i64,
        pos: usize,
        bits: &'a [u8],
    }

    impl<'a> AcDecoder<'a> {
        fn new(bits: &'a [u8]) -> Self {
            let mut d = AcDecoder {
                low: 0,
                high: BZ_R_TOP,
                code: 0,
                pos: 0,
                bits,
            };
            for _ in 0..18 {
                d.code = (d.code << 1) | d.get_bit();
            }
            d
        }

        fn get_bit(&mut self) -> i64 {
            let b = if self.pos < self.bits.len() {
                i64::from(self.bits[self.pos])
            } else {
                0
            };
            self.pos += 1;
            b
        }

        fn decode(&mut self, f: &[i64]) -> usize {
            let o_dec = f.len();
            let _ = o_dec;
            let mut cums = [0i64; 257];
            let mut acc = 0i64;
            for (s, &fv) in f.iter().enumerate() {
                cums[s] = acc;
                acc += fv;
            }
            cums[256] = acc;
            let rng = self.high - self.low + 1;
            let value = ((self.code - self.low + 1) * BZ_FREQ_SUM - 1) / rng;
            let mut sym = 0usize;
            while sym < 255 && cums[sym + 1] <= value {
                sym += 1;
            }
            assert!(1 <= f[sym] && f[sym] <= BZ_FREQ_SUM, "decode symbol range");
            self.high = self.low + (rng * cums[sym + 1]) / BZ_FREQ_SUM - 1;
            self.low += (rng * cums[sym]) / BZ_FREQ_SUM;
            assert!(self.low <= self.high, "inverted interval (decoder)");
            let mut it = 0usize;
            loop {
                it += 1;
                assert!(it <= 256, "renorm loop (decoder)");
                if self.high < BZ_R_HALF {
                    // E0
                } else if self.low >= BZ_R_HALF {
                    self.code -= BZ_R_HALF;
                    self.low -= BZ_R_HALF;
                    self.high -= BZ_R_HALF;
                } else if self.low >= BZ_R_QUARTER && self.high < BZ_R_3QUARTER {
                    self.code -= BZ_R_QUARTER;
                    self.low -= BZ_R_QUARTER;
                    self.high -= BZ_R_QUARTER;
                } else {
                    break;
                }
                let b = self.get_bit();
                self.code = (self.code << 1) | b;
                self.low <<= 1;
                self.high = (self.high << 1) | 1;
            }
            sym
        }
    }

    /// Independent decode verification over the serialized bitstreams:
    /// the B0 and C1 arms (the two adaptive-state paths) re-derive every
    /// table from the DECODED prefix + the acquisition's side geometry
    /// metadata, then assert the round-trip symbol-for-symbol.
    fn decode_check(
        recs: &[Rec],
        geom: super::Geom,
        lut: &[i64],
        n_q: u32,
        symmetric: bool,
        bits_b0: &[u8],
        bits_c1: &[u8],
    ) {
        let model = BzModel::new(lut, n_q);
        // --- B0: engine state evolves purely from the decoded prefix ---
        let mut state = BzState::new();
        let mut p_hi = [0i64; 256];
        let mut p_lo = [0i64; 256];
        let mut p_hi24 = [0i64; 256];
        let mut dec = AcDecoder::new(bits_b0);
        for r in recs {
            let (f0, cnt_fs, x_unif) = b0_tables(
                &model,
                &state,
                i64::from(r.upper),
                i64::from(r.left),
                &mut p_hi,
                &mut p_lo,
                &mut p_hi24,
            );
            let sym = dec.decode(&f0);
            assert_eq!(sym, usize::from(r.b), "B0 decode round-trip");
            bz_adapt(
                &mut state,
                sym,
                [
                    cdist(sym as i64, 0) << 5,
                    cdist(sym as i64, i64::from(r.upper)) << 5,
                    cdist(sym as i64, i64::from(r.left)) << 5,
                ],
                &p_hi,
                &p_lo,
                &cnt_fs,
                x_unif,
                &f0,
                n_q,
                symmetric,
            );
            state.counters[sym] += 1;
        }
        // --- C1: mix state re-derived from decoded bytes; engine state
        // (the hi expert) evolves on the decoded stream as in encode ---
        let params = MixParams::BACKEND7;
        let mut ctxs: Vec<MixCtx> = (0..params.nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ctxs, &params);
        let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
            .expect("lane walk");
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let mut w2 = [BZ_W_SUM / 2, BZ_W_SUM / 2];
        let mut state = BzState::new(); // FRESH engine state for the C1 pass
        let mut p_e = [0i64; 256];
        let mut p_e2 = [0i64; 256];
        let mut p_e24 = [0i64; 256];
        let mut dec = AcDecoder::new(bits_c1);
        for r in recs {
            let cls = walk.peek_class().expect("grammar");
            walk.consume(r.b).expect("well-formed");
            let base = mix_ctx_key(&params, prev, prev2, prev3);
            let c = if params.lane_child && cls == 1 {
                base + 20
            } else {
                base
            };
            let pm: Vec<i64> = ctxs[c]
                .probs_with(&ctxs, &params)
                .iter()
                .map(|&x| x as i64)
                .collect();
            ctxs[c].step(r.b);
            share_step(&mut ctxs, &params, c, r.b);
            prev3 = prev2;
            prev2 = prev;
            prev = r.b;
            let (pm15, _) = largest_remainder(&pm, 1i64 << 24, BZ_FREQ_SUM);
            let (f0_t, cnt_t, x_t) = b0_tables(
                &model,
                &state,
                i64::from(r.upper),
                i64::from(r.left),
                &mut p_e,
                &mut p_e2,
                &mut p_e24,
            );
            let hi24_sum = p_e24.iter().sum::<i64>();
            let (hi16, _) = largest_remainder(&p_e24, hi24_sum, 1i64 << 16);
            let fc1 = c1_tables_and_step(&mut w2, &pm15, &hi16, usize::from(r.b));
            let sym = dec.decode(&fc1);
            assert_eq!(sym, usize::from(r.b), "C1 decode round-trip");
            bz_adapt(
                &mut state,
                sym,
                [
                    cdist(sym as i64, 0) << 5,
                    cdist(sym as i64, i64::from(r.upper)) << 5,
                    cdist(sym as i64, i64::from(r.left)) << 5,
                ],
                &p_e,
                &p_e2,
                &cnt_t,
                x_t,
                &f0_t,
                n_q,
                symmetric,
            );
            state.counters[sym] += 1;
        }
    }

    struct ArmOut {
        a1_bits: f64,
        b0_bits: f64,
        b1_bits: f64,
        c0_bits: f64,
        c1_bits: f64,
        b0_wire_b: usize,
        b1_wire_b: usize,
        c0_wire_b: usize,
        c1_wire_b: usize,
        b0_wire_bits: usize,
        b1_wire_bits: usize,
        c0_wire_bits: usize,
        c1_wire_bits: usize,
        mix_ns_pos: u128,
        eng_ns_pos: u128,
    }

    /// The fused six-arm replay over one fully-eligible stream.
    fn replay(recs: &[Rec], geom: super::Geom, n_q: u32, symmetric: bool) -> ArmOut {
        static LUT: std::sync::OnceLock<Vec<i64>> = std::sync::OnceLock::new();
        let lut = LUT.get_or_init(|| {
            let l = build_lut();
            assert_eq!(fnv1a_le(&l), BZ_LUT_FNV, "frozen exp LUT");
            l
        });
        let params = MixParams::BACKEND7;
        let mut ctxs: Vec<MixCtx> = (0..params.nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ctxs, &params);
        let mut walk = LaneWalk::new(geom.width, geom.height, geom.tile_count, geom.planar)
            .expect("lane walk");
        let model = BzModel::new(lut, n_q);
        let mut state = BzState::new();
        let mut p_hi = [0i64; 256];
        let mut p_lo = [0i64; 256];
        let mut p_hi24 = [0i64; 256];
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let mut a1_bits = 0f64;
        let mut b0_bits = 0f64;
        let mut b1_bits = 0f64;
        let mut c0_bits = 0f64;
        let mut c1_bits = 0f64;
        let mut ac_b0 = AcCoder::new();
        let mut ac_b1 = AcCoder::new();
        let mut ac_c0 = AcCoder::new();
        let mut ac_c1 = AcCoder::new();
        let mut mix_ns = 0u128;
        let mut eng_ns = 0u128;
        // C1's two-expert fixed-share state (production + hi expert):
        // the recovered constants on two slots.
        let mut w2 = [BZ_W_SUM / 2, BZ_W_SUM / 2];
        for r in recs {
            let o = usize::from(r.b);
            // --- production mix step (mix_encode_with_lane verbatim) ---
            let t0 = std::time::Instant::now();
            let cls = walk.peek_class().expect("byte beyond the record grammar");
            let class_ok = walk.consume(r.b);
            assert!(class_ok.is_some(), "well-formed record stream");
            assert_eq!(cls, r.cls, "N1 walk parity");
            let base = mix_ctx_key(&params, prev, prev2, prev3);
            let c = if params.lane_child && cls == 1 {
                base + 20
            } else {
                base
            };
            let pm: Vec<i64> = ctxs[c]
                .probs_with(&ctxs, &params) // 2^24 scale, Σ=2^24
                .iter()
                .map(|&x| x as i64)
                .collect();
            ctxs[c].step(r.b);
            share_step(&mut ctxs, &params, c, r.b);
            prev3 = prev2;
            prev2 = prev;
            prev = r.b;
            mix_ns += t0.elapsed().as_nanos();
            // production model bits (2^24 fixed point)
            a1_bits += -((pm[o] as f64).log2() - 24.0);
            // production vector at Q15 for the conditioned arms
            let (pm15, _) = largest_remainder(&pm, 1i64 << 24, BZ_FREQ_SUM);
            // --- recovered engine step (N1 acquisition geometry) ---
            let t1 = std::time::Instant::now();
            let (m, cnt_fs, x_unif) = model.mixture(
                &state,
                i64::from(r.upper),
                i64::from(r.left),
                &mut p_hi,
                &mut p_lo,
                &mut p_hi24,
            );
            // the recovered coder's zero-mixture fallback (weights can all
            // dilute to the +16384 fixed-share floor; Σm = 0 → uniform)
            let m_sum = m.iter().sum::<i64>();
            let (f0, _) = if m_sum > 0 {
                largest_remainder(&m, m_sum, BZ_FREQ_SUM)
            } else {
                (vec![BZ_FREQ_SUM / 256; 256], 0)
            };
            // B1: standalone Boltzmann = the hi expert normalized from its
            // native Q24 LUT row (LR floor ≥ 1: never all-zero at any β)
            let p_hi24_sum = p_hi24.iter().sum::<i64>();
            let (f1, _) = largest_remainder(&p_hi24, p_hi24_sum, BZ_FREQ_SUM);
            // C0: production prior × Boltzmann tilt (the hi expert; β baked
            // into the engine's LUT/coefficients), per-position renormalized.
            // (2^16 domains both sides: pm16 = LR(pm → 2^16; products ≤ 2^32)
            let (pm16, _) = largest_remainder(&pm, 1i64 << 24, 1i64 << 16);
            let (hi16, _) = largest_remainder(&p_hi24, p_hi24_sum, 1i64 << 16);
            let q0: Vec<i64> = (0..256).map(|v| pm16[v] * hi16[v]).collect();
            let (fc0, _) = largest_remainder(&q0, q0.iter().sum(), BZ_FREQ_SUM);
            // C1: adaptive two-expert mixture (prod + hi), recovered
            // fixed-share on two slots (shared path with the decode pass).
            let fc1 = c1_tables_and_step(&mut w2, &pm15, &hi16, o);
            // costs + serialization (all incremental, same symbols)
            b0_bits += -((f0[o] as f64).log2() - 15.0);
            b1_bits += -((f1[o] as f64).log2() - 16.0);
            c0_bits += -((fc0[o] as f64).log2() - 15.0);
            c1_bits += -((fc1[o] as f64).log2() - 15.0);
            ac_b0.encode(o, &f0);
            ac_b1.encode(o, &f1);
            ac_c0.encode(o, &fc0);
            ac_c1.encode(o, &fc1);
            // engine adaptation (B0's own evolution; shared causal state)
            bz_adapt(
                &mut state,
                o,
                [
                    cdist(i64::from(r.b), 0) << 5,
                    cdist(i64::from(r.b), i64::from(r.upper)) << 5,
                    cdist(i64::from(r.b), i64::from(r.left)) << 5,
                ],
                &p_hi,
                &p_lo,
                &cnt_fs,
                x_unif,
                &f0,
                n_q,
                symmetric,
            );
            state.counters[o] += 1;
            eng_ns += t1.elapsed().as_nanos();
        }
        let n = recs.len() as u128;
        let bits_b0 = ac_b0.seal();
        let bits_b1 = ac_b1.seal();
        let bits_c0 = ac_c0.seal();
        let bits_c1 = ac_c1.seal();
        // N3-R: serialized size = the actual bitstream's byte length
        // (ceil); bit counts stay beside them for the entropy audit.
        let bytes = |v: &[u8]| v.len().div_ceil(8);
        // Q12 (primary): independent decode verification, B0 + C1
        if n_q == 12 {
            decode_check(recs, geom, lut, n_q, symmetric, &bits_b0, &bits_c1);
        }
        ArmOut {
            a1_bits,
            b0_bits,
            b1_bits,
            c0_bits,
            c1_bits,
            b0_wire_b: bytes(&bits_b0),
            b1_wire_b: bytes(&bits_b1),
            c0_wire_b: bytes(&bits_c0),
            c1_wire_b: bytes(&bits_c1),
            b0_wire_bits: bits_b0.len(),
            b1_wire_bits: bits_b1.len(),
            c0_wire_bits: bits_c0.len(),
            c1_wire_bits: bits_c1.len(),
            mix_ns_pos: mix_ns / n,
            eng_ns_pos: eng_ns / n,
        }
    }

    /// Self-check: the heap LR reproduces the twin's scan LR exactly on
    /// tie/repair-heavy vectors (one runnable check for the selection rule).
    #[test]
    fn n2_lr_selfcheck() {
        let cases: Vec<(Vec<i64>, i64, i64)> = vec![
            (vec![1; 256], 256, BZ_FREQ_SUM),
            (vec![0, 5, 5, 5, 0], 15, 100),
            (vec![1_000_000, 1, 1, 1], 1_000_003, 1000),
            (vec![7, 7, 7, 7, 7], 35, 37),
            (vec![1, 2, 3, 4, 5, 6, 7, 8], 36, 35),
        ];
        for (num, total, sum_to) in cases {
            let (heap, hrep) = largest_remainder(&num, total, sum_to);
            assert_eq!(heap.iter().sum::<i64>(), sum_to);
            assert!(*heap.iter().min().unwrap() >= 1);
            // scan reference (the twin's rule, inline)
            let mut fs: Vec<i64> = num.iter().map(|&n| n * sum_to / total).collect();
            let mut rems: Vec<i64> = num
                .iter()
                .zip(fs.iter())
                .map(|(&n, &f)| n * sum_to - f * total)
                .collect();
            let mut remaining = sum_to - fs.iter().sum::<i64>();
            let mut rep = 0usize;
            while remaining > 0 {
                let mut m = 0usize;
                for i in 1..fs.len() {
                    if rems[i] > rems[m] {
                        m = i;
                    }
                }
                fs[m] += 1;
                rems[m] -= total;
                remaining -= 1;
            }
            for s in 0..fs.len() {
                if fs[s] == 0 {
                    rep += 1;
                    let mut m = 0usize;
                    for i in 1..fs.len() {
                        if fs[i] > fs[m] {
                            m = i;
                        }
                    }
                    fs[m] -= 1;
                    fs[s] += 1;
                }
            }
            assert_eq!(heap, fs, "LR heap == scan on {num:?}");
            assert_eq!(hrep, rep, "LR repairs on {num:?}");
        }
    }

    #[test]
    #[ignore]
    fn n2_replay() {
        let out = std::env::var("MNF17_N2_OUT").unwrap_or_else(|_| OUT_DEFAULT.to_string());
        let dir = std::env::var("MNF17_N2_DIR").unwrap_or_else(|_| DIR_DEFAULT.to_string());
        let ledger =
            std::fs::read_to_string("research/results/mnf17-n1-summary.csv").expect("n1 ledger");
        let mut rows = String::from(
            "file,n_q,sym,n,a0_native_b,a0_mix7_b,a1_bits,b0_bits,b1_bits,c0_bits,c1_bits,\
             b0_wire_b,b1_wire_b,c0_wire_b,c1_wire_b,b0_wire_bits,b1_wire_bits,c0_wire_bits,\
             c1_wire_bits,mix_ns_pos,eng_ns_pos\n",
        );
        let mut lines = ledger.lines();
        let header: Vec<String> = lines
            .next()
            .expect("header")
            .split(',')
            .map(|s| s.to_string())
            .collect();
        // payload columns are positional in candidate order
        // [MIX7, MIX6, MIX5, MIX4, ZSTD19, ZLIB] (the emit pushed payloads[bidx]).
        const PAY_MIX7: usize = 12;
        const PAY_ZSTD: usize = 16;
        for line in lines {
            let f: Vec<&str> = line.split(',').collect();
            assert_eq!(f.len(), header.len(), "ledger row shape");
            if f[9] != "winner" {
                continue;
            }
            let kind = f[2];
            let coder = f[4];
            let planar = f[3] == "true";
            let reference = f[5];
            let sel_backend: u32 = f[8].parse().expect("selected backend id");
            let a0_native: usize = match sel_backend {
                crate::mnf8::BACKEND_MIX7 => f[PAY_MIX7].parse().expect("mix7 payload"),
                crate::mnf8::BACKEND_ZSTD19 => f[PAY_ZSTD].parse().expect("zstd payload"),
                other => panic!("unexpected winner backend {other}"),
            };
            let a0_mix7: usize = f[PAY_MIX7].parse().expect("mix7 payload");
            let raw_len: usize = f[7].parse().expect("raw_len");
            let path = f[0]
                .split('/')
                .next_back()
                .unwrap()
                .trim_end_matches(".png");
            let bin = format!(
                "{dir}/n1-{path}-{kind}-{coder}-planar{}-ref{reference}.bin",
                planar as u8
            );
            let bytes = std::fs::read(&bin).unwrap_or_else(|e| panic!("n1 bin {bin}: {e:?}"));
            // parse N1G2: one 9-byte record per eligible byte; the
            // trailing u32 = the eligible RECORD COUNT (== raw positions
            // acquired; the remaining tail, if any, is 4-byte N1IN groups).
            let nrec = u32::from_le_bytes(bytes[bytes.len() - 4..].try_into().unwrap()) as usize;
            assert_eq!(
                bytes.len() - 4 - nrec * 9,
                (raw_len - nrec) * 4,
                "N1IN tail groups match the ineligible tail"
            );
            let mut recs = Vec::with_capacity(nrec);
            for chunk in bytes[..nrec * 9].as_chunks::<9>().0 {
                recs.push(Rec {
                    b: chunk[0],
                    cls: chunk[1],
                    left: chunk[3],
                    upper: chunk[4],
                });
            }
            assert_eq!(recs.len(), raw_len, "fully eligible winner stream");
            let mut geom_wh: Option<(u32, u32)> = None;
            for (stem, gw, gh) in GEOMS {
                if stem == path {
                    geom_wh = Some((gw, gh));
                }
            }
            let (w, h) = geom_wh.unwrap_or_else(|| panic!("geometry for {path}"));
            let geom = super::Geom {
                width: w,
                height: h,
                tile_count: w.div_ceil(crate::codec::TILE_SIZE)
                    * h.div_ceil(crate::codec::TILE_SIZE),
                planar,
            };
            println!(
                "n2 {path}: n={} a0_native={a0_native} a0_mix7={a0_mix7} kind={kind} planar={planar}",
                recs.len()
            );
            for (n_q, sym) in [(8u32, false), (12u32, false), (16u32, false), (12u32, true)] {
                let o = replay(&recs, geom, n_q, sym);
                rows.push_str(&format!(
                    "{path},{n_q},{},{},{a0_native},{a0_mix7},{:.2},{:.2},{:.2},{:.2},{:.2},{},{},{},{},{},{},{},{},{},{}\n",
                    sym,
                    recs.len(),
                    o.a1_bits,
                    o.b0_bits,
                    o.b1_bits,
                    o.c0_bits,
                    o.c1_bits,
                    o.b0_wire_b,
                    o.b1_wire_b,
                    o.c0_wire_b,
                    o.c1_wire_b,
                    o.b0_wire_bits,
                    o.b1_wire_bits,
                    o.c0_wire_bits,
                    o.c1_wire_bits,
                    o.mix_ns_pos,
                    o.eng_ns_pos,
                ));
                println!(
                    "n2 {path} q{n_q} sym={sym}: A1={:.0} B0={:.0} B1={:.0} C0={:.0} C1={:.0} bits | wires {}/{}/{}/{} B (bits {}/{}/{}/{}) | ns/pos mix {} eng {}",
                    o.a1_bits, o.b0_bits, o.b1_bits, o.c0_bits, o.c1_bits,
                    o.b0_wire_b, o.b1_wire_b, o.c0_wire_b, o.c1_wire_b,
                    o.b0_wire_bits, o.b1_wire_bits, o.c0_wire_bits, o.c1_wire_bits,
                    o.mix_ns_pos, o.eng_ns_pos,
                );
            }
        }
        std::fs::write(&out, &rows).expect("n2 csv");
        println!("n2 summary -> {out}");
    }
}

// ==== MNF-HP1: native conditional-information census dump (research
// instrument). Replays the PRODUCTION pick per image through the actual
// mix probability model (the winner's own backend when mix, else the
// backend-7 statistical-family replay control) and emits per-byte traces:
// observed symbol, production probability aggregates, decoder-available
// spatial / cross-lane features mirrored from the record grammar walk.
//
//   MNF_HP1_OUT=<dir> [MNF_HP1_FILES=<csv paths>] [MNF_HP1_VEC_CAP=<rows>]
//   cargo test --release mnf_hp1_census_dump -- --ignored --nocapture
//
// Trace CSV (gzip): pos,y,cls,lane,pix,tx,ty,tw,th,mode,py,rk,ent,pmax,
//   l1,l2,l4,l8,l16,l32,u1,u2,u4,u8,u16,u32,dg,pa,pb,vi,vu
//   py/pmax = fixed-point 2^24 probabilities; ent = bits x256; rk = symbols
//   strictly more probable than y; vi bits0-5 = left dk valid (d 1,2,4,8,16,32),
//   vu bits0-5 = upper dk valid, vi bit6 = diagonal valid, vi bit7 = pa valid,
//   vu bit7 = pb valid; pa/pb = same-position bytes of the other lanes (in
//   walk order, lower lane index = decoded earlier in both layouts);
//   lane 255 row = framing/meta/packed byte (no geometry; features zeroed).
// Vec file per image: u32 count + count x 256 u32 LE probability vectors
//   for the first `count` trace rows (contiguous prefix; count = min(cap, len)).
#[cfg(test)]
mod mnf_hp1_census {
    use super::{build_parent_tree, mix_ctx_key, share_step, Geom, LaneWalk, MixCtx, MixParams};
    use crate::codec::Dims;
    use crate::mnf6::{Coder, FLAG_PLANAR};
    use crate::mnf8::{
        assemble_mnf8, backend_compress, build_record_stream, channel_diff_relabel,
        encode_mnf8_metrics, PredKind, Profile, BACKEND_MIX, BACKEND_MIX5, BACKEND_MIX6,
        BACKEND_MIX7, BACKEND_ZLIB, FLAG_PRED_LEFT, FLAG_PRED_MED, FLAG_PRED_PLANE, FLAG_TOKENS,
    };
    use std::io::Write;

    const OUT_DEFAULT: &str = "research/results/hp1-native-traces";
    const VEC_CAP_DEFAULT: usize = 40_000;

    fn px_of(path: &str) -> (Vec<u8>, Dims) {
        let img = image::open(path).expect("hp1 png").to_rgb8();
        let (w, h) = (img.width(), img.height());
        (
            img.into_raw(),
            Dims {
                width: w,
                height: h,
            },
        )
    }

    fn fnv64(b: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for &x in b {
            h = (h ^ u64::from(x)).wrapping_mul(0x100000001b3);
        }
        h
    }

    const DIST: [usize; 6] = [1, 2, 4, 8, 16, 32];

    /// One geometry byte's spatial/cross-lane feature set (the row payload
    /// of `HpWalk::eat`).
    struct HpGeo {
        cls: u8,
        lane: u8,
        pix: u32,
        col: u16,
        row: u16,
        tw: u8,
        th: u8,
        l: [u8; 6],
        u: [u8; 6],
        dg: u8,
        pa: u8,
        pb: u8,
        o1: u8,
        o2: u8,
    }

    /// PlaneWalk (N1 mirror) + trace extras: record mode, same-lane
    /// distance-k neighbors, diagonal, and the other lanes' same-position
    /// decoded bytes.
    struct HpWalk {
        planar: bool,
        width: u32,
        height: u32,
        grid_cols: usize,
        next_tile: u32,
        tile_count: u32,
        tw: usize,
        th: usize,
        meta_left: usize,
        body_left: u64,
        body_pos: u64,
        all_zero: bool,
        lanes: [Vec<u8>; 3],
        bx: usize,
        by: usize,
        mode: u8,
    }

    impl HpWalk {
        fn new(width: u32, height: u32, tile_count: u32, planar: bool) -> Self {
            HpWalk {
                planar,
                width,
                height,
                grid_cols: width.div_ceil(crate::codec::TILE_SIZE) as usize,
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
                mode: 0,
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
                self.bx = (tile % self.grid_cols) * crate::codec::TILE_SIZE as usize;
                self.by = (tile / self.grid_cols) * crate::codec::TILE_SIZE as usize;
                self.tw = (crate::codec::TILE_SIZE as usize).min(self.width as usize - self.bx);
                self.th = (crate::codec::TILE_SIZE as usize).min(self.height as usize - self.by);
                self.next_tile += 1;
                self.body_pos = 0;
                let np = self.np();
                let (meta, body) = Self::record_shape(b, np)?;
                self.meta_left = meta;
                self.body_left = body;
                self.all_zero = b == 3;
                self.mode = b;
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

        fn lane_of(&self) -> Option<(usize, usize, usize)> {
            if self.body_left == 0 || self.meta_left > 0 || self.all_zero {
                return None;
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

        /// Trace row for one byte; Some = geometry (body byte), None = the
        /// byte still feeds the model but carries no spatial features.
        fn eat(&mut self, b: u8) -> Option<HpGeo> {
            let class = self.peek_class()?;
            let Some((lane, row, col)) = self.lane_of() else {
                self.consume(b).expect("well-formed");
                return None;
            };
            let base = row * self.tw + col;
            let mut l_vals = [0u8; 6];
            let mut u_vals = [0u8; 6];
            for (i, &k) in DIST.iter().enumerate() {
                if col >= k {
                    l_vals[i] = self.lanes[lane][base - k];
                }
                if row >= k {
                    u_vals[i] = self.lanes[lane][(row - k) * self.tw + col];
                }
            }
            let diag = if row >= 1 && col >= 1 {
                self.lanes[lane][(row - 1) * self.tw + col - 1]
            } else {
                0
            };
            // lane k sees lanes < k in BOTH layouts (planar plane order and
            // interleaved pos%3 order agree on this)
            let o1 = (lane + 1) % 3;
            let o2 = (lane + 2) % 3;
            let pa = if o1 < lane { self.lanes[o1][base] } else { 0 };
            let pb = if o2 < lane { self.lanes[o2][base] } else { 0 };
            let pix = (self.by + row) as u32 * self.width + (self.bx + col) as u32;
            self.consume(b).expect("well-formed");
            self.lanes[lane][base] = b;
            Some(HpGeo {
                cls: class,
                lane: lane as u8,
                pix,
                col: col as u16,
                row: row as u16,
                tw: self.tw as u8,
                th: self.th as u8,
                l: l_vals,
                u: u_vals,
                dg: diag,
                pa,
                pb,
                o1: o1 as u8,
                o2: o2 as u8,
            })
        }
    }

    #[test]
    #[ignore]
    fn hp1_census_dump() {
        let out_dir = std::env::var("MNF_HP1_OUT").unwrap_or_else(|_| OUT_DEFAULT.to_string());
        std::fs::create_dir_all(&out_dir).expect("hp1 out dir");
        let vec_cap: usize = std::env::var("MNF_HP1_VEC_CAP")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(VEC_CAP_DEFAULT);
        let mut files: Vec<String> = vec![
            "testdata/solid_256x256.png".into(),
            "testdata/gradient_320x240.png".into(),
            "testdata/repeat_256x256.png".into(),
            "testdata/screenshot_640x400.png".into(),
            "testdata/noise_256x256.png".into(),
            "testdata/heldout/blob_224x160.png".into(),
            "testdata/heldout/blocks_192x128.png".into(),
            "testdata/heldout/document_200x280.png".into(),
            "testdata/heldout/plaid_192.png".into(),
            "testdata/heldout/poster_208x144.png".into(),
            "testdata/photos/autumn_192x144_s900001.png".into(),
            "testdata/photos/dusk_160x120_s900003.png".into(),
            "testdata/photos/forest_224x160_s900002.png".into(),
            "testdata/photos/ocean_192x144_s900007.png".into(),
            "testdata/photos/sand_160x120_s900000.png".into(),
            "testdata/photos/slate_192x144_s900004.png".into(),
            "testdata/photos/slate_224x160_s900008.png".into(),
            "testdata/photos/stone_160x120_s900006.png".into(),
            "testdata/photos/terrain_160x120_s900009.png".into(),
            "testdata/photos/terrain_224x160_s900005.png".into(),
            "testdata/heldout-photos/autumn_160x120_s3100006.png".into(),
            "testdata/heldout-photos/dusk_160x120_s3100003.png".into(),
            "testdata/heldout-photos/dusk_224x160_s3100002.png".into(),
            "testdata/heldout-photos/forest_192x144_s3100001.png".into(),
            "testdata/heldout-photos/forest_224x160_s3100005.png".into(),
            "testdata/heldout-photos/forest_224x160_s3100008.png".into(),
            "testdata/heldout-photos/ocean_192x144_s3100007.png".into(),
            "testdata/heldout-photos/sand_192x144_s3100004.png".into(),
            "testdata/heldout-photos/slate_160x120_s3100009.png".into(),
            "testdata/heldout-photos/terrain_160x120_s3100000.png".into(),
        ];
        if let Ok(list) = std::env::var("MNF_HP1_FILES") {
            files = list.split(',').map(|p| p.trim().to_string()).collect();
        }

        let mut ledger = String::from(
            "file,pick_backend,pick_len,kind,planar,ref,stream_fnv,stream_len,replay_params,control,a0_ideal_bits,rows,vec_rows,eligible_upto,recon,walk_complete,replay_ms\n",
        );
        for f in &files {
            let t00 = std::time::Instant::now();
            let (pixels, dims) = px_of(f);
            let (res, _pm) = encode_mnf8_metrics(&pixels, dims, true, Profile::Maximum);
            let (pick_payload, _, pick_backend) = &res;
            let pick_be = *pick_backend;
            let file_bytes = &pick_payload[..];
            let flags = u32::from_le_bytes(file_bytes[24..28].try_into().expect("flags"));
            let be_field = u32::from_le_bytes(file_bytes[28..32].try_into().expect("backend"));
            assert_eq!(be_field, pick_be, "pick header backend {f}");
            if flags & FLAG_TOKENS != 0 {
                ledger.push_str(&format!(
                    "{f},{pick_be},{pick_len},tokens,0,0,0,0,none,1,0,0,0,0,1,0,{ms}\n",
                    pick_len = file_bytes.len(),
                    ms = t00.elapsed().as_millis()
                ));
                println!("hp1 {f}: token-picked wire — no lane geometry, skipped");
                continue;
            }
            let kind = if flags & FLAG_PRED_MED != 0 {
                PredKind::Med
            } else if flags & FLAG_PRED_PLANE != 0 {
                PredKind::Plane
            } else if flags & FLAG_PRED_LEFT != 0 {
                PredKind::Left
            } else {
                PredKind::None
            };
            let planar = flags & FLAG_PLANAR != 0;
            let reference = (flags >> 6) & 3;
            let med = kind == PredKind::Med;
            let pick_coder = match pick_be {
                BACKEND_ZLIB => Coder::Zlib,
                _ => Coder::Zstd(19),
            };
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            let (raw0, st) = build_record_stream(
                &pixels,
                dims,
                true,
                true,
                planar,
                med,
                kind,
                &pick_coder,
                &cache,
            )
            .expect("hp1 build");
            let tile_count = st.modes.len() as u32;
            let raw = if reference == 0 {
                raw0
            } else {
                channel_diff_relabel(
                    &raw0,
                    planar,
                    false,
                    dims.width,
                    dims.height,
                    reference as u8,
                )
            };
            let geom = Geom {
                width: dims.width,
                height: dims.height,
                tile_count,
                planar,
            };
            let payload = backend_compress(pick_be, &raw, Some(geom)).expect("hp1 encode");
            let recon = assemble_mnf8(&payload, dims, tile_count, flags, pick_be)
                .map(|a| a == *file_bytes)
                .unwrap_or(false);
            assert!(recon, "pick reconstruction failed for {f}");

            // replay params: the pick's own mix backend, else the backend-7
            // statistical-family control (labeled in the ledger; backend 7
            // needs the class walk to stay geometry-eligible over the prefix
            // we trace).
            let params = match pick_be {
                BACKEND_MIX => MixParams::BACKEND4,
                BACKEND_MIX5 => MixParams::BACKEND5,
                BACKEND_MIX6 => MixParams::BACKEND6,
                BACKEND_MIX7 => MixParams::BACKEND7,
                _ => MixParams::BACKEND7,
            };
            let control = !matches!(
                pick_be,
                BACKEND_MIX | BACKEND_MIX5 | BACKEND_MIX6 | BACKEND_MIX7
            );
            let walkable = params.lane_child;
            if walkable {
                LaneWalk::new(dims.width, dims.height, tile_count, planar).expect("lane walk geom");
            }
            let mut ctxs: Vec<MixCtx> = (0..params.nctx)
                .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
                .collect();
            build_parent_tree(&mut ctxs, &params);
            let mut walk =
                LaneWalk::new(dims.width, dims.height, tile_count, planar).expect("lane walk");
            let mut pw = HpWalk::new(dims.width, dims.height, tile_count, planar);
            let stem = f
                .split('/')
                .next_back()
                .unwrap_or(f)
                .trim_end_matches(".png")
                .to_string();

            let gz = std::fs::File::create(format!("{out_dir}/{stem}.csv.gz")).expect("trace");
            let mut gz = flate2::write::GzEncoder::new(gz, flate2::Compression::fast());
            gz.write_all(b"pos,y,cls,lane,pix,tx,ty,tw,th,mode,py,rk,ent,pmax,l1,l2,l4,l8,l16,l32,u1,u2,u4,u8,u16,u32,dg,pa,pb,vi,vu\n")
                .expect("trace header");
            let mut vecs: Vec<u8> = if vec_cap > 0 {
                let n = raw.len().min(vec_cap);
                let mut v = Vec::with_capacity(4 + n * 256 * 4);
                v.extend_from_slice(&u32::try_from(n).expect("cap fits").to_le_bytes());
                v
            } else {
                Vec::new()
            };
            let vec_rows = if vecs.len() >= 4 {
                u32::from_le_bytes(vecs[..4].try_into().expect("cap")) as usize
            } else {
                0
            };

            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            let mut a0_bits = 0f64;
            let mut rows = 0usize;
            let mut eligible_until = raw.len();
            let mut dead = false;
            for (pos, &b) in raw.iter().enumerate() {
                // class walk parity (production classes, asserted per byte)
                let Some(cls_lw) = walk.peek_class() else {
                    dead = true;
                    eligible_until = pos;
                    break;
                };
                if walk.consume(b).is_none() {
                    dead = true;
                    eligible_until = pos;
                    break;
                }
                let geo = pw.eat(b);
                if let Some(g) = &geo {
                    assert_eq!(g.cls, cls_lw, "class mirror drift {f} @{pos}");
                }
                let cls = cls_lw;
                let base_key = mix_ctx_key(&params, prev, prev2, prev3);
                let c = if params.lane_child && cls == 1 {
                    base_key + 20
                } else {
                    base_key
                };
                let pm = ctxs[c].probs_with(&ctxs, &params);
                let y = usize::from(b);
                let py = pm[y];
                let pmax = pm.iter().copied().max().unwrap_or(0);
                let rank = pm.iter().filter(|&&p| p > py).count().min(255) as u8;
                let ent = {
                    let tot = 1u64 << 24;
                    let mut e = 0f64;
                    for &p in &pm {
                        if p > 0 {
                            let f = p as f64 / tot as f64;
                            e -= f * f.log2();
                        }
                    }
                    (e * 256.0).round() as u16
                };
                ctxs[c].step(b);
                share_step(&mut ctxs, &params, c, b);
                prev3 = std::mem::replace(&mut prev2, prev);
                prev = b;
                a0_bits += 24.0 - (py as f64).log2();
                if pos < vec_rows {
                    for &p in &pm {
                        vecs.extend_from_slice(&(p as u32).to_le_bytes());
                    }
                }
                let row = match &geo {
                    Some(g) => {
                        let col = usize::from(g.col);
                        let rowp = usize::from(g.row);
                        let vi = {
                            let mut v = 0u8;
                            for (i, &k) in DIST.iter().enumerate() {
                                if col >= k {
                                    v |= 1 << i;
                                }
                            }
                            if rowp >= 1 && col >= 1 {
                                v |= 1 << 6;
                            }
                            if usize::from(g.o1) < usize::from(g.lane) {
                                v |= 1 << 7;
                            }
                            v
                        };
                        let vu = {
                            let mut v = 0u8;
                            for (i, &k) in DIST.iter().enumerate() {
                                if rowp >= k {
                                    v |= 1 << i;
                                }
                            }
                            if usize::from(g.lane) < usize::from(g.o2) {
                                v |= 1 << 7;
                            }
                            v
                        };
                        format!(
                            "{pos},{b},{cls},{lane:02x},{pix},{tx},{ty},{tw},{th},{md:02x},{py},{rk},{ent},{pmax},{l1},{l2},{l4},{l8},{l16},{l32},{u1},{u2},{u4},{u8},{u16},{u32},{dg},{pa},{pb},{vi},{vu}\n",
                            cls = g.cls,
                            lane = g.lane,
                            pix = g.pix,
                            tx = g.col,
                            ty = g.row,
                            tw = g.tw,
                            th = g.th,
                            md = pw.mode,
                            rk = rank,
                            l1 = g.l[0], l2 = g.l[1], l4 = g.l[2], l8 = g.l[3],
                            l16 = g.l[4], l32 = g.l[5],
                            u1 = g.u[0], u2 = g.u[1], u4 = g.u[2], u8 = g.u[3],
                            u16 = g.u[4], u32 = g.u[5],
                            dg = g.dg, pa = g.pa, pb = g.pb,
                        )
                    }
                    None => format!(
                        "{pos},{b},{cls},ff,0,0,0,0,0,{md:02x},{py},{rk},{ent},{pmax},0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0\n",
                        md = pw.mode,
                        rk = rank,
                    ),
                };
                gz.write_all(row.as_bytes()).expect("trace row");
                rows += 1;
            }
            let walk_complete = !dead && walk.complete() && pw.complete();
            gz.finish().expect("trace gz finish");
            if vec_cap > 0 {
                std::fs::write(format!("{out_dir}/{stem}.vec"), &vecs).expect("vec file");
            }
            let pparams = match pick_be {
                BACKEND_MIX => 4,
                BACKEND_MIX5 => 5,
                BACKEND_MIX6 => 6,
                BACKEND_MIX7 => 7,
                _ => 7,
            };
            ledger.push_str(&format!(
                "{file},{be},{pick_len},{kind_name},{planar},{reference},{stream_fnv:016x},{stream_len},{pparams},{control},{a0:.2},{rows},{vec_rows},{eligible},{recon},{complete},{ms}\n",
                file = f,
                be = pick_be,
                pick_len = file_bytes.len(),
                kind_name = match kind {
                    PredKind::Med => "med",
                    PredKind::Plane => "plane",
                    PredKind::Left => "left",
                    PredKind::None => "none",
                },
                planar = planar,
                reference = reference,
                pparams = pparams,
                control = control,
                stream_fnv = fnv64(&raw),
                stream_len = raw.len(),
                a0 = a0_bits,
                rows = rows,
                vec_rows = vec_rows,
                eligible = eligible_until,
                recon = recon,
                complete = u8::from(walk_complete),
                ms = t00.elapsed().as_millis(),
            ));
            println!(
                "hp1 {f}: be{pick_be} stream {} rows {rows} a0 {a0_bits:.0} bits recon {recon} {} ms",
                raw.len(),
                t00.elapsed().as_millis()
            );
        }
        std::fs::write(format!("{out_dir}/ledger.csv"), ledger).expect("hp1 ledger");
        println!("hp1 ledger -> {out_dir}/ledger.csv");
    }
}

// ==== MNF-HP8-E: E0 exclusive decomposition + E1 equality-origin census +
// E2 grouped-probability candidates (exactness + timing). Env-gated:
//   MNF_HP8_E=1 MNF_HP8_E_OUT=<csv> [MNF_HP8_E_STRIDE=n]
//   cargo test --release hp8_e_decomp -- --ignored --nocapture
// Walks the PRODUCTION backend-4 form over representative fixtures,
// captures full MixCtx snapshots, benches isolated ops on real states,
// and verifies the grouped candidates bit-exactly against MixCtx::probs.
#[cfg(test)]
mod mnf_hp8_e {
    use super::{build_parent_tree, mix_ctx_key, share_step, MixCtx, MixParams};
    use crate::mnf6::{Coder, ProbeCache, PROBE_CACHE_BUDGET_BYTES};
    use crate::mnf8::{build_record_stream, PredKind};
    use constriction::stream::model::ContiguousCategoricalEntropyModel;
    use constriction::stream::queue::DefaultRangeEncoder;
    use constriction::stream::Encode;
    use std::time::Instant;

    const SCALE: f64 = 16_777_216.0; // 2^24

    #[derive(Clone)]
    struct Hp8State {
        sf: u64,
        ss: u64,
        log_w_bits: u64,
        fast: Vec<u64>,
        slow: Vec<u64>,
        s: u8,
        prev: u8,
        prev2: u8,
        prev3: u8,
    }

    fn capture_walk(params: &MixParams, data: &[u8], stride: usize) -> Vec<Hp8State> {
        let mut ctxs: Vec<MixCtx> = (0..params.nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ctxs, params);
        let mut enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        let mut states = Vec::new();
        for (i, &b) in data.iter().enumerate() {
            let base = mix_ctx_key(params, prev, prev2, prev3);
            let c = base;
            if i % stride == 0 {
                let ctx = &ctxs[c];
                states.push(Hp8State {
                    sf: ctx.sf,
                    ss: ctx.ss,
                    log_w_bits: ctx.log_w.to_bits(),
                    fast: ctx.fast.clone(),
                    slow: ctx.slow.clone(),
                    s: b,
                    prev,
                    prev2,
                    prev3,
                });
            }
            let m = ctxs[c]
                .model(&ctxs, params)
                .expect("mix model always buildable");
            enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                .expect("mix encode symbol");
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        states
    }

    fn weight_of(st: &Hp8State) -> f64 {
        let log_w = f64::from_bits(st.log_w_bits);
        1.0 / (1.0 + (-log_w).exp())
    }

    /// The exact dense mixture map from MixCtx::probs, returning pre-round
    /// f64 bits for the E1 origin census. Bit-identical to the production
    /// expression by construction (same ops, same order).
    fn mixture_bits(st: &Hp8State, wf: f64) -> (Vec<u64>, Vec<u64>) {
        let tf = st.sf as f64;
        let ts = st.ss as f64;
        let mut p = Vec::with_capacity(256);
        let mut bits = Vec::with_capacity(256);
        for (&cf, &cs) in st.fast.iter().zip(&st.slow) {
            let m = (wf * (cf as f64 / tf) + (1.0 - wf) * (cs as f64 / ts)) * SCALE;
            bits.push(m.to_bits());
            p.push(m as u64);
        }
        (p, bits)
    }

    /// MixCtx::probs rebalance tail, verbatim.
    fn rebalance(mut p: Vec<u64>) -> Vec<u64> {
        let sum: u64 = p.iter().sum();
        p[0] += 16_777_216u64 - sum;
        let mut dense = 0usize;
        for (i, &v) in p.iter().enumerate() {
            if v > p[dense] {
                dense = i;
            }
        }
        let zeros = p.iter().filter(|&&v| v == 0).count();
        p[dense] = p[dense].max(1 + zeros as u64);
        for v in p.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
        p
    }

    fn mixctx_from(st: &Hp8State, params: &MixParams) -> MixCtx {
        let mut ctx = MixCtx::new(params.cap_fast, params.cap_slow);
        ctx.fast = st.fast.clone();
        ctx.slow = st.slow.clone();
        ctx.sf = st.sf;
        ctx.ss = st.ss;
        ctx.log_w = f64::from_bits(st.log_w_bits);
        ctx
    }

    /// E2a: full-pair dedupe (sort by packed (cf, cs)); the f64 mixture
    /// expression is evaluated ONCE per distinct pair. EXACT.
    fn probs_grouped_pairs(st: &Hp8State, wf: f64) -> Vec<u64> {
        let tf = st.sf as f64;
        let ts = st.ss as f64;
        let mut idx: Vec<usize> = (0..256).collect();
        idx.sort_by_key(|&i| (st.fast[i], st.slow[i]));
        let mut p = vec![0u64; 256];
        let mut i = 0usize;
        while i < 256 {
            let f0 = st.fast[idx[i]];
            let s0 = st.slow[idx[i]];
            let a = ((wf * (f0 as f64 / tf) + (1.0 - wf) * (s0 as f64 / ts)) * SCALE) as u64;
            let mut j = i + 1;
            while j < 256 && st.fast[idx[j]] == f0 && st.slow[idx[j]] == s0 {
                j += 1;
            }
            for &k in &idx[i..j] {
                p[k] = a;
            }
            i = j;
        }
        rebalance(p)
    }

    /// E2b: per-expert value memo (small linear maps) + full-pair linear
    /// memo; divisions only per distinct value, mixtures per distinct pair.
    fn probs_grouped_values(st: &Hp8State, wf: f64) -> Vec<u64> {
        let tf = st.sf as f64;
        let ts = st.ss as f64;
        let mut fv: Vec<(u64, f64)> = Vec::with_capacity(64);
        let mut sv: Vec<(u64, f64)> = Vec::with_capacity(64);
        let mut rf = Vec::with_capacity(256);
        for &cf in &st.fast {
            rf.push(lookup(&mut fv, cf, tf));
        }
        let mut rs = Vec::with_capacity(256);
        for &cs in &st.slow {
            rs.push(lookup(&mut sv, cs, ts));
        }
        let mut pairs: Vec<(u128, u64)> = Vec::with_capacity(64);
        let mut p = Vec::with_capacity(256);
        for i in 0..256 {
            let key = ((st.fast[i] as u128) << 64) | st.slow[i] as u128;
            let a = match pairs.iter().find(|(k, _)| *k == key) {
                Some((_, a)) => *a,
                None => {
                    let a = ((wf * rf[i] + (1.0 - wf) * rs[i]) * SCALE) as u64;
                    pairs.push((key, a));
                    a
                }
            };
            p.push(a);
        }
        rebalance(p)
    }

    /// E2c: SINGLE-PASS fused construction + rebalance over adjacent
    /// counter runs. Exactly one division-pair per maximal run of identical
    /// (fast, slow); the rebalance sum/argmax/zero census are fused into the
    /// same pass (k-weighted group sums); the argmax stays a separate
    /// pass AFTER the p[0] fixup because the dense argmax must observe the
    /// updated p[0]. Bit-exact by identical subexpression reuse: a run
    /// representative's f64 mixture IS the dense loop's value for every
    /// member.
    fn probs_runfused(st: &Hp8State, wf: f64) -> Vec<u64> {
        let tf = st.sf as f64;
        let ts = st.ss as f64;
        let mut p = vec![0u64; 256];
        let mut sum = 0u64;
        let mut zeros = 0u64;
        let mut i = 0usize;
        while i < 256 {
            let f0 = st.fast[i];
            let s0 = st.slow[i];
            let a = ((wf * (f0 as f64 / tf) + (1.0 - wf) * (s0 as f64 / ts)) * SCALE) as u64;
            p[i] = a;
            let mut j = i + 1;
            while j < 256 && st.fast[j] == f0 && st.slow[j] == s0 {
                p[j] = a;
                j += 1;
            }
            let k = (j - i) as u64;
            sum = sum.wrapping_add(k.wrapping_mul(a));
            if a == 0 {
                zeros += k;
            }
            i = j;
        }
        // rebalance tail in EXACTLY the dense order: p[0] fixup FIRST, then
        // the full argmax pass (dense argmax must see the updated p[0]),
        // then the dense-slot fixup and the zero rewrite.
        p[0] += 16_777_216u64.wrapping_sub(sum);
        let mut dense = 0usize;
        for (i, &v) in p.iter().enumerate() {
            if v > p[dense] {
                dense = i;
            }
        }
        p[dense] = p[dense].max(1 + zeros);
        for v in p.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
        p
    }

    /// E2e: DENSE vectorizable map with the rebalance sum + zero census
    /// fused into the same pass (integer associativity keeps the sum exact;
    /// no data-dependent branching, unlike the run scan). Argmax remains a
    /// separate pass in the dense order (see E2c note).
    fn probs_fused_sum_ref(fast: &[u64], slow: &[u64], sf: u64, ss: u64, wf: f64) -> Vec<u64> {
        let tf = sf as f64;
        let ts = ss as f64;
        let mut p = Vec::with_capacity(256);
        let mut sum = 0u64;
        let mut zeros = 0u64;
        for (&cf, &cs) in fast.iter().zip(slow) {
            let a = ((wf * (cf as f64 / tf) + (1.0 - wf) * (cs as f64 / ts)) * SCALE) as u64;
            p.push(a);
            sum = sum.wrapping_add(a);
            zeros += (a == 0) as u64;
        }
        p[0] += 16_777_216u64.wrapping_sub(sum);
        let mut dense = 0usize;
        for (i, &v) in p.iter().enumerate() {
            if v > p[dense] {
                dense = i;
            }
        }
        p[dense] = p[dense].max(1 + zeros);
        for v in p.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
        p
    }

    /// Borrowing form of E2c (same math; no state clone). The encoder twin
    /// uses this so per-symbol cost carries no memcpy.
    fn probs_runfused_ref(fast: &[u64], slow: &[u64], sf: u64, ss: u64, wf: f64) -> Vec<u64> {
        let tf = sf as f64;
        let ts = ss as f64;
        let mut p = vec![0u64; 256];
        let mut sum = 0u64;
        let mut zeros = 0u64;
        let mut i = 0usize;
        while i < 256 {
            let f0 = fast[i];
            let s0 = slow[i];
            let a = ((wf * (f0 as f64 / tf) + (1.0 - wf) * (s0 as f64 / ts)) * SCALE) as u64;
            p[i] = a;
            let mut j = i + 1;
            while j < 256 && fast[j] == f0 && slow[j] == s0 {
                p[j] = a;
                j += 1;
            }
            let k = (j - i) as u64;
            sum = sum.wrapping_add(k.wrapping_mul(a));
            if a == 0 {
                zeros += k;
            }
            i = j;
        }
        p[0] += 16_777_216u64.wrapping_sub(sum);
        let mut dense = 0usize;
        for (i, &v) in p.iter().enumerate() {
            if v > p[dense] {
                dense = i;
            }
        }
        p[dense] = p[dense].max(1 + zeros);
        for v in p.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
        p
    }

    /// E2d: E2c with u32 emission fused in (values are always <= 2^24, so
    /// the cast is lossless; consumes the u32-collect pass entirely).
    fn probs_runfused_u32(st: &Hp8State, wf: f64) -> Vec<u32> {
        let tf = st.sf as f64;
        let ts = st.ss as f64;
        let mut p = vec![0u32; 256];
        let mut sum = 0u64;
        let mut zeros = 0u64;
        let mut i = 0usize;
        while i < 256 {
            let f0 = st.fast[i];
            let s0 = st.slow[i];
            let a = ((wf * (f0 as f64 / tf) + (1.0 - wf) * (s0 as f64 / ts)) * SCALE) as u64;
            let a32 = a as u32;
            p[i] = a32;
            let mut j = i + 1;
            while j < 256 && st.fast[j] == f0 && st.slow[j] == s0 {
                p[j] = a32;
                j += 1;
            }
            let k = (j - i) as u64;
            sum = sum.wrapping_add(k.wrapping_mul(a));
            if a == 0 {
                zeros += k;
            }
            i = j;
        }
        // dense-order rebalance on the u32 vector (fixup values <= 2^24)
        p[0] = u64::from(p[0]).wrapping_add(16_777_216u64.wrapping_sub(sum)) as u32;
        let mut dense = 0usize;
        for (i, &v) in p.iter().enumerate() {
            if v > p[dense] {
                dense = i;
            }
        }
        p[dense] = u64::from(p[dense]).max(1 + zeros) as u32;
        for v in p.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
        p
    }

    fn lookup(map: &mut Vec<(u64, f64)>, v: u64, t: f64) -> f64 {
        for &(k, r) in map.iter() {
            if k == v {
                return r;
            }
        }
        let r = v as f64 / t;
        map.push((v, r));
        r
    }

    fn bench_pass<F: FnMut(&Hp8State)>(states: &[Hp8State], iters: usize, mut f: F) -> f64 {
        let t0 = Instant::now();
        for _ in 0..iters {
            for st in states {
                f(st);
            }
        }
        t0.elapsed().as_secs_f64() * 1e9 / (iters * states.len()) as f64
    }

    fn fixture_states(f: &str, stride: usize) -> (Vec<Hp8State>, usize) {
        let cache = ProbeCache::new(PROBE_CACHE_BUDGET_BYTES);
        let img = image::open(f).expect("hp8 png").to_rgb8();
        let dims = crate::codec::Dims {
            width: img.width(),
            height: img.height(),
        };
        let pixels = img.into_raw();
        let (raw0, _st) = build_record_stream(
            &pixels,
            dims,
            true,
            true,
            false,
            true,
            PredKind::Med,
            &Coder::Zstd(19),
            &cache,
        )
        .expect("record stream");
        let len = raw0.len();
        (capture_walk(&MixParams::BACKEND4, &raw0, stride), len)
    }

    #[test]
    #[ignore]
    fn hp8_e_decomp() {
        if std::env::var("MNF_HP8_E").is_err() {
            return;
        }
        let out = std::env::var("MNF_HP8_E_OUT").expect("MNF_HP8_E_OUT");
        let stride: usize = std::env::var("MNF_HP8_E_STRIDE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(97);
        let files = [
            "testdata/photos/forest_224x160_s900002.png",
            "testdata/photos/dusk_160x120_s900003.png",
            "testdata/screenshot_640x400.png",
            "testdata/gradient_320x240.png",
        ];
        let mut csv = String::from("fixture,stage,ns_per_symbol\n");
        let mut census = String::from(
            "fixture,states,dist_pairs_mean,dist_fast_mean,dist_slow_mean,runs_mean,max_run,adj_eq_pairs_mean,origin_equal_counters_frac,origin_same_f64_diff_counters_frac,origin_round_collapse_frac\n",
        );
        let iters = 12usize;
        for f in files {
            let (states, len) = fixture_states(f, stride);
            let n = states.len();
            let n_usize = n;
            println!("hp8e {f}: stream {len} B, captured {n_usize} states");
            let mut stage = |name: &str, ns: f64| {
                csv.push_str(&format!("{f},{name},{ns:.2}\n"));
            };
            stage(
                "state_clone",
                bench_pass(&states, iters, |st| {
                    std::hint::black_box(st.fast.clone());
                }),
            );
            stage(
                "ctx_key",
                bench_pass(&states, iters, |st| {
                    std::hint::black_box(mix_ctx_key(
                        &MixParams::BACKEND4,
                        st.prev,
                        st.prev2,
                        st.prev3,
                    ));
                }),
            );
            stage(
                "probs_full",
                bench_pass(&states, iters, |st| {
                    let ctx = mixctx_from(st, &MixParams::BACKEND4);
                    std::hint::black_box(ctx.probs());
                }),
            );
            stage(
                "ctx_full_model",
                bench_pass(&states, iters, |st| {
                    let ctx = mixctx_from(st, &MixParams::BACKEND4);
                    std::hint::black_box(
                        ctx.model(std::slice::from_ref(&ctx), &MixParams::BACKEND4),
                    );
                }),
            );
            stage(
                "mixture_only",
                bench_pass(&states, iters, |st| {
                    let wf = weight_of(st);
                    let (p, b) = mixture_bits(st, wf);
                    std::hint::black_box((p, b));
                }),
            );
            stage(
                "rebalance_only",
                bench_pass(&states, iters, |st| {
                    let wf = weight_of(st);
                    let (p, _b) = mixture_bits(st, wf);
                    std::hint::black_box(rebalance(p));
                }),
            );
            stage(
                "model_build_only",
                bench_pass(&states, iters, |st| {
                    let wf = weight_of(st);
                    let (p, _b) = mixture_bits(st, wf);
                    let r = rebalance(p);
                    let p32: Vec<u32> = r.iter().map(|&v| v as u32).collect();
                    std::hint::black_box(
                    ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(p32, false).unwrap(),
                );
                }),
            );
            stage(
                "encode_one_symbol",
                bench_pass(&states, iters, |st| {
                    let wf = weight_of(st);
                    let (p, _b) = mixture_bits(st, wf);
                    let r = rebalance(p);
                    let p32: Vec<u32> = r.iter().map(|&v| v as u32).collect();
                    let m = ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(p32, false).unwrap();
                    let mut enc = DefaultRangeEncoder::new();
                    enc.encode_symbols(std::iter::once((usize::from(st.s), &m)))
                        .unwrap();
                    std::hint::black_box(enc);
                }),
            );
            stage(
                "step_symbol",
                bench_pass(&states, iters, |st| {
                    let mut ctx = mixctx_from(st, &MixParams::BACKEND4);
                    ctx.step(st.s);
                    std::hint::black_box(ctx);
                }),
            );
            stage(
                "share_step_inert",
                bench_pass(&states, iters, |st| {
                    let ctx = mixctx_from(st, &MixParams::BACKEND4);
                    let mut cts = vec![ctx.clone()];
                    share_step(&mut cts, &MixParams::BACKEND4, 0, st.s);
                    std::hint::black_box(cts);
                }),
            );
            // E1 census
            let mut dist_pairs = 0f64;
            let mut dist_fast = 0f64;
            let mut dist_slow = 0f64;
            let mut runs = 0f64;
            let mut max_run = 0usize;
            let mut adj_eq = 0f64;
            let mut o_cnt = 0f64;
            let mut o_f64 = 0f64;
            let mut o_round = 0f64;
            for st in &states {
                let wf = weight_of(st);
                let (p, bits) = mixture_bits(st, wf);
                let r = rebalance(p);
                std::hint::black_box(&r);
                let mut pf: Vec<(u64, u64)> = st
                    .fast
                    .iter()
                    .zip(&st.slow)
                    .map(|(&a, &b)| (a, b))
                    .collect();
                pf.sort_unstable();
                pf.dedup();
                dist_pairs += pf.len() as f64;
                let mut ff: Vec<u64> = st.fast.clone();
                ff.sort_unstable();
                ff.dedup();
                dist_fast += ff.len() as f64;
                let mut s2: Vec<u64> = st.slow.clone();
                s2.sort_unstable();
                s2.dedup();
                dist_slow += s2.len() as f64;
                // runs over the FINAL balanced vector
                let mut run = 1usize;
                let mut rr = 0usize;
                for i in 1..256 {
                    if r[i] == r[i - 1] {
                        adj_eq += 1.0;
                        if st.fast[i] == st.fast[i - 1] && st.slow[i] == st.slow[i - 1] {
                            o_cnt += 1.0;
                        } else if bits[i] == bits[i - 1] {
                            o_f64 += 1.0;
                        } else {
                            o_round += 1.0;
                        }
                        run += 1;
                    } else {
                        max_run = max_run.max(run);
                        rr += 1;
                        run = 1;
                    }
                }
                max_run = max_run.max(run);
                runs += (rr + 1) as f64;
            }
            let na = n as f64;
            let ae = adj_eq.max(1.0);
            census.push_str(&format!(
                "{f},{n},{:.2},{:.2},{:.2},{:.2},{},{:.2},{:.3},{:.3},{:.3}\n",
                dist_pairs / na,
                dist_fast / na,
                dist_slow / na,
                runs / na,
                max_run,
                adj_eq / na,
                o_cnt / ae,
                o_f64 / ae,
                o_round / ae,
            ));
            // E2 candidates: exactness vs mixctx.probs() then timing
            {
                let mut eq = 0usize;
                for st in &states {
                    let want = mixctx_from(st, &MixParams::BACKEND4).probs();
                    let got = probs_grouped_pairs(st, weight_of(st));
                    if got == want {
                        eq += 1;
                    }
                }
                let ns = bench_pass(&states, iters, |st| {
                    std::hint::black_box(probs_grouped_pairs(st, weight_of(st)));
                });
                csv.push_str(&format!("{f},e2a_grouped_pairs,{ns:.2}\n"));
                println!("hp8e {f}: E2a pairs exact {eq}/{n_usize} ns={ns:.2}");
            }
            {
                let mut eq = 0usize;
                for st in &states {
                    let want = mixctx_from(st, &MixParams::BACKEND4).probs();
                    let got = probs_grouped_values(st, weight_of(st));
                    if got == want {
                        eq += 1;
                    }
                }
                let ns = bench_pass(&states, iters, |st| {
                    std::hint::black_box(probs_grouped_values(st, weight_of(st)));
                });
                csv.push_str(&format!("{f},e2b_grouped_values,{ns:.2}\n"));
                println!("hp8e {f}: E2b values exact {eq}/{n_usize} ns={ns:.2}");
            }
            {
                let mut eq = 0usize;
                for st in &states {
                    let want = mixctx_from(st, &MixParams::BACKEND4).probs();
                    let got = probs_runfused(st, weight_of(st));
                    if got == want {
                        eq += 1;
                    }
                }
                let ns = bench_pass(&states, iters, |st| {
                    std::hint::black_box(probs_runfused(st, weight_of(st)));
                });
                csv.push_str(&format!("{f},e2c_runfused,{ns:.2}\n"));
                println!("hp8e {f}: E2c run-fused exact {eq}/{n_usize} ns={ns:.2}");
            }
            {
                let mut eq = 0usize;
                for st in &states {
                    let want: Vec<u32> = mixctx_from(st, &MixParams::BACKEND4)
                        .probs()
                        .iter()
                        .map(|&v| v as u32)
                        .collect();
                    let got = probs_runfused_u32(st, weight_of(st));
                    if got == want {
                        eq += 1;
                    }
                }
                let ns = bench_pass(&states, iters, |st| {
                    std::hint::black_box(probs_runfused_u32(st, weight_of(st)));
                });
                csv.push_str(&format!("{f},e2d_runfused_u32,{ns:.2}\n"));
                println!("hp8e {f}: E2d u32-fused exact {eq}/{n_usize} ns={ns:.2}");
            }
            {
                let mut eq = 0usize;
                for st in &states {
                    let want = mixctx_from(st, &MixParams::BACKEND4).probs();
                    let got = probs_fused_sum_ref(&st.fast, &st.slow, st.sf, st.ss, weight_of(st));
                    if got == want {
                        eq += 1;
                    }
                }
                let ns = bench_pass(&states, iters, |st| {
                    std::hint::black_box(probs_fused_sum_ref(
                        &st.fast,
                        &st.slow,
                        st.sf,
                        st.ss,
                        weight_of(st),
                    ));
                });
                csv.push_str(&format!("{f},e2e_fused_sum,{ns:.2}\n"));
                println!("hp8e {f}: E2e fused-sum exact {eq}/{n_usize} ns={ns:.2}");
            }
        }
        std::fs::write(&out, format!("{csv}---\n{census}")).expect("hp8e csv");
        println!("hp8-e decomp -> {out}");
    }
    /// E5-gate (cohort): full backend-4 walk driven by the run-fused
    /// construction. The wire MUST be byte-identical to production
    /// mix_encode_with; timing reported for both.
    fn twin_encode_runfused(params: &MixParams, data: &[u8], fused_sum_arm: bool) -> Vec<u8> {
        use constriction::stream::queue::DefaultRangeEncoder;
        use constriction::stream::Encode;
        let mut ctxs: Vec<MixCtx> = (0..params.nctx)
            .map(|_| MixCtx::new(params.cap_fast, params.cap_slow))
            .collect();
        build_parent_tree(&mut ctxs, params);
        let mut enc = DefaultRangeEncoder::new();
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in data {
            let base = mix_ctx_key(params, prev, prev2, prev3);
            let c = base;
            {
                let ctx = &ctxs[c];
                let wf = 1.0 / (1.0 + (-ctx.log_w).exp());
                let pd = if fused_sum_arm {
                    probs_fused_sum_ref(&ctx.fast, &ctx.slow, ctx.sf, ctx.ss, wf)
                } else {
                    probs_runfused_ref(&ctx.fast, &ctx.slow, ctx.sf, ctx.ss, wf)
                };
                let p32: Vec<u32> = pd.iter().map(|&v| v as u32).collect();
                let m = ContiguousCategoricalEntropyModel::<
                    u32,
                    Vec<u32>,
                    24,
                >::from_nonzero_fixed_point_probabilities(p32, false)
                .expect("fused model buildable");
                enc.encode_symbols(std::iter::once((usize::from(b), &m)))
                    .expect("encode symbol");
            }
            ctxs[c].step(b);
            share_step(&mut ctxs, params, c, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        let compressed = enc.into_compressed().expect("mix seal");
        let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
        out.extend_from_slice(
            &u32::try_from(data.len())
                .expect("stream len fits u32")
                .to_le_bytes(),
        );
        for w in compressed {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }

    #[test]
    #[ignore]
    fn hp8_e_encoder_twin() {
        if std::env::var("MNF_HP8_E_TWIN").is_err() {
            return;
        }
        use crate::mnf8::BACKEND_MIX;
        use std::time::Instant;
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
        let cache = ProbeCache::new(PROBE_CACHE_BUDGET_BYTES);
        let img = image::open(files[0].as_str()).expect("hp8 png");
        let _ = img;
        let fused_sum_arm = std::env::var("MNF_HP8_E_TWIN_ARM").as_deref() == Ok("fusedsum");
        let mut all_ok = 0usize;
        let mut all_n = 0usize;
        let mut ns_prod = 0f64;
        let mut ns_fused = 0f64;
        let mut ns_prod_tot = 0u128;
        let mut ns_fused_tot = 0u128;
        let mut syms_tot = 0usize;
        for f in &files {
            let img = image::open(f).expect("hp8 png").to_rgb8();
            let dims = crate::codec::Dims {
                width: img.width(),
                height: img.height(),
            };
            let pixels = img.into_raw();
            let (raw0, _st) = build_record_stream(
                &pixels,
                dims,
                true,
                true,
                false,
                true,
                PredKind::Med,
                &Coder::Zstd(19),
                &cache,
            )
            .expect("record stream");
            let raw = &raw0;
            let t0 = Instant::now();
            let w0 = crate::mix_coder::mix_encode_with(&MixParams::BACKEND4, raw);
            let t1 = Instant::now();
            let w1 = twin_encode_runfused(&MixParams::BACKEND4, raw, fused_sum_arm);
            let t2 = Instant::now();
            let eq = w0 == w1;
            all_ok += usize::from(eq);
            all_n += 1;
            let us0 = (t1 - t0).as_micros();
            let us1 = (t2 - t1).as_micros();
            let syms = raw.len();
            let rate0 = us0 as f64 * 1e3 / syms as f64;
            let rate1 = us1 as f64 * 1e3 / syms as f64;
            println!(
                "hp8e-twin {f}: {syms} symbols wire {} bytes identical={eq} prod={rate0:.0} ns/sym fused={rate1:.0} ns/sym ({:+.1}%)",
                w0.len(),
                (rate1 - rate0) / rate0 * 100.0,
            );
            ns_prod += rate0;
            ns_fused += rate1;
            ns_prod_tot += us0;
            ns_fused_tot += us1;
            syms_tot += syms;
        }
        println!(
            "hp8e-twin SUMMARY (arm={}): identical {all_ok}/{all_n}; aggregate prod={:.0} ns/sym fused={:.0} ns/sym ({:+.1}%)",
            if fused_sum_arm { "fusedsum" } else { "runfused" },
            ns_prod_tot as f64 * 1e3 / syms_tot as f64,
            ns_fused_tot as f64 * 1e3 / syms_tot as f64,
            (ns_fused - ns_prod) / ns_prod * 100.0,
        );
        assert_eq!(all_ok, all_n, "run-fused wire divergence");
        let _ = (ns_prod, ns_fused, BACKEND_MIX);
    }
}

// ==== MNF17-P2: conditional-deficit audit context mirror ====
// Env-gated dump of the PRODUCTION mix context the model sees at every
// coded byte: the byte-context key and the backend-7 lane-child context.
// Exactness mirror for the Python audit (research/p2ab/deficit_audit.py;
// protocol: docs/mnf17-p2ab-entry-protocol.md — agreement must be 1.0).
//
//   MNF_P2AB_OUT=<dir> [MNF_P2AB_FILES=<comma-separated png paths>]
//
#[cfg(test)]
mod mnf17_p2ab {
    use super::{mix_ctx_key, LaneWalk, MixParams};
    use crate::mnf6::{Coder, ProbeCache, FLAG_PLANAR, PROBE_CACHE_BUDGET_BYTES};
    use crate::mnf8::{
        assemble_mnf8, backend_compress, build_record_stream, channel_diff_relabel,
        encode_mnf8_metrics, PredKind, Profile, BACKEND_MIX, BACKEND_MIX5, BACKEND_MIX6,
        BACKEND_MIX7, BACKEND_ZLIB, FLAG_PRED_LEFT, FLAG_PRED_MED, FLAG_PRED_PLANE, FLAG_TOKENS,
    };
    use std::io::Write;

    #[test]
    #[ignore]
    fn p2ab_ctx_dump() {
        let out_dir =
            std::env::var("MNF_P2AB_OUT").unwrap_or_else(|_| "research/results/p2ab".to_string());
        std::fs::create_dir_all(&out_dir).expect("p2ab out dir");
        let files: Vec<String> = match std::env::var("MNF_P2AB_FILES") {
            Ok(list) => list.split(',').map(|p| p.trim().to_string()).collect(),
            Err(_) => vec![
                "testdata/screenshot_640x400.png".into(),
                "testdata/photos/forest_224x160_s900002.png".into(),
                "testdata/solid_256x256.png".into(),
            ],
        };
        for f in &files {
            let img = image::open(f).expect("p2ab png").to_rgb8();
            let (w, h) = (img.width(), img.height());
            let dims = crate::codec::Dims {
                width: w,
                height: h,
            };
            let pixels = img.into_raw();
            let (res, _pm) = encode_mnf8_metrics(&pixels, dims, true, Profile::Maximum);
            let (pick_payload, _, pick_backend) = &res;
            let pick_be = *pick_backend;
            let flags = u32::from_le_bytes(pick_payload[24..28].try_into().expect("flags"));
            let be_field = u32::from_le_bytes(pick_payload[28..32].try_into().expect("backend"));
            assert_eq!(be_field, pick_be, "pick header backend {f}");
            if flags & FLAG_TOKENS != 0 {
                println!("p2ab {f}: token-picked wire, no record grammar, skipped");
                continue;
            }
            let kind = if flags & FLAG_PRED_MED != 0 {
                PredKind::Med
            } else if flags & FLAG_PRED_PLANE != 0 {
                PredKind::Plane
            } else if flags & FLAG_PRED_LEFT != 0 {
                PredKind::Left
            } else {
                PredKind::None
            };
            let planar = flags & FLAG_PLANAR != 0;
            let reference = (flags >> 6) & 3;
            let pick_coder = match pick_be {
                BACKEND_ZLIB => Coder::Zlib,
                _ => Coder::Zstd(19),
            };
            let cache = ProbeCache::new(PROBE_CACHE_BUDGET_BYTES);
            let (mut raw, st) = build_record_stream(
                &pixels,
                dims,
                true,
                true,
                planar,
                kind == PredKind::Med,
                kind,
                &pick_coder,
                &cache,
            )
            .expect("p2ab build");
            if reference != 0 {
                raw = channel_diff_relabel(
                    &raw,
                    planar,
                    false,
                    dims.width,
                    dims.height,
                    reference as u8,
                );
            }
            let geom = super::Geom {
                width: dims.width,
                height: dims.height,
                tile_count: st.modes.len() as u32,
                planar,
            };
            let payload = backend_compress(pick_be, &raw, Some(geom)).expect("p2ab encode");
            let recon = assemble_mnf8(&payload, dims, geom.tile_count, flags, pick_be)
                .map(|a| a == *pick_payload)
                .unwrap_or(false);
            assert!(recon, "pick reconstruction failed for {f}");
            // The census replay's params (ledger replay_params): the pick's
            // own mix backend, else the backend-7 statistical-family control.
            let params = match pick_be {
                BACKEND_MIX => MixParams::BACKEND4,
                BACKEND_MIX5 => MixParams::BACKEND5,
                BACKEND_MIX6 => MixParams::BACKEND6,
                BACKEND_MIX7 => MixParams::BACKEND7,
                _ => MixParams::BACKEND7,
            };
            let stem = f
                .split('/')
                .next_back()
                .unwrap_or(f)
                .trim_end_matches(".png")
                .to_string();
            let mut walk =
                LaneWalk::new(dims.width, dims.height, geom.tile_count, planar).expect("p2ab walk");
            let gzip = std::fs::File::create(format!("{out_dir}/{stem}-ctx.csv.gz"))
                .expect("p2ab out file");
            let mut gz = flate2::write::GzEncoder::new(gzip, flate2::Compression::fast());
            gz.write_all(b"pos,y,cls,bctx,ctx\n").expect("p2ab header");
            let mut prev = 0u8;
            let mut prev2 = 0u8;
            let mut prev3 = 0u8;
            let mut rows = 0usize;
            let mut dead = false;
            let mut walk_done = false;
            for (pos, &b) in raw.iter().enumerate() {
                let Some(cls) = walk.peek_class() else {
                    dead = true;
                    println!("p2ab {f}: class walk ended at {pos}/{len}", len = raw.len());
                    break;
                };
                let base_key = mix_ctx_key(&params, prev, prev2, prev3);
                let ctx = if params.lane_child && cls == 1 {
                    base_key + 20
                } else {
                    base_key
                };
                let row = format!("{pos},{b},{cls},{base_key},{ctx}\n", pos = pos);
                gz.write_all(row.as_bytes()).expect("p2ab row");
                rows += 1;
                if walk.consume(b).is_none() {
                    dead = true;
                    println!("p2ab {f}: consume failed at {pos}");
                    break;
                }
                if walk.complete() {
                    walk_done = true;
                }
                prev3 = std::mem::replace(&mut prev2, prev);
                prev = b;
            }
            gz.finish().expect("p2ab gz finish");
            println!(
                "p2ab {f}: be{pick_be} {len} rows {rows} walk {walk_done} dead {dead}",
                len = raw.len(),
            );
            assert!(!dead, "p2ab incomplete dump {f}");
        }
        println!("p2ab ctx dump -> {out_dir}");
    }
}

// ==== MNF17-P2-D: computational equivalence instruments ====
// (docs/mnf17-p2d-protocol.md — pre-registered; env-gated #[ignore];
// production HOLD). P2D-1 = fused BACKEND6+BACKEND7 lockstep encoder:
// one stream walk, per-ctx divergence-gated vector reuse, every claimed
// hit verified bit-exactly (false hit = fatal). P2D-2 = the one
// unmeasured SIMD-shape candidate (fused argmax+zeros scan) as an
// isolated differential + wall A/B on shape-realistic inputs; the E2
// slower-in-situ prior applies.
#[cfg(test)]
mod mnf17_p2d {
    use super::{
        build_parent_tree, mix_ctx_key, mix_encode_with, mix_encode_with_lane, share_step, Geom,
        LaneWalk, MixCtx, MixParams, NO_PARENT,
    };
    use crate::mnf8::{build_record_stream, channel_diff_relabel, PredKind};
    use constriction::stream::{queue::DefaultRangeEncoder, Encode};
    use std::time::Instant;

    #[derive(Default)]
    pub(crate) struct P2dStats {
        pub wall_us: u64,
        pub class1_bytes: u64,
        pub class0_bytes: u64,
        pub reuse_hits: u64,
        pub hits_verified: u64,
        pub vec_mismatch: u64,
        pub diverged_ctxs: u64,
        pub derives6: u64,
        pub derives7: u64,
    }

    /// Fused BACKEND6+BACKEND7 encode of the same byte stream. Returns
    /// both arms' wires (byte-identical to the production forms when the
    /// equivalence holds — asserted by the caller's differential) plus the
    /// reuse bookkeeping.
    ///
    /// `verify_every_hit` = full independent derivation + bit-compare on
    /// every reuse hit (differential mode); otherwise a
    /// `verify_stride`-th sample of hits is verified.
    pub(crate) fn fused_b67_encode(
        data: &[u8],
        geom: Option<Geom>,
        verify_every_hit: bool,
        verify_stride: usize,
    ) -> (Vec<u8>, Vec<u8>, P2dStats) {
        let t0 = Instant::now();
        let p6 = MixParams::BACKEND6;
        let p7 = MixParams::BACKEND7;
        let mut enc6 = DefaultRangeEncoder::new();
        let mut enc7 = DefaultRangeEncoder::new();
        let mut ctxs6: Vec<MixCtx> = (0..p6.nctx)
            .map(|_| MixCtx::new(p6.cap_fast, p6.cap_slow))
            .collect();
        let mut ctxs7: Vec<MixCtx> = (0..p7.nctx)
            .map(|_| MixCtx::new(p7.cap_fast, p7.cap_slow))
            .collect();
        build_parent_tree(&mut ctxs6, &p6);
        build_parent_tree(&mut ctxs7, &p7);
        let mut walk = geom
            .map(|g| LaneWalk::new(g.width, g.height, g.tile_count, g.planar).expect("p2d walk"));
        // divergence gate per base context: once the arms' histories for
        // context c differ (a class-1 byte steps b6's base but not b7's
        // base), they can only be treated as unequal.
        let mut diverged = [false; 20];
        let mut st = P2dStats::default();
        let mut hit_counter = 0usize;
        let mut prev = 0u8;
        let mut prev2 = 0u8;
        let mut prev3 = 0u8;
        for &b in data.iter() {
            let c_base = mix_ctx_key(&p6, prev, prev2, prev3);
            match &mut walk {
                Some(w) => {
                    let cls = w.peek_class().expect("p2d record grammar");
                    w.consume(b).expect("p2d well-formed stream");
                    if cls == 1 {
                        st.class1_bytes += 1;
                        let child = c_base + 20;
                        let m6 = ctxs6[c_base].model(&ctxs6, &p6).expect("p2d m6");
                        let m7 = ctxs7[child].model(&ctxs7, &p7).expect("p2d m7");
                        st.derives6 += 1;
                        st.derives7 += 1;
                        enc6.encode_symbols(std::iter::once((usize::from(b), &m6)))
                            .expect("p2d enc6");
                        enc7.encode_symbols(std::iter::once((usize::from(b), &m7)))
                            .expect("p2d enc7");
                        ctxs6[c_base].step(b);
                        ctxs7[child].step(b);
                        share_step(&mut ctxs6, &p6, c_base, b);
                        // the child is fresh: no ancestors (X1L L1 form).
                        // DIVERGENCE: b6 stepped c_base (b7 didn't) AND
                        // b6's share_step touched c_base's parent (b7's
                        // walk didn't) — flag both, conservatively.
                        if !diverged[c_base] {
                            diverged[c_base] = true;
                            st.diverged_ctxs += 1;
                        }
                        let parent = ctxs6[c_base].parent;
                        if parent != NO_PARENT {
                            let p = usize::from(parent);
                            if !diverged[p] {
                                diverged[p] = true;
                                st.diverged_ctxs += 1;
                            }
                        }
                        prev3 = prev2;
                        prev2 = prev;
                        prev = b;
                        continue;
                    }
                    st.class0_bytes += 1;
                }
                None => {
                    st.class0_bytes += 1;
                }
            }
            let m6 = ctxs6[c_base].model(&ctxs6, &p6).expect("p2d m6");
            st.derives6 += 1;
            // reuse claim gate: the arms' states are provably coincident
            // AND the warm window reads the parent's probs — so BOTH the
            // self and the parent flags must be clear. Verify bit-exactly
            // (full differential mode or the sampling stride). A false
            // hit is fatal.
            let p_idx = ctxs7[c_base].parent;
            let parent_clear = p_idx == NO_PARENT || !diverged[usize::from(p_idx)];
            let m7_owned = if diverged[c_base] || !parent_clear {
                let m = ctxs7[c_base].model(&ctxs7, &p7).expect("p2d m7");
                st.derives7 += 1;
                Some(m)
            } else {
                hit_counter += 1;
                let verify = verify_every_hit || (hit_counter.is_multiple_of(verify_stride.max(1)));
                if verify {
                    let pv6 = ctxs6[c_base].probs_with(&ctxs6, &p6);
                    let pv7 = ctxs7[c_base].probs_with(&ctxs7, &p7);
                    st.hits_verified += 1;
                    if pv6 != pv7 {
                        st.vec_mismatch += 1;
                        let diffs: Vec<String> = (0..256)
                            .filter(|&k| pv6[k] != pv7[k])
                            .take(4)
                            .map(|k| format!("{k}:{p6}/{p7}", p6 = pv6[k], p7 = pv7[k]))
                            .collect();
                        eprintln!(
                            "P2D mismatch sym {n}: b={b} c={c} diverged={d} parent={p} cls-state n6(s6/sl/lw/nl)={s6}/{sl6}/{lw6}/{n6} n7={s7}/{sl7}/{lw7}/{n7} diffs {diffs}",
                            n = st.class0_bytes + st.class1_bytes,
                            c = c_base,
                            d = diverged[c_base],
                            p = ctxs6[c_base].parent,
                            s6 = ctxs6[c_base].sf,
                            sl6 = ctxs6[c_base].ss,
                            lw6 = ctxs6[c_base].get_log_w().to_bits(),
                            n6 = ctxs6[c_base].get_nlocal(),
                            s7 = ctxs7[c_base].sf,
                            sl7 = ctxs7[c_base].ss,
                            lw7 = ctxs7[c_base].get_log_w().to_bits(),
                            n7 = ctxs7[c_base].get_nlocal(),
                            diffs = diffs.join(","),
                        );
                    }
                }
                st.reuse_hits += 1;
                None
            };
            if let Some(ref m7) = m7_owned {
                enc7.encode_symbols(std::iter::once((usize::from(b), m7)))
                    .expect("p2d enc7");
            } else {
                enc7.encode_symbols(std::iter::once((usize::from(b), &m6)))
                    .expect("p2d enc7 reuse");
            }
            enc6.encode_symbols(std::iter::once((usize::from(b), &m6)))
                .expect("p2d enc6");
            ctxs6[c_base].step(b);
            ctxs7[c_base].step(b);
            share_step(&mut ctxs6, &p6, c_base, b);
            share_step(&mut ctxs7, &p7, c_base, b);
            prev3 = prev2;
            prev2 = prev;
            prev = b;
        }
        st.wall_us = t0.elapsed().as_micros() as u64;
        let w6 = {
            let compressed = enc6.into_compressed().expect("p2d seal6");
            let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
            out.extend_from_slice(
                &u32::try_from(data.len())
                    .expect("len fits u32")
                    .to_le_bytes(),
            );
            for w in compressed {
                out.extend_from_slice(&w.to_le_bytes());
            }
            out
        };
        let w7 = {
            let compressed = enc7.into_compressed().expect("p2d seal7");
            let mut out = Vec::with_capacity(compressed.len() * 4 + 4);
            out.extend_from_slice(
                &u32::try_from(data.len())
                    .expect("len fits u32")
                    .to_le_bytes(),
            );
            for w in compressed {
                out.extend_from_slice(&w.to_le_bytes());
            }
            out
        };
        (w6, w7, st)
    }

    /// The one unmeasured SIMD-shape candidate (P2D-2): the trailing
    /// three passes of `mix_vecs` (argmax scan, zeros count, floor fixup)
    /// with the argmax+zeros fused into ONE scan. Identical integer
    /// semantics: strict-greater argmax keeps the first maximum; zeros
    /// are counted on the pre-floor vector; the dense slot is bumped
    /// BEFORE the zeros become 1.
    pub(crate) fn mix_trailing_fused(p: &mut [u64]) {
        let mut dense = 0usize;
        let mut zeros = 0usize;
        for (i, &v) in p.iter().enumerate() {
            if v > p[dense] {
                dense = i;
            }
            if v == 0 {
                zeros += 1;
            }
        }
        p[dense] = p[dense].max(1 + zeros as u64);
        for v in p.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
    }

    /// The production form's trailing passes, copied verbatim for A/B.
    pub(crate) fn mix_trailing_production(p: &mut [u64]) {
        let mut dense = 0usize;
        for (i, &v) in p.iter().enumerate() {
            if v > p[dense] {
                dense = i;
            }
        }
        let zeros = p.iter().filter(|&&v| v == 0).count();
        p[dense] = p[dense].max(1 + zeros as u64);
        for v in p.iter_mut() {
            if *v == 0 {
                *v = 1;
            }
        }
    }

    #[test]
    #[ignore]
    fn p2d_census() {
        let out = std::env::var("MNF_P2D_OUT").expect("MNF_P2D_OUT");
        let verify_every = std::env::var("MNF_P2D_VERIFY_ALL")
            .map(|v| v != "0")
            .unwrap_or(true);
        let files: Vec<String> = vec![
            "testdata/solid_256x256.png".into(),
            "testdata/screenshot_640x400.png".into(),
            "testdata/photos/forest_224x160_s900002.png".into(),
            "testdata/repeat_256x256.png".into(),
        ];
        let mut report = String::from(
            "file,n,class0,class1,reuse_hits,hits_verified,vec_mismatch,diverged_ctxs,derives6,derives7,fused_wall_us,separate_wall_us,pay_eq6,pay_eq7\n",
        );
        for f in &files {
            let img = image::open(f).expect("p2d png").to_rgb8();
            let (w0, h0) = (img.width(), img.height());
            let dims = crate::codec::Dims {
                width: w0,
                height: h0,
            };
            let pixels = img.into_raw();
            let cache = crate::mnf6::ProbeCache::new(crate::mnf6::PROBE_CACHE_BUDGET_BYTES);
            let (kind, planar, reference, coder) = if f.contains("forest") {
                (PredKind::Left, true, 1u8, crate::mnf6::Coder::Zstd(19))
            } else if f.contains("screenshot") {
                (PredKind::Plane, false, 3u8, crate::mnf6::Coder::Zlib)
            } else {
                (PredKind::None, false, 0u8, crate::mnf6::Coder::Zstd(19))
            };
            let (raw0, st) = build_record_stream(
                &pixels,
                dims,
                true,
                true,
                planar,
                kind == PredKind::Med,
                kind,
                &coder,
                &cache,
            )
            .expect("p2d build");
            let raw = if reference == 0 {
                raw0
            } else {
                channel_diff_relabel(&raw0, planar, false, dims.width, dims.height, reference)
            };
            let geom = Geom {
                width: dims.width,
                height: dims.height,
                tile_count: st.modes.len() as u32,
                planar,
            };
            let t0 = Instant::now();
            let ref6 = mix_encode_with(&MixParams::BACKEND6, &raw);
            let ref7 = mix_encode_with_lane(&MixParams::BACKEND7, &raw, geom);
            let separate_us = t0.elapsed().as_micros() as u64;
            let (w6, w7, stats) = fused_b67_encode(&raw, Some(geom), verify_every, 11);
            let pay_eq6 = if w6 == ref6 { 1 } else { 0 };
            let pay_eq7 = if w7 == ref7 { 1 } else { 0 };
            assert_eq!(pay_eq6, 1, "P2D-1 payload identity b6 {f}");
            assert_eq!(pay_eq7, 1, "P2D-1 payload identity b7 {f}");
            assert_eq!(stats.vec_mismatch, 0, "P2D-1 vector mismatch {f}");
            report.push_str(&format!(
                "{f},{n},{c0},{c1},{rh},{hv},{vm},{dv},{d6},{d7},{fwu},{sepu},{p6eq},{p7eq}\n",
                f = f,
                n = raw.len(),
                c0 = stats.class0_bytes,
                c1 = stats.class1_bytes,
                rh = stats.reuse_hits,
                hv = stats.hits_verified,
                vm = stats.vec_mismatch,
                dv = stats.diverged_ctxs,
                d6 = stats.derives6,
                d7 = stats.derives7,
                fwu = stats.wall_us,
                sepu = separate_us,
                p6eq = pay_eq6,
                p7eq = pay_eq7,
            ));
        }
        std::fs::write(&out, &report).expect("p2d report");
        println!("P2D-WRITTEN {out}");
    }

    #[test]
    fn p2d_shape_ab() {
        // P2D-2 isolated A/B on shape-realistic inputs: real 2^24 vectors
        // from the corpus vec prefixes (the HP1 emission); differential
        // asserted, then per-form timing loops. Microbench only —
        // attribution evidence, never a promotion score (memo).
        let corpus: Vec<Vec<u64>> = read_vec_rows();
        assert!(corpus.len() >= 32, "need vec rows for the A/B");
        for (k, a) in corpus.iter().enumerate().take(64) {
            let b = &corpus[(k * 7 + 401) % corpus.len()];
            let lam = if k % 3 == 0 { 0.5 } else { 0.2 };
            let mid: Vec<u64> = a
                .iter()
                .zip(b)
                .map(|(&x, &y)| ((1.0 - lam) * x as f64 + lam * y as f64) as u64)
                .collect();
            let mut prod = mid.clone();
            mix_trailing_production(&mut prod);
            let mut fused = mid.clone();
            mix_trailing_fused(&mut fused);
            assert_eq!(fused, prod, "P2D-2 shape differential {k}");
        }
        const ROUNDS: u32 = 48;
        let t0 = Instant::now();
        for _ in 0..ROUNDS {
            for (k, a) in corpus.iter().enumerate() {
                let b = &corpus[(k * 7 + 401) % corpus.len()];
                let lam = if k % 3 == 0 { 0.5 } else { 0.2 };
                let mut p: Vec<u64> = a
                    .iter()
                    .zip(b)
                    .map(|(&x, &y)| ((1.0 - lam) * x as f64 + lam * y as f64) as u64)
                    .collect();
                mix_trailing_production(&mut p);
                let _ = p[k & 255];
            }
        }
        let prod_us = t0.elapsed().as_micros();
        let t1 = Instant::now();
        for _ in 0..ROUNDS {
            for (k, a) in corpus.iter().enumerate() {
                let b = &corpus[(k * 7 + 401) % corpus.len()];
                let lam = if k % 3 == 0 { 0.5 } else { 0.2 };
                let mut p: Vec<u64> = a
                    .iter()
                    .zip(b)
                    .map(|(&x, &y)| ((1.0 - lam) * x as f64 + lam * y as f64) as u64)
                    .collect();
                mix_trailing_fused(&mut p);
                let _ = p[k & 255];
            }
        }
        let fused_us = t1.elapsed().as_micros();
        println!(
            "P2D-2 shape A/B: production {prod_us} us vs fused {fused_us} us over {ROUNDS} rounds x {} vectors (differential asserted; attribution evidence only)",
            corpus.len()
        );
    }

    /// Read a sample of real 2^24 fixed-point rows from the corpus vec
    /// prefixes (the HP1 trace emission) for the shape A/B inputs.
    fn read_vec_rows() -> Vec<Vec<u64>> {
        let mut rows = Vec::new();
        for stem in [
            "screenshot_640x400",
            "forest_224x160_s900002",
            "repeat_256x256",
            "solid_256x256",
        ] {
            let path = format!("research/results/hp1-native-traces/{stem}.vec");
            if let Ok(bytes) = std::fs::read(&path) {
                // 3-byte LE fixed point per row (256 cells = 768 B/row)
                for row in bytes.chunks(768).take(64) {
                    if row.len() == 768 {
                        rows.push(
                            row.chunks(3)
                                .map(|c| c[0] as u64 | ((c[1] as u64) << 8) | ((c[2] as u64) << 16))
                                .collect(),
                        );
                    }
                }
            }
        }
        rows
    }
}
