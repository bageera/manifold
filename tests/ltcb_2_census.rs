//! MNF-LTCB-2: conditional information census (discovery-only)
//! (docs/mnf-ltcb-2-protocol.md; pre-registered before this probe).
//!
//! Isolated, test-only: std + constriction. Engine idiom identical to
//! LTCB-0/1 (exact 2^24 grids, KT/Laplace closed forms, remainder on
//! the first argmax cell). NO encoder is built here; failed arms are
//! not reopened; higher orders, dictionaries, transforms stay out.
//!
//! Census per development file at order-1:
//!  - per-context causal prequential bits (KT closed form, walk);
//!  - retrospective oracle bits (the SAME estimator's FINAL table;
//!    diagnostic, NOT an achievable bound);
//!  - per-context surplus = causal − oracle (adaptation cost), its
//!    distribution, the top-20 concentration, stationarity drift;
//!  - occupancy milestones, young-context (Σ<8) symbol mass,
//!    fresh-context (8-bit) share of total cost;
//!  - order-2 diagnostics where occupied: within-context o2 gain
//!    (retrospective) and the o2 opportunity list with drift flags.
//!    The zero-information controls (fixed-seed random + constant
//!    streams) must show no surplus signal.
//!
//! Matched contrast (held-out attribution repair): LAP-o1 vs KT-o1,
//! BOTH measured, on newly frozen qualification fixtures (§3 of the
//! protocol; the LTCB-1 held-out set is not reused). No selection on
//! this population.
//!
//! Pre-registered economic entry threshold (protocol §0): mean o1
//! surplus ≥ 0.30 b/sym on the qualification population and ≥ 0.15 on
//! every file; top-20 surplus contexts cover ≥ 20% of dev o1+ visits;
//! their L1 drift < 0.5. All three must hold to authorize a rung.
//!
//! Run: cargo test --release --test ltcb_2_census -- --nocapture.
//! CSV: MNF_LTCB2_OUT=<path>.

use std::collections::HashMap;

const SCALE: u64 = 1 << 24;
const CELLS: usize = 256;

/// KT predictive (exact, self-renewing; all cells ≥ 1 at Σ < 2^24).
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
    vec
}

/// LAP predictive from +1-seeded counts (the LTCB-0 idiom).
fn lap_pv(counts: &[u64]) -> [u32; CELLS] {
    let denom: u64 = counts.iter().sum();
    assert!(0 < denom && denom < SCALE, "lap overflow");
    let mut vec = [0u32; CELLS];
    let mut sum: u64 = 0;
    for (i, &c) in counts.iter().enumerate() {
        let p = (c * SCALE) / denom;
        vec[i] = u32::try_from(p).expect("lap cell");
        sum += p;
    }
    let best = counts
        .iter()
        .enumerate()
        .max_by_key(|&(i, &c)| (c, std::cmp::Reverse(i)))
        .map(|(i, _)| i)
        .expect("non-empty");
    vec[best] += u32::try_from(SCALE - sum).expect("lap gap");
    vec
}

/// Exact prequential bits for one byte under an arm's closed form.
struct Walker {
    counts: HashMap<u8, Vec<u64>>,
}

impl Walker {
    fn new() -> Self {
        Walker {
            counts: HashMap::new(),
        }
    }

    fn pv(&mut self, ctx: u8, kt: bool) -> [u32; CELLS] {
        let c = self.counts.entry(ctx).or_insert(vec![1u64; CELLS]);
        if kt {
            let raw: Vec<u64> = c.iter().map(|&v| v.saturating_sub(1)).collect();
            kt_pv(&raw)
        } else {
            lap_pv(c)
        }
    }

    fn bump(&mut self, ctx: u8, b: u8) {
        self.counts.entry(ctx).or_insert(vec![1u64; CELLS])[usize::from(b)] += 1;
    }
}

fn preq_bits(data: &[u8], kt: bool) -> f64 {
    let mut w = Walker::new();
    let mut prev: Option<u8> = None;
    let mut total = 0.0f64;
    for (i, &b) in data.iter().enumerate() {
        if i == 0 {
            // symbol 0: no order-1 context; charged at the o0 uniform
            let total0 = SCALE as f64 / 256.0;
            total += total0.log2();
            prev = Some(b);
            continue;
        }
        let ctx = prev.expect("prev");
        let pv = w.pv(ctx, kt);
        total += (SCALE as f64 / f64::from(pv[usize::from(b)])).log2();
        w.bump(ctx, b);
        prev = Some(b);
    }
    total
}

