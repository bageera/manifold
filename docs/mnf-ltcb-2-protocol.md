# MNF-LTCB-2 conditional information census protocol

Status: PRE-REGISTERED before execution (authorizing memo: 2026-12-04,
LTCB-1 acceptance, with the closing condition "close LTCB-2 on
measured evidence before authorizing LTCB-3"). Discovery-only; research
track; ISOLATED and test-only (`tests/ltcb_2_census.rs`: std +
constriction only). Exact 24-bit probability arithmetic and the
constriction queue/range idiom preserved. NO new encoder, NO reopening
of the failed hierarchical/backoff arms, NO higher-order contexts,
dictionaries, structural transformations, tensor models, and NO enwik8
execution. Production HOLD; image closures and P3's separately gated
promotion decision untouched.

## 0. Pre-registered economic entry threshold

A subsequent model-construction rung (LTCB-3) is authorized ONLY if the
census measures a **generalizable conditional deficit**:

1. **Size**: mean o1 adaptation surplus (causal prequential −
   retrospective oracle, same estimator family) ≥ **0.30 b/sym**
   averaged over the qualification population and ≥ **0.15 b/sym** on
   every qualification file;
2. **Concentration**: the top-20-by-surplus order-1 contexts cover ≥
   **20%** of the development population's o1+ symbol visits;
3. **Stability**: those top contexts' first-half vs second-half
   probability-vector L1 drift < **0.5** per unit (stationary enough
   that refinement targets are learnable).

Failing any condition closes LTCB-2 with "selective context modeling
not justified; the LTCB-1 incumbent (plain KT-o1) stands". The
threshold is recorded here before execution; no post-hoc tuning.

## 1. Census (the deliverable; discovery only)

For each development file, at order-1 (and order-2 diagnostics where
occupied):

- **Predictive information distribution**: per occupied context, the
  causal prequential bits of its symbols, the retrospective oracle
  bits (same estimator's FINAL table), and their surplus — reported as
  mean/median/quartiles per file and the surplus-vs-population joint
  histogram (Σ buckets × surplus buckets).
- **Fragmentation and population**: occupied-slot growth curves
  (milestones as in LTCB-1), Σ histograms, the symbol mass flowing
  through young (Σ < 8) contexts.
- **Unseen-symbol costs**: the 8-bit fresh-context cost and its share
  of total coding cost per file (order-1 and order-2 shares).
- **Learning regret**: per-context surplus (above) decayed against the
  context's visit count — the empirical law the census measures
  (surplus ~ c·Σ^−α form, parameters reported).
- **Temporal stability**: per context, first-half vs second-half
  final-vector L1 distance (the stationarity diagnostic for any
  future refinement).
- **Selective refinement opportunity (diagnostic ranking)**: per
  order-1 context, the within-context order-2 information gain using
  FINAL tables (retrospective, measurement only), multiplied by its
  visit mass — a mutually exclusive opportunity list with drift flags.
  The list authorizes NOTHING by itself; only the §0 threshold gates
  a rung.

Distinguish explicitly and never combine: **retrospective oracle
surplus** (non-causal diagnostic) vs **causal prequential**
(the real, wire-measured cost). Empirical/oracle quantities are
diagnostics, not achievable bounds.

## 2. Zero-information controls

Synthetic files (frozen by construction): a 64 KiB uniform-random byte
stream (fixed-seed FNV-walk) and a 64 KiB constant stream. Each census
statistic must show ~0 predictive information (or a degenerate
constant result) and NO surplus signal; a violation is a recorded
instrument failure.

## 3. Held-out attribution repair (matched contrast)

The LTCB-1 held-out pass compared the frozen winner (KT-o1) against
LAP-o0 — not a matched pair. Repair: on NEWLY frozen qualification
files (committed with SHA-256 in the execution record; the LTCB-1
held-out population is NOT reused and performs no selection), run
**both** LAP-o1 and KT-o1 and report the matched per-file contrast.
This measures the attribution question (is the improvement the
estimator or the extra context order) on fresh data. No selection
happens on this population: both arms are measured, both reported.

## 4. Frozen populations

- Development (census): the LTCB-1 development files (LICENSE,
  README.md, Cargo.toml, CHANGELOG.md, docs/mnf-ltcb-0-protocol.md).
- Qualification (matched contrast, new, frozen at execution):
  external CPython 3.14 stdlib sources committed under
  `tests/fixtures-text/` with SHA-256 recorded — distinct files from
  the LTCB-1 held-out set.

## 5. Failure policy

Any census inconsistency, control violation, or gate miss closes LTCB-2
with the violation recorded. A below-threshold measurement closes the
rung as measured (no LTCB-3 authorization). Success authorizes only a
new pre-registered protocol for selective context modeling, gated at
its own execution by actual serialized savings; every rung's promotion
question remains "actual serialized savings determine promotion" and
production HOLD persists throughout.

## 6. Artifacts

`research/results/ltcb2/` (gitignored): census log + CSV; per-file
surplus/opportunity tables; matched contrast rows. Instrument
committed beside the LTCB-0/1 probes.
