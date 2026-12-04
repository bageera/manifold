//! MNF-LTCB-3: causal selective context allocation
//! (docs/mnf-ltcb-3-protocol.md; pre-registered before this probe).
//!
//! Isolated, test-only: std + constriction. Exact 2^24 grids, KT
//! closed forms, remainder on the first argmax cell. All arms share
//! one walker; they differ ONLY in the causal refinement trigger and
//! pricing rule. Encoding and decoding walk identical state machines
//! over shared adaptive counts, so triggers carry ZERO side-channel
//! bits; decode identity is asserted on every symbol.
//!
//! Refinement materializes an o2 sub-row keyed by prev2 within the
//! selected o1 context (row = 256 cells, +1 seeding at creation).
//! Trigger constants fixed here (pre-registration): TAU = 64, gain
//! window >= 4 symbols, budget cap = 1024, interpolation beta = 8.
//!
//! Arms: C0 = KT-o1 baseline (the matched wire baseline); C1 =
//! population trigger (Sigma >= 64); C2 = causal gain trigger via a
//! parallel shadow ledger (both sides track every context's trial o2
//! cost vs parent cost from its first visit; promote when the trial
//! wins after >= 4 symbols — pricing is continuous with the shadow
//! row, so C2 pays no cold-start); C3 = C1 trigger + exact chain
//! interpolation (beta = 8; cold-start mitigated by mixing before the
//! first row evidence); C4 = C2 + 1024-context cap. C5 = retrospective
//! oracle (diagnostic only, never selectable).
//!
//! Acceptance = actual serialized savings (protocol §0) + controls,
//! resources, held-out (three newly frozen fixtures; winner + C0
//! measured once). Run: cargo test --release --test ltcb_3_selective
//! -- --nocapture. CSV: MNF_LTCB3_OUT=<path>.

use constriction::stream::{
    model::ContiguousCategoricalEntropyModel, queue::DefaultRangeDecoder,
    queue::DefaultRangeEncoder, Decode, Encode,
};
use std::collections::HashMap;

const SCALE: u64 = 1 << 24;
const CELLS: usize = 256;
const TAU: u64 = 64;
const GAIN_MIN: u64 = 4;
const CAP: u64 = 1024;
const BETA: u64 = 8;
const ROW_BYTES: u64 = 2 * 1024;

fn kt_pv(counts: &[u64; CELLS]) -> [u32; CELLS] {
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
    vec
}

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
    vec
}

fn bits_of(vec: &[u32; CELLS], b: u8) -> f64 {
    (SCALE as f64 / f64::from(vec[usize::from(b)])).log2()
}

fn raw_of(seeded: &[u64; CELLS]) -> [u64; CELLS] {
    let mut raw = *seeded;
    for v in raw.iter_mut() {
        *v = v.saturating_sub(1);
    }
    raw
}

#[derive(Clone, Copy, PartialEq, Eq, std::fmt::Debug)]
enum Arm {
    C0,
    C1,
    C2,
    C3,
    C4,
}

impl Arm {
    fn label(self) -> &'static str {
        match self {
            Arm::C0 => "C0",
            Arm::C1 => "C1-pop",
            Arm::C2 => "C2-gain",
            Arm::C3 => "C3-interp",
            Arm::C4 => "C4-budget",
        }
    }
    fn interpolates(self) -> bool {
        matches!(self, Arm::C3)
    }
    fn wants_shadow(self) -> bool {
        matches!(self, Arm::C2 | Arm::C4)
    }
}

struct Ctx {
    c1: [u64; CELLS],
    sigma: u64,
    visits: u64,
    refined: bool,
    trial_parent: f64,
    trial_sub: f64,
    rows: HashMap<u8, Box<[u64; CELLS]>>, // C1/C3 fresh rows post-promotion
}

struct Walker {
    arm: Arm,
    ctxs: HashMap<u8, Ctx>,
    shadow: HashMap<(u8, u8), Box<[u64; CELLS]>>, // C2/C4 trial rows
    promoted: u64,
}

impl Walker {
    fn new(arm: Arm) -> Self {
        Walker {
            arm,
            ctxs: HashMap::new(),
            shadow: HashMap::new(),
            promoted: 0,
        }
    }

