//! MNF-LTCB-1: universal estimator qualification probe
//! (docs/mnf-ltcb-1-protocol.md; pre-registered before this probe).
//!
//! Fully isolated, test-only: std + constriction + the zstd crate for
//! the external zstd control ONLY (no manifold modules, G-isolation).
//! Engine idiom identical to LTCB-0 (exact 2^24 fixed-point grids,
//! remainder booked on the first argmax cell, one model per symbol,
//! causal adaptive counts, mirrored decode, wire [u32 len][u32 words]).
//!
//! Census (LTCB-1-0) first — context occupancy, first-seen economics,
//! prior contribution, regret reference — then the closed-form
//! estimator arms on the development population, a single frozen
//! selection, one held-out measurement of the winner + LAP baseline,
//! and the external compression controls (gzip -9 via CLI, zstd -19
//! via the crate, xz -9e via CLI where available).
//!
//! Attribution is mutually exclusive: census counters, per-arm
//! measurements, and external-tool sizes are reported separately and
//! never combined. The empirical entropy columns are census
//! references, NOT achievable bounds (per the memo).
//!
//! Run: cargo test --release --test ltcb_1_probe -- --nocapture.
//! CSV: MNF_LTCB1_OUT=<path>.

use constriction::stream::{
    model::ContiguousCategoricalEntropyModel, queue::DefaultRangeDecoder,
    queue::DefaultRangeEncoder, Decode, Encode,
};
use std::collections::HashMap;

const SCALE: u64 = 1 << 24;
const CELLS: usize = 256;

const DEV_FILES: [(&str, &str); 5] = [
    // (label, relative path) — bytes loaded at probe time from the
    // manifest dir (committed, frozen).
    ("LICENSE", "LICENSE"),
    ("README.md", "README.md"),
    ("Cargo.toml", "Cargo.toml"),
    ("CHANGELOG.md", "CHANGELOG.md"),
    ("ltcb0-protocol", "docs/mnf-ltcb-0-protocol.md"),
];
const HELDOUT_FILES: [(&str, &str); 3] = [
    ("ho-os", "tests/fixtures-text/heldout-cpython-os-3.14.py"),
    (
        "ho-argparse",
        "tests/fixtures-text/heldout-cpython-argparse-3.14.py",
    ),
    (
        "ho-textwrap",
        "tests/fixtures-text/heldout-cpython-textwrap-3.14.py",
    ),
];

/// Exact probability vector from a +α Laplace-style count vector with
/// the remainder booked on the first argmax cell. All inputs must keep
/// every cell ≥ 1 after seeding (or the arm handles floors itself).
fn scaled(counts: &[u64]) -> [u32; CELLS] {
    let denom: u64 = counts.iter().sum();
    assert!(0 < denom && denom < SCALE, "ltcb1 grid overflow");
    let mut vec = [0u32; CELLS];
    let mut sum: u64 = 0;
    for (i, &c) in counts.iter().enumerate() {
        let p = (c * SCALE) / denom;
        vec[i] = u32::try_from(p).expect("cell");
        sum += p;
    }
    let best = counts
        .iter()
        .enumerate()
        .max_by_key(|&(i, &c)| (c, std::cmp::Reverse(i)))
        .map(|(i, _)| i)
        .expect("non-empty");
    vec[best] += u32::try_from(SCALE - sum).expect("gap");
    assert_eq!(vec.iter().map(|&p| p as u64).sum::<u64>(), SCALE);
    vec
}

/// KT predictive: p ∝ 2c+1 over 2Σ+256 (all cells ≥ 1, exact).
fn kt_pv(counts: &[u64]) -> [u32; CELLS] {
    let denom: u128 = 2 * counts.iter().sum::<u64>() as u128 + 256;
    assert!(denom < SCALE as u128, "kt overflow");
    let mut vec = [0u32; CELLS];
    let mut sum: u128 = 0;
    for (i, &c) in counts.iter().enumerate() {
        let p = ((2 * c + 1) as u128 * SCALE as u128) / denom;
        vec[i] = u32::try_from(p).expect("kt cell");
        sum += p;
    }
    let best = counts
        .iter()
        .enumerate()
        .max_by_key(|&(i, &c)| (c, std::cmp::Reverse(i)))
        .map(|(i, _)| i)
        .expect("non-empty");
    vec[best] += u32::try_from(SCALE as u128 - sum).expect("kt gap");
    assert_eq!(vec.iter().map(|&p| p as u128).sum::<u128>(), SCALE as u128);
    vec
}

