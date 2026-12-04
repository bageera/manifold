//! MNF-LTCB-0: entropy-engine portability probe
//! (docs/mnf-ltcb-0-protocol.md; pre-registered before this probe).
//!
//! Fully isolated, test-only. Imports: std + constriction ONLY — no
//! manifold modules of any kind (G-isolation). The engine idiom is the
//! production mix backends' exact integer renormalized range-coder
//! pattern re-expressed here: 2^24 fixed-point probability grids,
//! zero-free cells over a +1 Laplace prior, remainder booked on the
//! first argmax cell, `from_nonzero_fixed_point_probabilities`,
//! `encode_symbols`/`decode_symbols` one model per symbol. Models: the
//! authorized order-0/1/2 byte contexts, causal (prequential — each
//! symbol's probability vector is built from the counts of the bytes
//! BEFORE it), Laplace-closed (the decoder reconstructs the same
//! adaptive counts; 0 model-description bytes on the wire, disclosed
//! per the protocol's accounting convention). Wire (the only
//! serialized surface): [u32 LE stream_len][u32 LE words...] =
//! 4 + 4·W bytes.
//!
//! Gates (asserted on every file × order):
//! - G-identity: decode(wire) == input bytes, 100%.
//! - G-accounting: header + words charged; the adaptive prior is
//!   disclosed as the shared-construction description (0 wire bytes).
//! - G-codelength: prequential bits/symbol (model information), wire
//!   bits/symbol (serialization), and the file's empirical conditional
//!   entropies H0/H1/H2 (non-causal, stationary) are all reported,
//!   kept separate.
//! - G-isolation: no manifold imports (this file's dependency list).
//!
//! Frozen text corpus (committed fixture bytes; frozen at execution):
//! LICENSE, README.md, Cargo.toml, CHANGELOG.md.
//!
//! Run: cargo test --release --test ltcb_0_probe -- --nocapture
//! Optional CSV: MNF_LTCB0_OUT=<path>.
//!
//! Image-track verdicts do NOT apply to this probe (non-transferability).

use constriction::stream::{
    model::ContiguousCategoricalEntropyModel, queue::DefaultRangeDecoder,
    queue::DefaultRangeEncoder, Decode, Encode,
};
use std::collections::HashMap;

const SCALE: u64 = 1 << 24;
const CELLS: usize = 256;

/// Exact integer fixed-point probability vector from +1-Laplace
/// counts: p_i = floor(c_i·2^24/Σ), remainder booked on the first
/// argmax cell (ties → lowest index). All cells ≥ 1 while Σ < 2^24
/// (asserted); the vector sums exactly to 2^24.
fn pv(counts: &[u64]) -> [u32; CELLS] {
    let denom: u64 = counts.iter().sum();
    assert!(denom < SCALE, "ltcb0 counts overflow the 2^24 grid");
    let mut vec = [0u32; CELLS];
    let mut sum: u64 = 0;
    for (i, &c) in counts.iter().enumerate() {
        let p = (c * SCALE) / denom;
        vec[i] = u32::try_from(p).expect("cell fits u32");
        sum += p;
    }
    let best = counts
        .iter()
        .enumerate()
        .max_by_key(|&(i, &c)| (c, std::cmp::Reverse(i)))
        .map(|(i, _)| i)
        .expect("non-empty");
    vec[best] += u32::try_from(SCALE - sum).expect("gap fits u32");
    assert_eq!(vec.iter().map(|&p| p as u64).sum::<u64>(), SCALE);
    assert!(vec.iter().all(|&p| p > 0));
    vec
}

struct Model {
    // order 0: one table; 1: per-byte tables; 2: per (b2,b1) tables
    order: u8,
    t0: [u64; CELLS],
    t1: HashMap<u8, [u64; CELLS]>,
    t2: HashMap<(u8, u8), [u64; CELLS]>,
    b1: u8,
    b2: u8,
}

impl Model {
    fn new(order: u8) -> Self {
        Model {
            order,
            t0: [1u64; CELLS],
            t1: HashMap::new(),
            t2: HashMap::new(),
            b1: 0,
            b2: 0,
        }
    }

    fn counts(&mut self) -> &[u64] {
        match self.order {
            // order-2 before two bytes have been seen uses its (0,0)
            // slot — the same slot the decoder uses (disclosed form,
            // charged identically)
            0 => &self.t0,
            1 => self.t1.entry(self.b1).or_insert([1u64; CELLS]),
            _ => self.t2.entry((self.b2, self.b1)).or_insert([1u64; CELLS]),
        }
    }

    fn update(&mut self, b: u8) {
        match self.order {
            0 => self.t0[usize::from(b)] += 1,
            1 => {
                self.t1.entry(self.b1).or_insert([1u64; CELLS])[usize::from(b)] += 1;
                self.b1 = b;
            }
            _ => {
                self.t2.entry((self.b2, self.b1)).or_insert([1u64; CELLS])[usize::from(b)] += 1;
                self.b2 = self.b1;
                self.b1 = b;
            }
        }
    }
}

/// Shannon entropy of one count distribution (bits).
fn h_of<'a>(counts: impl Iterator<Item = u64> + 'a, total: u64) -> f64 {
    assert!(total > 0);
    let total = total as f64;
    counts
        .filter(|&c| c > 0)
        .map(|c| {
            let p = c as f64 / total;
            -p * p.log2()
        })
        .sum()
}

struct Row {
    preq_bits: f64,
    wire_bytes: usize,
    h_emp: f64,
}