    fn ctx(&mut self, c: u8) -> &mut Ctx {
        self.ctxs.entry(c).or_insert(Ctx {
            c1: [1; CELLS],
            sigma: 0,
            visits: 0,
            refined: false,
            trial_parent: 0.0,
            trial_sub: 0.0,
            rows: HashMap::new(),
        })
    }

    /// The arm's vector at (c, prev2) from the CURRENT causal state.
    fn pv_at(&self, c: u8, prev2: u8) -> [u32; CELLS] {
        let t = &self.ctxs[&c];
        let parent = kt_pv(&raw_of(&t.c1));
        let refined = t.refined && self.arm != Arm::C0;
        if !refined {
            return parent;
        }
        let row = match self.arm {
            Arm::C1 | Arm::C3 => t.rows.get(&prev2),
            _ => self.shadow.get(&(c, prev2)),
        };
        let sub_raw = match row {
            Some(r) => **r,
            None => [1; CELLS],
        };
        let sub_pv = kt_pv(&raw_of(&sub_raw));
        if self.arm.interpolates() {
            chain_mix(sub_raw.iter().sum::<u64>(), BETA, &sub_pv, &parent)
        } else {
            sub_pv
        }
    }
}

/// One mirrored pass (encode with assertions on the decode mirror).
/// Returns (wire, preq, promotions, refined_ctxs, model_bytes, cold).
fn run_arm(label: &str, data: &[u8], arm: Arm) -> (usize, f64, u64, u64, u64, u64) {
    let mut w = Walker::new(arm);
    let mut enc = DefaultRangeEncoder::new();
    let mut prev: Option<u8> = None;
    let mut prev2: u8 = 0;
    let mut preq = 0.0f64;
    let mut cold = 0u64;

    for (i, &b) in data.iter().enumerate() {
        if i == 0 {
            preq += 8.0; // o0 uniform, identical across arms
            let model =
                ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                    vec![(SCALE / CELLS as u64) as u32; CELLS],
                    false,
                )
                .expect("model");
            enc.encode_symbols(std::iter::once((usize::from(b), &model)))
                .expect("enc");
            prev = Some(b);
            continue;
        }
        let c = prev.expect("prev");
        w.ctx(c); // ensure the shared state exists
                  // 1. causal trigger decision from SHARED state only
        {
            let t = w.ctxs.get(&c).expect("ctx");
            let promote = match arm {
                Arm::C0 => false,
                Arm::C1 | Arm::C3 => !t.refined && t.sigma >= TAU,
                Arm::C2 | Arm::C4 => {
                    t.visits >= GAIN_MIN
                        && t.trial_sub < t.trial_parent
                        && (arm == Arm::C2 || w.promoted < CAP)
                }
            };
            if promote {
                let t = w.ctx(c);
                t.refined = true;
                w.promoted += 1;
            }
        }
        // 2. price
        let vec = w.pv_at(c, prev2);
        let bits = bits_of(&vec, b);
        preq += bits;
        let refined = w.ctxs[&c].refined;
        if bits > 7.5 && refined {
            cold += 1;
        }
        let model =
            ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                vec.to_vec(), false,
            )
            .expect("model");
        enc.encode_symbols(std::iter::once((usize::from(b), &model)))
            .expect("enc");
        // 3. update (identical in encode and decode)
        let parent_pv = kt_pv(&raw_of(&w.ctxs[&c].c1));
        let parent_b = bits_of(&parent_pv, b);
        let sub_trial_raw: [u64; CELLS] = match w.shadow.get(&(c, prev2)) {
            Some(r) => **r,
            None => [1; CELLS],
        };
        let sub_trial_pv = kt_pv(&raw_of(&sub_trial_raw));
        let sub_b = if arm.wants_shadow() {
            if arm.interpolates() {
                bits_of(
                    &chain_mix(
                        sub_trial_raw.iter().sum::<u64>(),
                        BETA,
                        &sub_trial_pv,
                        &parent_pv,
                    ),
                    b,
                )
            } else {
                bits_of(&sub_trial_pv, b)
            }
        } else {
            parent_b
        };
        {
            let t = w.ctx(c);
            t.visits += 1;
            t.sigma += 1;
            t.trial_parent += parent_b;
            t.trial_sub += sub_b;
            t.c1[usize::from(b)] += 1;
            if t.refined && arm != Arm::C0 {
                if arm.wants_shadow() {
                    // pricing row lives in the shadow (kept since trial)
                } else {
                    let r = t.rows.entry(prev2).or_insert_with(|| Box::new([1; CELLS]));
                    r[usize::from(b)] += 1;
                }
            }
        }
        if arm.wants_shadow() {
            let r = w
                .shadow
                .entry((c, prev2))
                .or_insert_with(|| Box::new([1; CELLS]));
            r[usize::from(b)] += 1;
        }
        prev2 = c;
        prev = Some(b);
    }
    let words = enc.into_compressed().expect("seal");
    let wire = 8 + 4 * words.len();

    // decode mirror
    let mut d = Walker::new(arm);
    let mut dec = DefaultRangeDecoder::from_compressed(&words).expect("open");
    let mut dprev: Option<u8> = None;
    let mut dprev2: u8 = 0;
    for (i, &b) in data.iter().enumerate() {
        if i == 0 {
            let model =
                ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                    vec![(SCALE / CELLS as u64) as u32; CELLS],
                    false,
                )
                .expect("model");
            let s = dec
                .decode_symbols(std::iter::once(&model))
                .next()
                .expect("exhausted")
                .expect("symbol");
            assert_eq!(usize::from(b), s, "G-identity {label} sym 0");
            dprev = Some(b);
            continue;
        }
        let c = dprev.expect("prev");
        d.ctx(c); // ensure the shared state exists
        {
            let t = d.ctxs.get(&c).expect("ctx");
            let promote = match arm {
                Arm::C0 => false,
                Arm::C1 | Arm::C3 => !t.refined && t.sigma >= TAU,
                Arm::C2 | Arm::C4 => {
                    t.visits >= GAIN_MIN
                        && t.trial_sub < t.trial_parent
                        && (arm == Arm::C2 || d.promoted < CAP)
                }
            };
            if promote {
                let t = d.ctx(c);
                t.refined = true;
                d.promoted += 1;
            }
        }
        let pv = d.pv_at(c, dprev2);
        let model =
            ContiguousCategoricalEntropyModel::<u32, Vec<u32>, 24>::from_nonzero_fixed_point_probabilities(
                pv.to_vec(), false,
            )
            .expect("model");
        let s = dec
            .decode_symbols(std::iter::once(&model))
            .next()
            .expect("exhausted")
            .expect("symbol");
        assert_eq!(
            usize::from(b),
            s,
            "G-identity {label} {} sym {i}",
            arm.label()
        );
        let parent_pv = kt_pv(&raw_of(&d.ctxs[&c].c1));
        let parent_b = bits_of(&parent_pv, b);
        let sub_trial_raw: [u64; CELLS] = match d.shadow.get(&(c, dprev2)) {
            Some(r) => **r,
            None => [1; CELLS],
        };
        let sub_trial_pv = kt_pv(&raw_of(&sub_trial_raw));
        let sub_b = if arm.wants_shadow() {
            if arm.interpolates() {
                bits_of(
                    &chain_mix(
                        sub_trial_raw.iter().sum::<u64>(),
                        BETA,
                        &sub_trial_pv,
                        &parent_pv,
                    ),
                    b,
                )
            } else {
                bits_of(&sub_trial_pv, b)
            }
        } else {
            parent_b
        };
        {
            let t = d.ctx(c);
            t.visits += 1;
            t.sigma += 1;
            t.trial_parent += parent_b;
            t.trial_sub += sub_b;
            t.c1[usize::from(b)] += 1;
            if t.refined && arm != Arm::C0 && !arm.wants_shadow() {
                let r = t.rows.entry(dprev2).or_insert_with(|| Box::new([1; CELLS]));
                r[usize::from(b)] += 1;
            }
        }
        if arm.wants_shadow() {
            let r = d
                .shadow
                .entry((c, dprev2))
                .or_insert_with(|| Box::new([1; CELLS]));
            r[usize::from(b)] += 1;
        }
        dprev2 = c;
        dprev = Some(b);
    }
    assert_eq!(
        w.promoted,
        d.promoted,
        "trigger sync {label} {}",
        arm.label()
    );
    let refined_ctxs = w.ctxs.values().filter(|t| t.refined).count() as u64;
    let mut model_bytes = w.shadow.len() as u64 * ROW_BYTES;
    if !arm.wants_shadow() {
        model_bytes = w
            .ctxs
            .values()
            .filter(|t| t.refined)
            .map(|t| t.rows.len() as u64)
            .sum::<u64>()
            * ROW_BYTES;
    }
    (wire, preq, w.promoted, refined_ctxs, model_bytes, cold)
}