/// Exact integer chain mix: (Σ·p_ctx + β·p_parent)/(Σ+β), gap on the
/// first argmax of p_ctx by evidence count (deterministic). Both
/// inputs sum to 2^24; the closed form sums to 2^24 before rounding
/// and exactly to 2^24 after booking.
fn chain_mix(sigma: u64, beta: u64, p_ctx: &[u32; CELLS], p_parent: &[u32; CELLS]) -> [u32; CELLS] {
    let denom = sigma as u128 + beta as u128;
    let mut vec = [0u32; CELLS];
    let mut sum: u128 = 0;
    for i in 0..CELLS {
        let p = (sigma as u128 * p_ctx[i] as u128 + beta as u128 * p_parent[i] as u128) / denom;
        vec[i] = u32::try_from(p).expect("mix cell");
        sum += p;
    }
    let best = p_ctx
        .iter()
        .enumerate()
        .max_by_key(|&(i, &c)| (c, std::cmp::Reverse(i)))
        .map(|(i, _)| i)
        .expect("non-empty");
    vec[best] += u32::try_from(SCALE as u128 - sum).expect("mix gap");
    assert_eq!(vec.iter().map(|&p| p as u128).sum::<u128>(), SCALE as u128);
    vec
}

/// Max-likelihood scaling with a 1-unit floor on zero cells ("sparse
/// Dirichlet"): observed cells scaled proportionally over the
/// non-floor mass; zero cells get the smallest grid unit; remainder on
/// the first argmax. Requires evidence (Σ > 0).
fn ml_pv(counts: &[u64]) -> [u32; CELLS] {
    let denom: u64 = counts.iter().sum();
    assert!(denom > 0, "ml needs evidence");
    let fixed: u64 = counts.iter().filter(|&&c| c == 0).count() as u64;
    let mass = SCALE - fixed;
    assert!(mass > 0 && denom < mass, "ml grid");
    let mut vec = [0u32; CELLS];
    let mut sum: u64 = fixed; // floor units already in the grid
    for (i, &c) in counts.iter().enumerate() {
        if c > 0 {
            let p = c * mass / denom;
            vec[i] = u32::try_from(p).expect("ml cell");
            sum += p;
        } else {
            vec[i] = 1;
        }
    }
    let best = counts
        .iter()
        .enumerate()
        .max_by_key(|&(i, &c)| (c, std::cmp::Reverse(i)))
        .map(|(i, _)| i)
        .expect("non-empty");
    let gap = SCALE - sum;
    if gap > 0 {
        vec[best] += u32::try_from(gap).expect("ml gap");
    }
    assert_eq!(vec.iter().map(|&p| p as u64).sum::<u64>(), SCALE);
    vec
}

#[derive(Clone, Copy, PartialEq, Eq, std::fmt::Debug)]
enum Arm {
    Lap0,
    Lap1,
    Lap2,
    Kt0,
    Kt1,
    Kt2,
    Sd1,
    Sd2,
    H8One,
    H8Two,
    H32One,
    H32Two,
    Back4,
    Back16,
}

impl Arm {
    fn label(self) -> &'static str {
        match self {
            Arm::Lap0 => "LAP-o0",
            Arm::Lap1 => "LAP-o1",
            Arm::Lap2 => "LAP-o2",
            Arm::Kt0 => "KT-o0",
            Arm::Kt1 => "KT-o1",
            Arm::Kt2 => "KT-o2",
            Arm::Sd1 => "SD-o1",
            Arm::Sd2 => "SD-o2",
            Arm::H8One => "H8-o1",
            Arm::H8Two => "H8-o2",
            Arm::H32One => "H32-o1",
            Arm::H32Two => "H32-o2",
            Arm::Back4 => "B4-o2",
            Arm::Back16 => "B16-o2",
        }
    }
}

const ARMS: [Arm; 14] = [
    Arm::Lap0,
    Arm::Kt0,
    Arm::Lap1,
    Arm::Kt1,
    Arm::Sd1,
    Arm::H8One,
    Arm::H32One,
    Arm::Lap2,
    Arm::Kt2,
    Arm::Sd2,
    Arm::H8Two,
    Arm::H32Two,
    Arm::Back4,
    Arm::Back16,
];

