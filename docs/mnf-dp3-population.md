# MNF-DP3 — frozen population design

Pre-registered as part of the DP3 preparation return. Numeric seeds use
 symbolic 0x00D3<SYM> literals pinned by the DP1/DP2 convention
(int(SHA-256("DP3-<SYM>")[:8], 16)); keystream K(SEED), GF(256) 0x11B,
varint/framing meter and the persisted-clock pattern are inherited from
the committed research/dp1/dp1_harness.py by import. population.json
(digests) is written at DP3-00 on authorized execution and never edited
after measurement begins.

## 0. What the population feeds

The production comparator source is the committed env-drivendump
instrument (`mnf_hp1_census_dump`, invoked as
`cargo test --release mnf_hp1_census_dump -- --ignored --nocapture` with
`MNF_HP1_OUT` and `MNF_HP1_FILES=<list>`), which requires PNG-encoded
inputs (it runs the production v1.17.2 encoder through its census walk).
Every fixture below is therefore materialized as planes plus a
same-content PNG twin (the DP2-R4 discipline, inherited). The dump drive
list is frozen in population.json and passed via MNF_HP1_FILES.

## 1. Group A — development fixtures (dev; production trajectories)

The 16 reference PNGs already listed by the committed dump default list
(solid, gradient, repeat, noise, screenshot, heldout blob/blocks/
document/plaid/poster, photos autumn/dusk/forest/ocean/sand/slate/
stone/terrain) — declared dev (their production trajectories were used
by HP1; DP3's census is a NEW measurement over the same fixtures, which
is allowed as development evidence). Plus the constructed DP2 AS-system
PNG twins at 48×48 (AS-1..6) as small-structure dev rows.

## 2. Group B — negative controls (dev)

Independent, shuffled, randomized and deliberately structured negative
inputs for the DP3-02 guard repair, all driven through the SAME dump
interface on same-content PNGs:
- **NC-1..3**: the DP1 shuffled fixtures (multiset-preserving shuffles —
  f22-class) and two fresh keystream-shuffled 128×128 crops (new seeds,
  structure destroyed, margins preserved).
- **NC-4**: keystream noise 128×128 (marginal uniform).
- **NC-5**: deliberately structured positive control: a 128×128
  flat-tile image with the frozen DP1-PS tile map at T=8 (an operator
  with any real scale-sensitivity MUST fire here; non-firing =
  instrument defect). ACCEPTANCE CONDITION (R5): NC-5 must demonstrate
  that the instrument detects a deliberately introduced dependency.
- **NC-6**: constant image (solid twin) — the production posterior is
  degenerate; ACCEPTANCE CONDITION (R5): operators claiming gains on
  constants are recorded as smoothing-asymmetry artifacts (DP1-E
  arithmetic, inherited as a required disclosure) and excluded from
  information claims.
Guards: hindsight/leakage/bias audit table (DP3-02) with per-operator
parameter provenance.

## 3. Group Q — qualification (previously unused; synthetic)

Six deterministic natural-class synthesizers NOT in any prior population
(new seeds, new shapes; classes echo the DP2-NQ design at new sizes):
NQP-1 document-like 224×96; NQP-2 graphic-like 224×128 RGB;
NQP-3 screenshot-like 224×128; NQP-4 photo-like multiscale 224×128;
NQP-5 gradient+edge 224×128 (gray, mono for the dump interface);
NQP-6 texture-jitter 224×128. Digested at DP3-00; cross-checked against
every committed population manifest (fc1/dp1/dp2 population.json,
corpus.lock, screening.lock — "previously unused" verified like DP2's
Group E).

## 4. Natural-image qualification

UNAVAILABLE. The DP2-R1 repository audit is inherited by reference and
RE-RUN at DP3-00 (corpus.lock, screening.lock, fc1/dp1/dp2
population.json): no genuinely unused natural-image population exists
(every natural image is in a prior manifest; the .jpg twins are lossy
derivatives of populated content). Reported as UNAVAILABLE — synthetic
Group Q never substitutes for the natural tier.

## 5. Summary table

| group | ids | count | role |
| --- | --- | --- | --- |
| A dev references | 16 RF PNGs (committed list) | 16 | DEV |
| A dev constructed | AS-1..6 PNG twins | 6 | DEV |
| B controls | NC-1..NC-6 | 6 | DEV |
| Q qualification | NQP-1..NQP-6 | 6 | QUAL (synthetic tier) |
| natural-image qualification | — | 0 | UNAVAILABLE (R1) |

Total: 34 materialized fixtures; the dump drive list = all Group A/B/Q
PNGs in one frozen order. Instrumentation-limited rows: any fixture whose
dump exceeds the 600 s fixture allowance is censored verbatim.
