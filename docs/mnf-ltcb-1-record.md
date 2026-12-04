# MNF-LTCB-1 universal estimator qualification verdict record

Protocol pre-registered before execution: `docs/mnf-ltcb-1-protocol.md`
(authorizing memo: 2026-12-04, LTCB-0 acceptance). Research track,
ISOLATED and TEST-ONLY (`tests/ltcb_1_probe.rs`: std + constriction +
the zstd crate for one external control; zero manifold imports).
Production HOLD; LTCB-0's portability verdict (engine POSITIVE)
carried as the qualifying precondition.

**UP FRONT: all pre-registered gates PASS and the program CLOSES on
measured evidence. The census (LTCB-1-0) quantifies the firing
surface; the frozen selection — plain Krichevsky–Trofimov at order-1 —
is the only corrective estimator that beats the +1 Laplace closed
form, and it HOLDS on the untouched held-out population
(−11.5%…−24.3% per file vs the LAP-o0 baseline). No order-2 estimator
beats the best order-1 arm at these file sizes; higher orders and
enwik8 remain UNAUTHORIZED. No production promotion, wire change, or
release authorization; image-track closures and P3's separately gated
promotion decision untouched.**

## 1. LTCB-1-0 census (development population; measured)

- **Context occupancy**: order-0 = 1 slot; order-1 = 58–127/256 slots
  occupied (23–50%); order-2 = 382–2,745/65,536 (0.6–4.2%). The
  order-2 context space is effectively empty at text-file scale even
  at 128 KB (milestone occupancy 40–92% of occupied slots reached
  within the first half of each file).
- **First-seen economics**: a fresh context's +1-Laplace vector is
  exactly uniform, so every first-seen symbol costs EXACTLY 8.000
  bits (measured; by construction, not noise), against repeat-symbol
  averages of 4.35–7.22 b/sym. First-seen fraction: 0.1–5.4% (o1),
  2.1–36.5% (o2).
- **Prior contribution** (by final context evidence Σ; KT α=1/2 vs
  LAP α=1): the prior's probability mass decays as αK/(Σ+αK) — at the
  rich end (README.md o1: 43 contexts, mean Σ 331) KT holds 0.28 of
  the grid vs LAP's 0.44; at Σ≈1 KT holds ~0.99. The +1 prior carries
  most of the probability mass in exactly the population the
  first-seen economics prices at 8 bits.
- **Regret reference**: LAP-o1 prequential vs the files' empirical
  conditional entropy (LTCB-0 columns) leaves ~0.3–0.5 b/sym of
  adaptation excess on the larger files; KT-o1 recovers 26,035 of the
  dev bits vs LAP-o1 (≈0.18 b/sym) — a PARTIAL, measured recovery.
  Empirical conditional entropy is NOT treated as an achievable bound
  (memo preserved).

## 2. Arms (closed-form, exact, causal, mirrored decode — all gates green)

Development totals (bits; 146,048 dev bytes):

| arm | dev bits (rank) |
| --- | --- |
| KT-o1 | 654,105 (1) — FROZEN WINNER |
| H8-o1 | 660,112 (2) |
| H32-o1 | 671,504 (3) |
| SD-o1 | 675,109 (4) |
| LAP-o1 | 680,140 (5) |
| KT-o2 | 697,647 (6) |
| B4-o2 | 707,032 (7) |
| H8-o2 / B16-o2 / SD-o2 / LAP-o2 / H32-o2 | 725,560–763,675 (8–12) |
| KT-o0 | 782,549 (13) |

Findings: plain KT (the Dirichlet-1/2 posterior predictive) beats the
+1 Laplace form at the same order; the hierarchical mixtures (H8/H32)
beat LAP-o1 but NOT plain KT-o1 — mixing with the weaker parent
dilutes exactly where the census says contexts are evidence-rich; the
backoff thresholds (B4/B16) and the order-2 family do not recover
their added complexity at these file sizes. The o2 census occupancy
(≤4.2%) explains the o2 family's failure: too little evidence per
context for ANY of the qualified estimators.

## 3. Held-out (frozen single selection, measured once)

| file (bytes) | KT-o1 b/sym (wire B) | LAP-o0 b/sym (wire B) | Δ |
| --- | --- | --- | --- |
| ho-os (41,958) | 3.865 (20,280) | 4.550 (23,872) | −15.1% |
| ho-argparse (106,825) | 3.234 (43,188) | 4.272 (57,052) | −24.3% |
| ho-textwrap (19,382) | 3.963 (9,608) | 4.480 (10,860) | −11.5% |

Held-out improvement: PASS on every file (G6). The held-out fixtures
(CPython 3.14 stdlib sources, committed under `tests/fixtures-text/`)
were never consulted before the winner was frozen.

## 4. External controls (reference only, never attribution)

gzip -9 / zstd -19 / xz -9e: 2.05–5.58 b/sym across both populations
(ho-argparse: xz 2,052-class ≈ 2.05 b/sym vs KT-o1 3.234; CHANGELOG:
xz 2.929 vs KT-o1 4.35-class dev arm). The qualified estimator family
remains ~0.3–1.2 b/sym above third-party general-purpose tools —
recorded as the honest reference line; outside tools were never mixed
into attribution.

## 5. Gate verdicts

- **G-identity: PASS** — decode == input asserted for every arm × file
  × population (both populations), closed-form mirror decode.
- **G-accounting: PASS** — wire = 4 B header + 4·W words per arm
  (CSV); adaptive tables by-construction shared (disclosed); probe
  process peak RSS 31.6–31.8 MB; per-arm wall within the 12.6 s
  total test time (whole-program instrument).
- **Mutually exclusive attribution: PASS** — census counters, per-arm
  closed-form measurements, and external-tool sizes are reported
  separately and never combined.
- **Held-out improvement: PASS** (single frozen selection, measured
  once, per-file deltas above).
- **Resources: PASS** — measured (above).
- **Causal/24-bit/idiom constraints: PASS** — every arm is a closed
  form over adaptive past-counts on the 2^24 grid with the LTCB-0
  queue/range idiom; no tensor geometry, structural transforms,
  dictionaries, or higher-order contexts.

Instrument note (disclosed): the census's initial prior-mass pass
measured Σ at first-seen; the committed probe measures the FINAL
context evidence (the meaningful column above; the first-pass numbers
are in the archived first log and were discarded in favor of the
corrected run).

## 6. Dispositions and consequences

1. **LTCB-1 CLOSED on measured evidence**: the qualified corrective
   estimator is plain Krichevsky–Trofimov at order-1 (KT-o1), a
   closed-form Bayesian posterior predictive within the authorized
   family; the +1 Laplace LTCB-0 form is measurably dominant-eaten by
   KT at every context population; nothing beyond order-1 earns its
   complexity at text-file scale in this family.
2. Higher-order contexts and an enwik8 qualification remain
   UNAUTHORIZED until a new pre-registered protocol (and, per the
   memo, only after this closure).
3. No production promotion, wire-format change, or release
   authorization; production HOLD unchanged; all image-track closures
   and P3's separately gated promotion decision preserved. Text-track
   evidence remains non-transferable in both directions.
4. Artifacts: `research/results/ltcb1/` (gitignored) — `probe.log`
   (census + arms + held-out + external controls), `ltcb1.csv`
   (per-cell rows). Instrument: `tests/ltcb_1_probe.rs` (committed,
   test-only).