struct Tables {
    order: u8,
    c0: [u64; CELLS],
    c1: HashMap<u8, [u64; CELLS]>,
    c2: HashMap<(u8, u8), [u64; CELLS]>,
    b1: u8,
    b2: u8,
}

impl Tables {
    fn new(order: u8) -> Self {
        Tables {
            order,
            c0: [1; CELLS], // LAP seeding
            c1: HashMap::new(),
            c2: HashMap::new(),
            b1: 0,
            b2: 0,
        }
    }

    fn ctx(&mut self) -> &mut [u64; CELLS] {
        match self.order {
            0 => &mut self.c0,
            1 => self.c1.entry(self.b1).or_insert([1; CELLS]),
            _ => self.c2.entry((self.b2, self.b1)).or_insert([1; CELLS]),
        }
    }

    fn sigma(&self) -> u64 {
        match self.order {
            0 => self.c0.iter().sum::<u64>(),
            1 => self
                .c1
                .get(&self.b1)
                .map(|t| t.iter().sum::<u64>())
                .unwrap_or(256),
            _ => self
                .c2
                .get(&(self.b2, self.b1))
                .map(|t| t.iter().sum::<u64>())
                .unwrap_or(256),
        }
    }

    fn update(&mut self, b: u8) {
        match self.order {
            0 => self.c0[usize::from(b)] += 1,
            1 => {
                self.c1.entry(self.b1).or_insert([1; CELLS])[usize::from(b)] += 1;
                self.b1 = b;
            }
            _ => {
                self.c2.entry((self.b2, self.b1)).or_insert([1; CELLS])[usize::from(b)] += 1;
                self.b2 = self.b1;
                self.b1 = b;
            }
        }
    }
}

/// Build the arm's exact vector at the current model state.
fn pv(arm: Arm, t: &mut Tables) -> [u32; CELLS] {
    match arm {
        // seeded +1 counts, proportional scaling (the LTCB-0 idiom)
        Arm::Lap0 | Arm::Lap1 | Arm::Lap2 => scaled(t.ctx()),
        // KT over raw global counts (order-independent at o0)
        Arm::Kt0 => kt_pv(&{
            let mut r = t.c0;
            for c in r.iter_mut() {
                *c = c.saturating_sub(1);
            }
            r
        }),
        Arm::Kt1 | Arm::Kt2 => {
            let own = t.ctx().to_vec();
            let raw: Vec<u64> = own.iter().map(|&c| c.saturating_sub(1)).collect();
            kt_pv(&raw)
        }
        Arm::Sd1 | Arm::Sd2 => {
            let own = t.ctx().to_vec();
            let raw: Vec<u64> = own.iter().map(|&c| c.saturating_sub(1)).collect();
            if raw.iter().all(|&c| c == 0) {
                scaled(&[1u64; CELLS]) // uniform; fresh context
            } else {
                ml_pv(&raw)
            }
        }
        // hierarchical: mix this context with the lower-order chain
        Arm::H8One | Arm::H32One => {
            let beta = if arm == Arm::H8One { 8 } else { 32 };
            let sigma = t.sigma() - 256; // evidence beyond seeding
            let own = t.ctx().to_vec();
            let raw: Vec<u64> = own.iter().map(|&c| c.saturating_sub(1)).collect();
            let p_ctx = kt_pv(&raw);
            let p_parent = kt0_vec(&t.c0);
            chain_mix(sigma, beta, &p_ctx, &p_parent)
        }
        Arm::H8Two | Arm::H32Two => {
            let beta = if arm == Arm::H8Two { 8 } else { 32 };
            let sigma = t.sigma() - 256;
            let own = t.ctx().to_vec();
            let raw: Vec<u64> = own.iter().map(|&c| c.saturating_sub(1)).collect();
            let p_ctx = kt_pv(&raw);
            let p_parent = h1_vec(t, beta);
            chain_mix(sigma, beta, &p_ctx, &p_parent)
        }
        // causal backoff: parent chain when the context is sparse
        Arm::Back4 | Arm::Back16 => {
            let tau = if arm == Arm::Back4 { 4 } else { 16 };
            let sigma = t.sigma() - 256;
            let own = t.ctx().to_vec();
            let raw: Vec<u64> = own.iter().map(|&c| c.saturating_sub(1)).collect();
            if sigma < tau {
                h1_vec(t, 32)
            } else {
                kt_pv(&raw)
            }
        }
    }
}

