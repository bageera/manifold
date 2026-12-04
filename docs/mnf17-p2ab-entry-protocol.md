# MNF17-P2-A/B entry protocol — conditional-deficit audit + folded MNF-TG dispositions

Authorization basis: operator memo (2026-12-04, in-conversation). Proceed
MNF17-P2-A/B; do NOT instantiate a standalone MNF-TG series; discovery
first, model construction second; actual serialized savings determine
promotion. This document pre-registers the audit BEFORE its analysis.
The verdict record lands in `docs/mnf17-p2ab-audit-record.md`.

Scope: research only. Production wire, backends, portfolio: HOLD and
unchanged. All instruments env-gated `#[ignore]` in-crate. Existing
negative closures (HP1/HP2, HP8, BZ16, GSE gates, ID3, subspace,
dimensional fold) are preserved as written.

## Part 1 — folded MNF-TG dispositions (evidence-cited)

The memo's tensor-geometry proposal (TG0–TG9) is folded here rather than
spawned. Per-arm dispositions, each anchored to a committed record:

| Arm (proposed) | Disposition | Evidence (committed) |
| --- | --- | --- |
| TG0 tensor rank census of pixels | SUBSUMED into P2-A: any structural census runs on the pick's residual/certified-symbol structure (firing-surface-first, ADR-010.4), not raw pixel rank | `docs/subspace-v01.md` — learned PCA bases (k=1..16) 8,863–11,153 B vs MED+zlib 3,135 B; synthesis error inflates the coded residual +131–191%; the measured question is residual cost, not rank |
| TG1 spatial/channel/multiscale unfoldings | CLOSED (measured) — tensorization/reindexing of the axis order is a fold; folds are not a compression mechanism | `docs/dimensional-fold-probe.md` — reindexing 4–7x worse on depth-correlated content; 0.74x vs in-plane 0.55x on photo-like; path bits pure cost |
| TG2 exact integer tensor decomposition (+E) | CLOSED unless P2-AB names a firing surface — inherits the subspace knob: true cost is `L(E)` after synthesis, learned factors lose; wins in the decomposition family were repeat/phase detectors and alignment grammar, not rank | `docs/subspace-v01.md`, `docs/mnf10-g3-shared-model.md` (Arm D/E shared-template wins = grammar, not rank) |
| TG3 tensor-train structural encoding | same gate as TG2 (factor-form of TG2) | same records |
| TG4 factorized conditional probability tensors | ENTRY-GATED into this audit (Part 2). Prior measured facts it must respect: (a) HP1's conditional census measured cross-channel, extended-spatial, prediction-context/mode, and gradient-adjacent feature families at ZERO held-out gain (λ*=0), cross-class pooling transfers negatively; (b) HP8-BT2: factorized conditionals = identical entropy at production budgets (Q≥16), factorization per se buys no bytes — only precision-robustness below Q12; (c) HP8-P: wire bytes flat across precision | `docs/mnf-hp1-record.md`, `docs/mnf-hp2-record.md`, `docs/mnf-hp8-bt-record.md`, `docs/mnf-hp8-p-record.md` |
| TG5 tensor-based context sharing | ENTRY-GATED as A1–A3 of this audit. The measured incumbent: backend 7 (MNF16-X1-L) — 40 frozen contexts with lane-class children, zero transmission, corpus 810,816 → 768,303 B (−5.24%, 23/30 picks, 0 regressions), L1 +7.15% wire on every mix file + holdout +0.87% vs shuffled control negative | `docs/mnf16-x1l-record.md` |
| TG6 degeneration/reversible lifting | DEFERRED — no firing surface. Priors: delta chains lose to LZ wherever measured (depth-chain 1.04–1.78x; cryo-EM vertical-delta loses to plain zlib); correction/synthesis residuals consume decomposition savings | `docs/dimensional-fold-probe.md`, `docs/subspace-v01.md` |
| TG7–TG9 (backend composition, held-out wire validation, Rust qualification) | GATES inherit (below), exercised only on a surviving arm | — |
| MDL objective (G2) and attribution (G6) | ALREADY house rules; adopted unchanged (complete serialized accounting; never-worse selection; mutually exclusive attribution) | repo standing rules |