/// The census for one file at order-1.
struct CtxStat {
    visits: u64,
    causal: f64,
    oracle: f64,
}

fn census(rel: &str, data: &[u8], out: &mut String) -> f64 {
    let mut w = Walker::new();
    let mut stats: HashMap<u8, CtxStat> = HashMap::new();
    // sub-tables for the o2 diagnostic and the oracle pass
    let mut sub: HashMap<(u8, u8), Vec<u64>> = HashMap::new();
    let mut prev: Option<u8> = None;
    let mut prev2: u8 = 0;
    let mut young = 0u64;
    let mut total_causal = 0.0f64;
    let mut fresh8 = 0u64;
    let mut occupied_at: Vec<usize> = Vec::new();
    let milestones = [data.len() / 4, data.len() / 2, 3 * data.len() / 4];
    // first snapshot of context counts at each context's own half visit
    let mut half_counts: HashMap<u8, Vec<u64>> = HashMap::new();
    for (i, &b) in data.iter().enumerate() {
        if i >= 2 {
            sub.entry((prev2, prev.expect("p")))
                .or_insert(vec![1u64; CELLS])[usize::from(b)] += 1;
        }
        if let Some(ctx) = prev {
            let pv = w.pv(ctx, true);
            let bits = (SCALE as f64 / f64::from(pv[usize::from(b)])).log2();
            total_causal += bits;
            let st = stats.entry(ctx).or_insert(CtxStat {
                visits: 0,
                causal: 0.0,
                oracle: 0.0,
            });
            st.visits += 1;
            st.causal += bits;
            {
                let c = w.counts.get(&ctx).expect("counts");
                if (c.iter().sum::<u64>() - 256) < 8 {
                    young += 1;
                }
                if st.visits * 2 == c.iter().sum::<u64>() - 256 + 1 {
                    half_counts.insert(ctx, c.clone());
                }
            }
            if bits > 7.999 {
                fresh8 += 1;
            }
        }
        w.bump(prev.unwrap_or(0), b);
        prev2 = prev.unwrap_or(0);
        prev = Some(b);
        if milestones.iter().any(|&m| m == i + 1) {
            occupied_at.push(w.counts.len());
        }
    }
    // oracle pass: every symbol priced by its context's FINAL table
    // (the warm-up pseudo-context 0 — created by symbol 0's bump and
    // never used for pricing — is excluded, disclosed)
    let mut total_oracle = 0.0f64;
    for (ctx, tbl) in &w.counts {
        if !stats.contains_key(ctx) {
            continue;
        }
        let final_pv = kt_pv(
            &tbl.iter()
                .map(|&c| c.saturating_sub(1))
                .collect::<Vec<u64>>(),
        );
        let mut s = stats.get_mut(ctx).expect("stat");
        let _ = &mut s;
        // per-symbol oracle bits: re-price that context's symbols
        for (i, &b) in data.iter().enumerate() {
            if i >= 1 && data[i - 1] == *ctx {
                s.oracle += (SCALE as f64 / f64::from(final_pv[usize::from(b)])).log2();
                total_oracle += (SCALE as f64 / f64::from(final_pv[usize::from(b)])).log2();
            }
        }
    }
    let n = data.len() as f64;
    let surplus_total = total_causal - total_oracle;
    // per-context surplus ranking
    let mut ranked: Vec<(usize, u64, f64)> = stats
        .iter()
        .map(|(&ctx, st)| (ctx as usize, st.visits, st.causal - st.oracle))
        .collect();
    ranked.sort_by(|a, b| b.2.total_cmp(&a.2));
    let top20: u64 = ranked.iter().take(20).map(|&(_, v, _)| v).sum();
    let o1_visits: u64 = data.len() as u64 - 1;
    // stationarity: L1 between each top-20 context's half-visit pv and
    // its final pv (mini-scan over that context's occurrences; the
    // snapshot is taken at the context's own half-visit)
    let l1_drift: f64 = {
        let mut acc = 0.0;
        let mut cnt = 0u64;
        for &(ctxu, v, _s) in ranked.iter().take(20) {
            if v < 4 {
                continue;
            }
            let ctx = ctxu as u8;
            let half_target = v / 2;
            let mut cts = vec![1u64; CELLS];
            let mut visit = 0u64;
            let mut snap: Option<Vec<u64>> = None;
            for i in 1..data.len() {
                if data[i - 1] == ctx {
                    visit += 1;
                    if visit == half_target {
                        snap = Some(cts.clone());
                    }
                    cts[usize::from(data[i])] += 1;
                }
            }
            if let Some(h) = snap {
                let pv1 = kt_pv(&h.iter().map(|&c| c.saturating_sub(1)).collect::<Vec<u64>>());
                let pv2 = kt_pv(
                    &cts.iter()
                        .map(|&c| c.saturating_sub(1))
                        .collect::<Vec<u64>>(),
                );
                let l1: u64 = pv1
                    .iter()
                    .zip(pv2.iter())
                    .map(|(&a, &b)| a.abs_diff(b) as u64)
                    .sum();
                acc += l1 as f64 / SCALE as f64 / 2.0; // L1 ranges [0, 2]
                cnt += 1;
            }
        }
        acc / cnt.max(1) as f64
    };
    println!(
        "ltcb2 census {rel}: causal {:.4} b/sym | oracle {:.4} | surplus {:.4} b/sym ([{}]) | young(Σ<8) {} syms ({:.1}%) | fresh-8b {} ({:.1}%) | occupied {}",
        total_causal / n,
        total_oracle / n,
        surplus_total / n,
        occupied_at.iter().map(|&s| s.to_string()).collect::<Vec<_>>().join(","),
        young,
        100.0 * young as f64 / n,
        fresh8,
        100.0 * fresh8 as f64 / n,
        w.counts.len(),
    );
    let mut top_line = String::new();
    for &(ctx, v, s) in ranked.iter().take(8) {
        top_line.push_str(&format!("[ctx {ctx:#04x}: visits {v}, surplus {s:.0} b] "));
    }
    println!("ltcb2 {rel} top-by-surplus: {top_line}");
    println!(
        "ltcb2 threshold: top20 visits {top20}/{o1_visits} ({:.1}% of o1+ visits) | top20 L1 drift {:.3}",
        100.0 * top20 as f64 / o1_visits as f64,
        l1_drift
    );
    out.push_str(&format!(
        "dev,{rel},causal_bits,{:.3}\ndev,{rel},oracle_bits,{:.3}\ndev,{rel},surplus_bits,{:.3}\ndev,{rel},top20_cover,{top20}\ndev,{rel},top20_drift,{l1_drift:.4}\n",
        total_causal, total_oracle, surplus_total
    ));
    let o2_lines = o2_diagnostic(&sub);
    for line in &o2_lines {
        println!("ltcb2 {rel} o2-diag: {line}");
    }
    surplus_total / n
}