/// The order-0 KT vector from RAW (unseeded) counts.
fn kt0_vec(c0_seeded: &[u64; CELLS]) -> [u32; CELLS] {
    let mut raw = *c0_seeded;
    for c in raw.iter_mut() {
        *c = c.saturating_sub(1);
    }
    kt_pv(&raw)
}

/// The o1 hierarchical vector for the CURRENT byte context.
fn h1_vec(t: &Tables, beta: u64) -> [u32; CELLS] {
    let own = t.c1.get(&t.b1).cloned().unwrap_or([1; CELLS]);
    let raw: Vec<u64> = own.iter().map(|&c| c.saturating_sub(1)).collect();
    let sigma1 = raw.iter().sum::<u64>();
    let p_ctx = kt_pv(&raw);
    let p_parent = kt0_vec(&t.c0);
    chain_mix(sigma1, beta, &p_ctx, &p_parent)
}

fn run_arm(label: &str, data: &[u8], arm: Arm) -> (f64, usize, bool) {
    let order = match arm {
        Arm::Lap0 | Arm::Kt0 => 0,
        Arm::Lap1 | Arm::Kt1 | Arm::Sd1 | Arm::H8One | Arm::H32One => 1,
        _ => 2,
    };
    let mut enc = DefaultRangeEncoder::new();
    let mut t = Tables::new(order);
    let mut info = 0.0f64;
    // warm-up: the chain parents need at least one symbol of history;
    // symbol 0 is handled by the o0 form for all arms (charged here
    // as the o0 chain vector)
    for (i, &b) in data.iter().enumerate() {
        let vec = if i == 0 {
            match arm {
                Arm::Lap0 | Arm::Lap1 | Arm::Lap2 => scaled(&t.c0),
                _ => kt0_vec(&t.c0),
            }
        } else {
            pv(arm, &mut t)
        };
        info += (SCALE as f64 / f64::from(vec[usize::from(b)])).log2();
        let model =
            ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                vec, false,
            )
            .expect("ltcb1 model");
        enc.encode_symbols(std::iter::once((usize::from(b), &model)))
            .expect("ltcb1 encode");
        t.update(b);
    }
    let words = enc.into_compressed().expect("ltcb1 seal");
    let wire_len = 4 + 4 * words.len();
    let mut dec = DefaultRangeDecoder::from_compressed(&words).expect("ltcb1 open");
    let mut dt = Tables::new(order);
    for (i, &b) in data.iter().enumerate() {
        let vec = if i == 0 {
            match arm {
                Arm::Lap0 | Arm::Lap1 | Arm::Lap2 => scaled(&dt.c0),
                _ => kt0_vec(&dt.c0),
            }
        } else {
            pv(arm, &mut dt)
        };
        let model =
            ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                vec, false,
            )
            .expect("ltcb1 model");
        let s = dec
            .decode_symbols(std::iter::once(&model))
            .next()
            .expect("ltcb1 exhausted")
            .expect("ltcb1 symbol");
        assert_eq!(
            usize::from(b),
            s,
            "G-identity {label} {} sym {i}",
            arm.label()
        );
        dt.update(b);
    }
    (info, wire_len, true)
}

fn key_of(order: u8, idx: u64, data: &[u8]) -> u64 {
    let i = idx as usize;
    if order == 1 {
        u64::from(data[i - 1])
    } else {
        u64::from(data[i - 2]) * 256 + u64::from(data[i - 1])
    }
}