Central hypothesis of the memo ("tensor geometry exposes higher-order
conditional dependencies Manifold's existing entropy models cannot
economically represent"): the measured record already falsifies it for the
named dependency dimensions (HP1 λ*=0; factorization-no-op at Q≥16;
classes layer shipped). The unmeasured remainder is narrow and is
exactly what Part 2 audits: alternative CONDITIONING partitions of the
decoder-available state (backend-7 class composition, lane-child
interactions, within-class transition structure).

## Part 2 — pre-registered audit design

### Streams and baselines

- Population: the 30-file corpus of `research/results/hp1-native-traces/`
  (gitignored, regenerable via `mnf_hp1_census_dump`; ledger columns are
  the identity anchors). Each file's stream is the PRODUCTION pick's
  replay (`encode_mnf8_metrics`, Maximum); ideal-bit baseline per row =
  production P0 probability of the coded symbol.
- Mix-picked files (control=0) are the attribution population; files
  whose winning backend was zstd/zlib carry the backend-7
  statistical-family replay control (ledger `control=1`) and are
  reported separately, never folded into production attribution.
- Ledger cross-check (hard gate before any quote):
  Σ(24 − log2(py)) over a file's rows == its `a0_ideal_bits`, and the
  control=0 sum == the corpus mix model-cost anchor (583,366.1 B
  analogue).

### Context mirror (exactness gate)

`mix_ctx_key` (src/mix_coder.rs) is recomputed in Python from the coded
symbol sequence: bucket(prev) with bands {0;1-2;3-5;6-11;12-24;25-48;
49-96;97+}; backend 4: key = pb; backends 5/6/7: base = pb | (band2<<3)
with band2 = bucket(prev2) ≥ 3; backends 6/7 heavy band (pb == 7):
16 + band3 (band2 == 0) else 18 + band3, band3 = bucket(prev3) ≥ 3;
backend 7: ctx = base + 20 when the grammar class is 1 (LaneWalk),
else base. The Python mirror is validated against an in-crate env-gated
dump (`mnf17_p2ab::p2ab_ctx_dump`, the production walk itself) — the
agreement fraction over the validation rows must be EXACTLY 1.0 before
any corpus-scale number is quoted.

### Priority families (memo-ordered, decoder-accessible only)

- A1 backend-7 class composition — regroupings of the production
  context partition: base only, base × class, base × lane (≤ 40-table
  forms are wire-eligible candidates; larger forms labeled ORACLE-ONLY
  diagnostics).
- A2 lane-child interactions — within the class-1 population: lane
  differentiation and the cross-lane bytes (pa/pb) as further splits.
- A3 within-class transition sharing — class-run position
  (0/1/2/3+), distance since class transition, and the R9-B
  transition-window rows (≥ 1.5x cost density); sharing forms reuse the
  production tables plus SHARED small additions (K ≤ 16 shared tables)
  rather than per-context multiplication.

### Measures and the oracle/causal distinction

- ORACLE (in-sample; promotion-ineligible, upper bound): per-(ctx',
  symbol) empirical frequencies of the SAME stream, evaluated in-sample;
  reported in bits with the label.
- CAUSAL (prequential; promotion-eligible): corrector mixture
  `P'(y) = (1−λ)·P0(y) + λ·T_F(y | bin)` where T_F is an online
  Laplace-smoothed count table built from the FILE'S OWN PAST rows only
  (no future, no cross-file); λ ∈ {0.05, 0.1, 0.2, 0.4}. Deficit gain
  per row = `bits_prod − bits_mixture`. Both the net sum (both
  directions) and the positive-only sum are reported; positive-only is
  an upper bound on selective re-assignment, net is the wire-honest
  form.
- Transfer check (only for a family clearing the entry floor):
  class-matched train-photos → heldout-photos with train counts only
  (HP1b methodology, interpolation λ per family), no cross-class
  pooling.

### Mutually exclusive attribution

Each coded row's causal gain is attributed to EXACTLY ONE family — the
argmax positive family — in a table whose per-family sums equal the
corpus total to the bit. Family totals and the total are reported
together; overlapping wins are never double-charged.

### Budget equivalence

Production table budget per arm: backend 4 = 8 tables, 5 = 16, 6 = 20,
7 = 40, each 256 cells. Wire-eligible candidate forms must fit the SAME
table budget as the arm whose stream they reshape (+K shared tables for
A3 sharing forms, K ≤ 16). Any wider form is reported only as the
ORACLE-ONLY diagnostic and cannot close the entry floor on its own.

### Entry floor and closure rule (pre-registered)

- FIRE (authorize the exact wire probe — constriction, HP8-P3
  pattern — for the winning family only): causal NET pool ≥ 1,000
  bytes corpus-wide over control=0 files (≈ 0.17% of the 583,366.1 B
  mix model-cost anchor), positive on a majority of mix-picked files,
  and consistent (no negative-majority class) within heldout-photos.
  Scale references: the measured R9-B transition pool is 9,671 B
  (0.47%); a pool below 1,000 B cannot clear complete serialized
  accounting (table metadata + coder integration) at these anchors.
- ELSE: the tensor probability hypothesis is CLOSED for the measured
  production scope (backend 4–7 picks over the frozen corpus), with no
  expansion of mathematical families (per the memo). The closure names
  the classes for which it holds, and does not extend to other
  modalities.

## Part 3 — MNF-LTCB boundary

MNF-LTCB (text-portability track) has no repo artifacts (grep: zero
hits, verified 2026-12-04). Disposition: SEPARATE and DEFERRED. The
image-specific negative results cited above are NOT empirical
text-compression results; HP1's λ*=0, HP8-BT2's Q≥16 convergence, the
fold/reordering verdicts, and the subspace synthesis-error knob are
measured on this image codec's grammar and byte-stream, and transfer to
text only with their own evidence. Nothing in this program touches
LTCB.

## Part 4 — execution log

| Step | Status |
| --- | --- |
| Protocol pre-registered | this file |
| Context-mirror instrument | `mnf17_p2ab::p2ab_ctx_dump` (in-crate, env-gated) |
| Mirror validation | PASSED — agreement 1.000000 over 1,073,524 rows (3 files) |
| Corpus audit | `research/p2ab/deficit_audit.py` — ledger drift 0.000 bits; 29 audited files (1 token wire excluded) |
| Verdict | **EMPTY** — best causal net +373.99 B < 1,000 B floor; tensor probability hypothesis CLOSED for measured scope |
| Verdict record | `docs/mnf17-p2ab-audit-record.md` |
| Production change | none (HOLD) |