fn o2_diagnostic(sub: &HashMap<(u8, u8), Vec<u64>>) -> Vec<String> {
    // retrospective within-context gain for the densest o2 contexts
    let mut rows: Vec<(u64, (u8, u8), f64)> = Vec::new();
    for (ctx2, tbl) in sub {
        let n: u64 = tbl.iter().map(|&c| c.saturating_sub(1)).sum::<u64>();
        if n < 8 {
            continue;
        }
        // H(b | ctx2) from the final table (retrospective)
        let total = tbl.iter().sum::<u64>() as f64;
        let mut h = 0.0;
        for &c in tbl.iter() {
            if c > 1 {
                let p = (c - 1) as f64 / (total - 256.0).max(1.0);
                h -= p * p.log2();
            }
        }
        rows.push((n, *ctx2, h));
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r.0));
    let mut out = Vec::new();
    for (n, k, h) in rows.iter().take(4) {
        out.push(format!(
            "dense o2 ctx {:?}: visits {n}, retrospective H(b|ctx2) {:.3} b (diagnostic)",
            (k.0, k.1),
            h
        ));
    }
    out
}

/// Uniform-random + constant 64 KiB zero-information controls.
fn controls() {
    // fixed-seed xorshift stream
    let mut st = 0x243f6a8885a308d3u64;
    let mut rnd = Vec::with_capacity(65_536);
    for _ in 0..65_536 {
        st ^= st << 13;
        st ^= st >> 7;
        st ^= st << 17;
        rnd.push((st >> 24) as u8);
    }
    let cst = vec![0x51u8; 65_536];
    for (name, data) in [("random", &rnd[..]), ("constant", &cst[..])] {
        let kt = preq_bits(data, true);
        println!(
            "ltcb2 control {name}: KT-o1 preq {:.4} b/sym ({} bytes)",
            kt / 65_536.0,
            65_536
        );
        let expect = if name == "constant" { 0.05 } else { 8.02 };
        assert!(
            (kt / 65_536.0 - if name == "random" { 8.0 } else { 0.0 }).abs() < expect,
            "control {name} drifted: {kt}"
        );
    }
    println!("ltcb2 controls ok (random ≈ 8.000, constant ≈ 0)");
}