/// C5 retrospective oracle: every symbol priced from FINAL tables
/// (o2 row mixed with the final o1 table; diagnostic only).
fn oracle(data: &[u8]) -> f64 {
    let mut c1: HashMap<u8, [u64; CELLS]> = HashMap::new();
    let mut rows: HashMap<(u8, u8), [u64; CELLS]> = HashMap::new();
    let mut prev: Option<u8> = None;
    let mut prev2: u8 = 0;
    for &b in data.iter() {
        if let Some(c) = prev {
            c1.entry(c).or_insert([1; CELLS])[usize::from(b)] += 1;
            rows.entry((c, prev2)).or_insert([1; CELLS])[usize::from(b)] += 1;
        }
        prev2 = prev.unwrap_or(0);
        prev = Some(b);
    }
    let mut total = 0.0f64;
    let mut prev: Option<u8> = None;
    let mut prev2: u8 = 0;
    for (i, &b) in data.iter().enumerate() {
        if i == 0 {
            total += 8.0;
            prev = Some(b);
            continue;
        }
        let c = prev.expect("prev");
        let parent = kt_pv(&raw_of(&c1[&c]));
        let pv = match rows.get(&(c, prev2)) {
            Some(r) => {
                let sub_raw = raw_of(r);
                chain_mix(sub_raw.iter().sum::<u64>(), BETA, &kt_pv(&sub_raw), &parent)
            }
            None => parent,
        };
        total += bits_of(&pv, b);
        prev2 = c;
        prev = Some(b);
    }
    total
}