/// LTCB-1-0 census: context occupancy (milestone counts), first-seen
/// economics under the +1 Laplace closed form, prior contribution by
/// context-population bucket, and the regret reference (prequential
/// under LAP vs the file's empirical conditional entropy). Development
/// population only; the walk mirrors the arms' context definition
/// (o1: previous byte from symbol 1; o2: previous two from symbol 2).
fn census(rel: &str, data: &[u8]) {
    let n = data.len();
    for order in [1u8, 2] {
        let mut t = Tables::new(order);
        let mut first_seen: HashMap<u64 /*key*/, (u64 /*idx*/, u64 /*sigma*/)> = HashMap::new();
        let mut first_syms = 0u64;
        let mut first_bits = 0.0f64;
        let mut rep_bits = 0.0f64;
        let mut prior_sample: Vec<(u64, u64)> = Vec::new(); // (Σ, 1)
        for i in 0..n {
            let have_ctx = i >= usize::from(order);
            if have_ctx {
                let sigma = t.sigma() - 256; // evidence without seeding
                let vec = scaled(t.ctx());
                let bits = (SCALE as f64 / f64::from(vec[usize::from(data[i])])).log2();
                // first-seen in THIS context?
                let key: u64 = match order {
                    1 => u64::from(data[i - 1]),
                    _ => u64::from(data[i - 2]) * 256 + u64::from(data[i - 1]),
                };
                let e = first_seen.entry(key).or_insert((i as u64, sigma));
                if e.0 == i as u64 {
                    first_syms += 1;
                    first_bits += bits;
                    prior_sample.push((sigma, 1));
                } else {
                    rep_bits += bits;
                }
            }
            t.update(data[i]);
        }
        let slots: u64 = if order == 1 { 256 } else { 65_536 };
        let occ: u64 = first_seen.len().try_into().unwrap_or(0);
        let occ_at: Vec<usize> = [n / 4, n / 2, 3 * n / 4]
            .iter()
            .map(|&m| {
                first_seen
                    .values()
                    .filter(|&&(idx, _)| idx < m as u64)
                    .count()
            })
            .collect();
        // prior mass by population bucket (KT: α=1/2; LAP: α=1);
        // Σ = the context's FINAL evidence count (after the walk)
        let mut buckets = [(0u64, 0u128, 0u128); 4]; // (ctxs, ΣΣ, visits)
        let final_sigma = |key: u64| -> u64 {
            if order == 1 {
                t.c1.get(&(u8::try_from(key).unwrap_or(0)))
                    .map(|tbl| tbl.iter().map(|&c| c.saturating_sub(1)).sum::<u64>())
                    .unwrap_or(0)
            } else {
                let k2 = (
                    u8::try_from(key / 256).unwrap_or(0),
                    u8::try_from(key % 256).unwrap_or(0),
                );
                t.c2.get(&k2)
                    .map(|tbl| tbl.iter().map(|&c| c.saturating_sub(1)).sum::<u64>())
                    .unwrap_or(0)
            }
        };
        for &(idx, _first_sigma) in first_seen.values() {
            let sigma = final_sigma(key_of(order, idx, data));
            let b = if sigma < 4 {
                0
            } else if sigma < 16 {
                1
            } else if sigma < 64 {
                2
            } else {
                3
            };
            buckets[b].0 += 1;
            buckets[b].1 += sigma as u128;
            buckets[b].2 += 1;
            let _ = idx;
        }
        let labels = ["Σ<4", "Σ<16", "Σ<64", "Σ>=64"];
        let mut prior_line = String::new();
        for (bi, (ctxs, ss, _visits)) in buckets.iter().enumerate() {
            if *ctxs == 0 {
                continue;
            }
            let mean = ss / *ctxs as u128;
            let kt = 128.0 / (mean as f64 + 128.0);
            let lap = 256.0 / (mean as f64 + 256.0);
            prior_line.push_str(&format!(
                "[{}: {} ctxs, meanSigma {}, KT mass {:.2}, LAP mass {:.2}] ",
                labels[bi], ctxs, mean, kt, lap
            ));
        }
        println!(
            "ltcb1 census {rel} o{order}: occupied {occ}/{slots} slots, milestones {:.2}/{:.2}/{:.2}% | first-seen {fs} ({:.1}%) avg {fb:.3} b vs rep {rb:.3} b | prior mass {prior_line}",
            100.0 * occ_at[0] as f64 / occ.max(1) as f64,
            100.0 * occ_at[1] as f64 / occ.max(1) as f64,
            100.0 * occ_at[2] as f64 / occ.max(1) as f64,
            100.0 * first_syms as f64 / n as f64,
            fs = first_syms,
            fb = first_bits / first_syms.max(1) as f64,
            rb = rep_bits / (n as u64 - first_syms).max(1) as f64,
        );
    }
    let _ = n;
}
#[test]
fn ltcb_1_probe() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let mut out = String::from("phase,file,arm,preq_bits,wire_bytes\n");
    // ---- development: census + arms ----
    let mut totals: HashMap<&'static str, f64> = HashMap::new();
    let dev: Vec<(String, Vec<u8>)> = DEV_FILES
        .iter()
        .map(|(name, rel)| {
            (
                name.to_string(),
                std::fs::read(std::path::Path::new(manifest).join(rel)).expect("dev file"),
            )
        })
        .collect();
    // external controls (dev)
    external_controls(&dev, "dev", &mut out);
    // census
    println!("== LTCB-1-0 census (development population) ==");
    for (name, data) in &dev {
        census(name, data);
    }
    println!("== arms (development) ==");
    for (name, data) in &dev {
        for &arm in &ARMS {
            let (preq, wire, ok) = run_arm(name, data, arm);
            assert!(ok);
            *totals.entry(arm.label()).or_default() += preq;
            out.push_str(&format!(
                "dev,{name},{},{:.3},{}\n",
                arm.label(),
                preq,
                wire
            ));
        }
    }
    // frozen selection: argmin TOTAL dev preq (single pass)
    let mut ranked: Vec<(&str, f64)> = totals.into_iter().collect();
    ranked.sort_by(|a, b| a.1.partial_cmp(&b.1).expect("finite"));
    for (lbl, bits) in ranked.iter() {
        println!("ltcb1 dev total {lbl}: {bits:.0} bits");
    }
    let winner = ranked[0].0;
    println!("FROZEN WINNER: {winner}");
    // ---- held-out: winner + LAP baseline, measured once ----
    println!("== held-out (frozen winner + LAP baseline) ==");
    let winner_arm = ARMS
        .iter()
        .copied()
        .find(|a| a.label() == winner)
        .expect("arm");
    let mut heldout_rows = Vec::new();
    for (name, path) in HELDOUT_FILES {
        let data =
            std::fs::read(std::path::Path::new(manifest).join(path)).expect("heldout fixture");
        println!("ltcb1 heldout {name}: {} bytes (frozen)", data.len());
        for arm in [winner_arm, Arm::Lap0] {
            let (preq, wire, _) = run_arm(name, &data, arm);
            println!(
                "ltcb1 heldout {name} {}: {:.3} b/sym ({} bytes)",
                arm.label(),
                preq / data.len() as f64,
                wire
            );
            heldout_rows.push((name, arm.label(), preq, wire));
            out.push_str(&format!(
                "heldout,{name},{},{:.3},{}\n",
                arm.label(),
                preq,
                wire
            ));
        }
    }
    // ---- external controls (held-out) ----
    let heldout_data: Vec<(String, Vec<u8>)> = HELDOUT_FILES
        .iter()
        .map(|(name, path)| {
            (
                name.to_string(),
                std::fs::read(std::path::Path::new(manifest).join(path)).expect("ho"),
            )
        })
        .collect();
    external_controls(&heldout_data, "heldout", &mut out);
    if let Ok(path) = std::env::var("MNF_LTCB1_OUT") {
        std::fs::write(&path, out).expect("ltcb1 csv");
        println!("LTCB1-WRITTEN {path}");
    }
    println!("LTCB1-OK");
}

fn external_controls(files: &[(String, Vec<u8>)], phase: &str, out: &mut String) {
    for (name, data) in files {
        let mut tmp = std::env::temp_dir();
        tmp.push(format!("ltcb1-{phase}-{name}.bin"));
        std::fs::write(&tmp, data).expect("tmp write");
        for (tool, args) in [
            ("gzip", vec!["-9", "-c"]),
            ("zstd", vec!["-19", "-c", "-q"]),
            ("xz", vec!["-9e", "-c"]),
        ] {
            match std::process::Command::new(tool)
                .args(&args)
                .arg(&tmp)
                .output()
            {
                Ok(o) if o.status.success() => {
                    let size = o.stdout.len();
                    println!(
                        "ltcb1 external {phase} {name} {tool}: {} bytes ({:.3} b/sym)",
                        size,
                        size as f64 * 8.0 / data.len() as f64
                    );
                    out.push_str(&format!("{phase},{name},{tool},,{size}\n"));
                }
                _ => println!("ltcb1 external {phase} {name} {tool}: UNAVAILABLE"),
            }
        }
        let _ = std::fs::remove_file(&tmp);
    }
}