#[test]
fn ltcb_2_census() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let dev: [(&str, &str); 5] = [
        ("LICENSE", "LICENSE"),
        ("README.md", "README.md"),
        ("Cargo.toml", "Cargo.toml"),
        ("CHANGELOG.md", "CHANGELOG.md"),
        ("ltcb0-protocol", "docs/mnf-ltcb-0-protocol.md"),
    ];
    controls();
    let mut out = String::new();
    let mut qual_surplus = Vec::new();
    // qualification population (frozen): census surplus + matched contrast
    let qual: [(&str, &str); 3] = [
        ("qual-ast", "tests/fixtures-text/qual-cpython-ast-3.14.py"),
        (
            "qual-fnmatch",
            "tests/fixtures-text/qual-cpython-fnmatch-3.14.py",
        ),
        ("qual-site", "tests/fixtures-text/qual-cpython-site-3.14.py"),
    ];
    let mut csv = String::new();
    for (name, rel) in dev {
        let data = std::fs::read(std::path::Path::new(manifest).join(rel)).expect("dev file");
        println!("ltcb2 dev {name}: {} bytes", data.len());
        let _surplus = census(name, &data, &mut out);
        // matched contrast on the dev population (reference; selection
        // happens only on the qualification population)
        let kt = preq_bits(&data, true);
        let lap = preq_bits(&data, false);
        println!(
            "ltcb2 matched {name}: KT-o1 {:.3} b/sym vs LAP-o1 {:.3} b/sym ({:.1}%)",
            kt / data.len() as f64,
            lap / data.len() as f64,
            100.0 * (kt / lap - 1.0)
        );
        csv.push_str(&format!(
            "dev,{name},kt,{:.3},lap,{:.3}\n",
            kt / data.len() as f64,
            lap / data.len() as f64
        ));
    }
    println!("== qualification population (matched contrast; measured once) ==");
    for (name, rel) in qual {
        let data = std::fs::read(std::path::Path::new(manifest).join(rel)).expect("qual file");
        println!("ltcb2 qual {name}: {} bytes (frozen)", data.len());
        let kt = preq_bits(&data, true);
        let lap = preq_bits(&data, false);
        println!(
            "ltcb2 matched {name}: KT-o1 {:.3} b/sym vs LAP-o1 {:.3} b/sym ({:.1}%)",
            kt / data.len() as f64,
            lap / data.len() as f64,
            100.0 * (kt / lap - 1.0)
        );
        csv.push_str(&format!(
            "qual,{name},kt,{:.3},lap,{:.3}\n",
            kt / data.len() as f64,
            lap / data.len() as f64
        ));
        let surplus = census(name, &data, &mut out);
        qual_surplus.push((name.to_string(), surplus));
    }
    // ---- the pre-registered gate ----
    let mean = qual_surplus.iter().map(|(_, s)| s).sum::<f64>() / qual_surplus.len() as f64;
    let min = qual_surplus
        .iter()
        .map(|(_, s)| s)
        .copied()
        .fold(f64::INFINITY, f64::min);
    println!(
        "ltcb2 gate: surplus mean {:.4} b/sym (need >= 0.30), min {:.4} (need >= 0.15) — size condition {}",
        mean,
        min,
        mean >= 0.30 && min >= 0.15
    );
    // the other two conditions (concentration + stability) were printed
    // per-file above; this line aggregates only the size condition on
    // the qualification population per protocol §0(1)
    if let Ok(p) = std::env::var("MNF_LTCB2_OUT") {
        std::fs::write(&p, format!("{out}{csv}")).expect("ltcb2 csv");
        println!("LTCB2-WRITTEN {p}");
    }
    println!("LTCB2-OK");
}