fn run_order(name: &str, data: &[u8], order: u8) -> Row {
    // ---- encode (causal prequential) ----
    let mut enc = DefaultRangeEncoder::new();
    let mut m = Model::new(order);
    let mut info_bits = 0.0f64;
    for &b in data {
        let vec = pv(m.counts());
        info_bits += (SCALE as f64 / f64::from(vec[usize::from(b)])).log2();
        let model = ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
            vec, false,
        )
        .expect("ltcb0 model build");
        enc.encode_symbols(std::iter::once((usize::from(b), &model)))
            .expect("ltcb0 encode");
        m.update(b);
    }
    let compressed = enc.into_compressed().expect("ltcb0 seal");
    let words: Vec<u32> = compressed;
    let wire_len = 4 + 4 * words.len();
    // wire: [u32 LE stream_len][u32 LE words...] (the mix-payload layout)
    let mut wire = Vec::with_capacity(wire_len);
    wire.extend_from_slice(&u32::try_from(data.len()).expect("len").to_le_bytes());
    for w in &words {
        wire.extend_from_slice(&w.to_le_bytes());
    }
    assert_eq!(wire.len(), wire_len);
    // ---- decode: mirror from the decoder's own adaptive counts ----
    let mut dec = DefaultRangeDecoder::from_compressed(&words).expect("ltcb0 decoder open");
    let mut dm = Model::new(order);
    for (t, &b) in data.iter().enumerate() {
        let vec = pv(dm.counts());
        let model = ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
            vec, false,
        )
        .expect("ltcb0 decode model build");
        let s = dec
            .decode_symbols(std::iter::once(&model))
            .next()
            .expect("ltcb0 stream exhausted")
            .expect("ltcb0 decode symbol");
        assert_eq!(usize::from(b), s, "G-identity {name} order {order} sym {t}");
        dm.update(b);
    }
    // ---- empirical (non-causal, stationary) conditional entropy ----
    let mut c0 = [0u64; CELLS];
    let mut c1: HashMap<u8, [u64; CELLS]> = HashMap::new();
    let mut c2: HashMap<(u8, u8), [u64; CELLS]> = HashMap::new();
    for (t, &b) in data.iter().enumerate() {
        c0[usize::from(b)] += 1;
        if t >= 1 {
            c1.entry(data[t - 1]).or_insert([0u64; CELLS])[usize::from(b)] += 1;
        }
        if t >= 2 {
            c2.entry((data[t - 2], data[t - 1]))
                .or_insert([0u64; CELLS])[usize::from(b)] += 1;
        }
    }
    let n = data.len() as u64;
    let h0 = h_of(c0.iter().copied(), n);
    let h1 = h_joint(&c1, n - 1);
    let h2 = h_joint2(&c2, n - 2);
    let h_emp = match order {
        0 => h0,
        1 => h1,
        _ => h2,
    };
    let row = Row {
        preq_bits: info_bits,
        wire_bytes: wire_len,
        h_emp,
    };
    println!(
        "ltcb0 {name:<14} order {order}: preq {:.4} b/sym | wire {:.4} b/sym ({} bytes = 4 + {} words) | H_emp {:.4} | G-identity ok",
        info_bits / n as f64,
        (wire_len as f64 * 8.0) / n as f64,
        wire_len,
        words.len(),
        h_emp,
    );
    row
}

/// H(X_t | X_{t-1}) = H(pairs)/N − H(prev)/N over N = len−1 samples.
fn h_joint(c1: &HashMap<u8, [u64; CELLS]>, n: u64) -> f64 {
    let mut joint = 0.0f64;
    let mut prev_counts = HashMap::new();
    for (prev, tbl) in c1 {
        let mut prev_n = 0u64;
        for &c in tbl.iter() {
            if c > 0 {
                let p = c as f64 / n as f64;
                joint -= p * p.log2();
                prev_n += c;
            }
        }
        prev_counts.insert(prev, prev_n);
    }
    let marg = h_of(prev_counts.values().copied(), n);
    joint - marg
}

/// H(X_t | X_{t-2}, X_{t-1}): trigram entropy minus bigram-joint
/// entropy, both over the t ≥ 2 samples.
fn h_joint2(c2: &HashMap<(u8, u8), [u64; CELLS]>, n: u64) -> f64 {
    let mut joint = 0.0f64;
    let mut prev_counts = HashMap::new();
    for (key, tbl) in c2 {
        let mut key_n = 0u64;
        for &c in tbl.iter() {
            if c > 0 {
                let p = c as f64 / n as f64;
                joint -= p * p.log2();
                key_n += c;
            }
        }
        prev_counts.insert(*key, key_n);
    }
    let marg = h_of(prev_counts.values().copied(), n);
    joint - marg
}

#[test]
fn ltcb_0_probe() {
    let frozen_files: [(&str, &str); 4] = [
        ("LICENSE", "LICENSE"),
        ("README.md", "README.md"),
        ("Cargo.toml", "Cargo.toml"),
        ("CHANGELOG.md", "CHANGELOG.md"),
    ];
    let mut out = String::from("file,order,preq_bits,wire_bytes,h_emp\n");
    for (name, path) in frozen_files {
        let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        let data = std::fs::read(&full).expect("frozen corpus file");
        println!("ltcb0 corpus {name}: {} bytes (frozen)", data.len());
        for order in 0..=2u8 {
            let r = run_order(name, &data, order);
            out.push_str(&format!(
                "{name},{order},{:.3},{},{:.6}\n",
                r.preq_bits, r.wire_bytes, r.h_emp
            ));
        }
    }
    // G-identity held on every file × order (asserted in run_order);
    // the adaptive-prior description is by-construction shared
    // (0 bytes, disclosed); empirical entropies reported separately.
    if let Ok(path) = std::env::var("MNF_LTCB0_OUT") {
        std::fs::write(&path, out).expect("ltcb0 csv");
        println!("LTCB0-WRITTEN {path}");
    }
    println!("LTCB0-OK");
}