fn controls() -> Vec<(String, [f64; 5])> {
    let mut st = 0x243f6a8885a308d3u64;
    let mut rnd = Vec::with_capacity(65_536);
    for _ in 0..65_536 {
        st ^= st << 13;
        st ^= st >> 7;
        st ^= st << 17;
        rnd.push((st >> 24) as u8);
    }
    let cst = vec![0x51u8; 65_536];
    let mut out = Vec::new();
    for (name, data, tol) in [("random", &rnd[..], 0.02), ("constant", &cst[..], 0.01)] {
        let mut vals = [0.0f64; 5];
        for (k, arm) in [Arm::C0, Arm::C1, Arm::C2, Arm::C3, Arm::C4]
            .iter()
            .enumerate()
        {
            let (_, preq, _, _, _, _) = run_arm(name, data, *arm);
            vals[k] = preq / 65_536.0;
        }
        for k in 1..5 {
            assert!(
                vals[k] <= vals[0] + tol,
                "control regression {name} arm {k}: {:.4} vs C0 {:.4}",
                vals[k],
                vals[0],
            );
        }
        out.push((name.to_string(), vals));
    }
    out
}

#[test]
fn ltcb_3_selective() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let dev: [(&str, &str); 5] = [
        ("LICENSE", "LICENSE"),
        ("README.md", "README.md"),
        ("Cargo.toml", "Cargo.toml"),
        ("CHANGELOG.md", "CHANGELOG.md"),
        ("ltcb0-protocol", "docs/mnf-ltcb-0-protocol.md"),
    ];
    let heldout: [(&str, &str); 3] = [
        (
            "ho-dataclasses",
            "tests/fixtures-text/ltcb3-ho-dataclasses-3.14.py",
        ),
        ("ho-inspect", "tests/fixtures-text/ltcb3-ho-inspect-3.14.py"),
        ("ho-typing", "tests/fixtures-text/ltcb3-ho-typing-3.14.py"),
    ];
    println!("== zero-information controls (every arm vs C0) ==");
    for (name, vals) in controls() {
        println!(
            "ltcb3 control {name}: C0 {:.3} | C1 {:.3} | C2 {:.3} | C3 {:.3} | C4 {:.3} b/sym",
            vals[0], vals[1], vals[2], vals[3], vals[4]
        );
    }
    let arms = [Arm::C0, Arm::C1, Arm::C2, Arm::C3, Arm::C4];
    let mut csv = String::from(
        "pop,file,arm,preq_bits,wire_bytes,promotions,refined_ctxs,model_bytes,cold\n",
    );
    let mut totals: HashMap<&'static str, u64> = HashMap::new();
    println!("== development (causal selection; trigger side-channel 0 bits) ==");
    for (name, rel) in dev {
        let data = std::fs::read(std::path::Path::new(manifest).join(rel)).expect("dev file");
        println!(
            "ltcb3 {name}: {} bytes | C5-oracle (diagnostic) {:.4} b/sym",
            data.len(),
            oracle(&data) / data.len() as f64
        );
        for arm in arms {
            let (wire, preq, prom, refd, model, cold) = run_arm(name, &data, arm);
            println!(
                "ltcb3 {name} {}: wire {wire} | preq {:.3} b/sym | promotions {prom} | refined {refd} | model {} KiB | cold {cold}",
                arm.label(),
                preq / data.len() as f64,
                model / 1024
            );
            *totals.entry(arm.label()).or_default() += wire as u64;
            csv.push_str(&format!(
                "dev,{name},{},{:.3},{},{},{},{},{}\n",
                arm.label(),
                preq,
                wire,
                prom,
                refd,
                model,
                cold
            ));
        }
    }
    let c0_wire = totals["C0"];
    let mut ranked: Vec<(&'static str, u64)> = totals.iter().map(|(k, &w)| (*k, w)).collect();
    ranked.sort_by_key(|&(_, w)| w);
    for (k, w) in &ranked {
        println!(
            "ltcb3 dev total {k}: wire {w} ({:+.2}% vs C0)",
            100.0 * (*w as f64 / c0_wire as f64 - 1.0)
        );
    }
    let winner = ranked[0].0;
    let win_share = ranked[0].1 as f64 / c0_wire as f64 - 1.0;
    println!(
        "FROZEN WINNER: {winner} ({:+.2}% vs C0 on dev)",
        100.0 * win_share
    );
    let winner_arm = arms
        .iter()
        .copied()
        .find(|a| a.label() == winner)
        .expect("arm");
    let mut ho_rows: Vec<f64> = Vec::new();
    if win_share < 0.0 {
        println!("== held-out (frozen winner + C0, measured once) ==");
        for (name, rel) in heldout {
            let data = std::fs::read(std::path::Path::new(manifest).join(rel)).expect("ho file");
            let (rw, r0) = (
                run_arm(name, &data, winner_arm),
                run_arm(name, &data, Arm::C0),
            );
            let d = 100.0 * (rw.0 as f64 / r0.0 as f64 - 1.0);
            println!(
                "ltcb3 heldout {name} ({} bytes): {} {} vs C0 {} ({d:+.1}%) | promotions {} | cold {}",
                data.len(),
                winner,
                rw.0,
                r0.0,
                rw.2,
                rw.5
            );
            ho_rows.push(d);
            csv.push_str(&format!(
                "heldout,{name},{},{:.3},{},{},{},{},{}\nheldout,{name},C0,{:.3},{},{},{},{},{}\n",
                winner_arm.label(),
                rw.1,
                rw.0,
                rw.2,
                rw.3,
                rw.4,
                rw.5,
                r0.1,
                r0.0,
                r0.2,
                r0.3,
                r0.4,
                r0.5
            ));
        }
    } else {
        println!("(winner did not beat C0 on dev; held-out skipped per protocol §0)");
    }
    let savings_ok = win_share <= -0.005;
    let ho_mean = if ho_rows.is_empty() {
        f64::NAN
    } else {
        ho_rows.iter().sum::<f64>() / ho_rows.len() as f64
    };
    let ho_pos = ho_rows.iter().filter(|&&d| d < 0.0).count();
    println!(
        "ltcb3 acceptance: dev saving {:+.2}% (need <= -0.5%) {} | heldout mean {:+.2}% | heldout files < C0 {ho_pos}/{}",
        100.0 * win_share,
        savings_ok,
        ho_mean,
        ho_rows.len()
    );
    if let Ok(p) = std::env::var("MNF_LTCB3_OUT") {
        std::fs::write(&p, csv).expect("csv");
        println!("LTCB3-WRITTEN {p}");
    }
    println!("LTCB3-OK");
}
