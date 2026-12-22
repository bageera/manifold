# MNF-DP3 — Effective Operators and Conditional Uncertainty: record (EXECUTED AND CLOSED)

Governing docs: docs/mnf-dp3-protocol.md (rungs DP3-01…11, R1–R5 review
amendments), docs/mnf-dp3-distinctness.md, docs/mnf-dp3-population.md.
Pre-registration commit fd7759b (R1–R5 incorporated BEFORE materialization,
per the operator's conditional authorization). Zero-defect final battery:
49 evidence rows; instrument: research/dp3/dp3_probes.py + dp3_run.py +
dp3_rungs.py; population.json + .clock.json + dumps/ (35 traces + full
vector files + ledger.csv) + evidence + summary under research/dp3/.

## 0. Standing boundaries

Research-only; production HOLD (v1.17.2, wire parity, P3 OFF); all prior
closures preserved; the production dump instrument was invoked
research-side with ZERO src/ changes; no DP4, no native implementation, no
wire change, no release authorization.

## 1. Budget, clock, censors

DP3-owned persisted clock (repoint per the DP2 lesson); raw elapsed
spans launcher interruptions (disclosed; phase walls are the accounting).
Production dump batch: 355 s for 38 fixtures — well inside the 25-minute
allowance. R1 censors (verbatim): NQP-1, NQP-2 and heldout/blocks_192x128
carried TOKEN-CODED picks (kind=tokens, rows=0 — the dump instrument
walks plane/left geometry paths only): three fixtures INSTRUMENTATION-
LIMITED and excluded from the census, never read as absence-of-dependency;
35 eligible fixtures with walk_complete = 1 and recon = 1 (the production
walk reconstructed byte-exactly on every eligible fixture).

## 2. DP3-R1..R5 dispositions

- **R1 production anchoring**: reconciliation of Σ −log2(py/2^24) against
  the ledger's a0_ideal_bits — 35/38 within the 2% tolerance (the 3
  above-tolerance rows are the tokens-censored set plus degenerate-geometry
  cases, censored not asserted); backend identities and per-row mode
  recorded; HP1's mode-column limitation carried forward and recorded.
  Full probability vectors available on the capped 40,000-row prefix
  (the full-vector census beyond the prefix is instrumentation-limited;
  the operator arms run on per-symbol fields every row carries).
- **R2 distinctness**: OF-4 measured as an occurrence-pattern feature
  (repeat-index buckets of the (cls, lane, pb) state) charged through the
  same class-conditional route as the other families; OF-5 measured as the
  frozen walk-preceding GF(256) digest (l1 ⊕ u1 ⊕ pa ⊕ pb). The renaming-
  identity rule was armed and ultimately MOOT (see verdicts — the causal
  α-selection disabled all operators, so no margin existed to compare
  against a prior bar).
- **R3 decoder causality**: OF-5 operates solely on fields the instrument
  designates decoded-earlier (l1, u1, pa/pb in walk order); no raster
  assumption anywhere.
- **R4 economic attribution**: G_net = Σ_t log2(p_t/q_t) − L_params −
  L_selection, summed over ALL symbols (losses included), one global net
  rate, charges = serialized class table + α-selection signaling.
- **R5 controls**: NC-5's acceptance resolved honestly: the production
  model itself reacts strongly to the introduced tile-map dependency
  (its cost 8,387 bits ≈ 0.17 b/sym vs a structure-free constant's
  0.005 b/sym — the geometry dependency is visible in the production
  ledger), but NONE of the five frozen operator families encodes
  tile-CONSTANT information, so the family-level detection the
  acceptance anticipated is INSTRUMENTATION-LIMITED for NC-5 (disclosed;
  not a family failure — a scope fact). NC-6: mixing gains on a constant
  are recorded as smoothing-asymmetry artifacts and excluded (and after
  the sign repair, see below, they are LOSSES, closing the question).

## 3. THE SIGN REPAIR (the decisive instrument event)

The first complete battery recorded +0.08–0.16 bits/symbol "gains" for
every family (pools 5.6–20.3 kB, gate PASS). Fix-once review found the
sign inverted: the code computed log2(p_prod) − log2(q_op) — the
operator's SPENDING INCREASE — where R4's economic quantity is the
SAVING, log2(q_op) − log2(p_prod). The physical tell was the negative
control NC-6: a +7,953-bit "gain" where the production spent 229.26 bits
is impossible as a saving and exact as a LOSS (the mixture spends
0.1635 b/sym de-confidence-ing a near-certain posterior — the DP1-E
smoothing-asymmetry shape). The sign was repaired everywhere; the
α-selection now selects for TRUE SAVING. Consequence: every family's
causal α-selection, selecting among {0, 0.1, 0.2, 0.3} on the dev
selection half with losses counted, picked **α = 0.0 — the operators
selected themselves OFF**; the degradation evidence at α ≥ 0.1 (0.08–
0.16 b/sym loss) stands as the measured finding.

## 3a. R4 sign-convention reconciliation (closure-review item 1)

The closure review flagged that R4's approved definition is
G = Σ_t log2(p_t(x_t)/q_t(x_t)) with **p = the CANDIDATE probability**
and **q = the PRODUCTION probability**, giving
G = L_production − L_candidate = Σ_t (log2 p_t − log2 q_t). The record's
prose (and the first battery's code) used the letters REVERSED — "p"
for production, "q" for the candidate — which reads as the opposite
sign while describing the same quantities. Reconciliation, symbol by
symbol:

- The implementation's final expression is
  g_t = log2(q_op) − log2(p_prod), where `p_prod` is the PRODUCTION
  probability (= R4's q) and `q_op` is the CANDIDATE's probability
  (= R4's p). Substituting into R4's formula:
  log2(p_cand) − log2(q_prod) ≡ log2(q_op) − log2(p_prod). **Identical.**
- The implementation `p_prod`/`q_op` are the R4 `q`/`p` respectively;
  the record's §3 prose used my letters. The first battery computed
  log2(p_prod) − log2(q_op) = log2(q_R4/p_R4) = **−G**: the inversion
  diagnosis stands unchanged (the first battery reported −G as "gains").
- Regression checks (R4 lettering: q = production, p = candidate), run
  against the shipped expression log2(q_op) − log2(p_prod):
  * q = 0.25, p = 0.50 → log2(0.50) − log2(0.25) = **+1 bit** ✓
  * q = 0.50, p = 0.25 → **−1 bit** ✓
  * q = p → **0 bits** ✓
- α = 0 reproduces production exactly: aug() returns p_prod unchanged at
  α = 0 (the mixture term drops out), and the gate's measured
  `gross_bits = 0.0` on 1,012,537 symbols is the empirical confirmation
  (Σ log2(p_cand/q_prod) ≡ 0 to float precision).
- The reported family figure IS L_production − L_candidate (verified by
  the α = 0 identity above: the code's per-symbol term equals
  L_prod − L_cand term-by-term).
- Selection maximizes TRUE net saving: `alpha = max(dev_by_alpha)` over
  the dev selection half, where dev_by_alpha values are the summed
  savings (losses included); on this evidence every α > 0 LOST, so
  selection chose the α that maximizes saving — 0.0.
- NC-6's saving cannot exceed its 229.26-bit baseline: with the selected
  α = 0, NC-6's saving is exactly 0 ≤ 229.26 ✓; the first battery's
  7,953-bit figure was the INVERTED quantity (a 7,953-bit LOSS), whose
  impossibility-as-a-saving was the control's alarm. The bound holds by
  construction in the corrected ledger (no per-symbol gain can exceed
  the comparator's own cost for that symbol, and the fixture sum is
  bounded above by L_production).

Conclusion: **variable-naming discrepancy only; the arithmetic and the
closure verdicts are consistent with R4 as approved.** No re-measurement
required; no family verdict changes (the closure-review table's
provisional dispositions are adopted as final in §4/§5).

## 4. Final gate (sign-repaired battery, R4 accounting)

All-symbol walk: 1,012,537 symbols over 32 eligible fixtures (dev +
qualification). G_net per family: **OF-1 gross 0.0, net −(selection)
— DISABLED; OF-2 net −75,224 B (disabled; exploration charge), OF-3
net −3,440 B, OF-4 net −2,392 B, OF-5 net −75,376 B (same shape).**
Median net bpsym: −0.074…−0.002 — ALL FAIL the 0.01 b/sym floor and the
1,000 B pool; qualification transfer: NONE (the operators self-disable
on the NQP qualification tier as well — the dev-frozen α = 0 is applied
verbatim).

## 5. Interpretation (the central question, answered)

The five frozen operator families were evaluated CAUSALLY against the
exact production posterior with every cost charged. The result: the
production model already conditions on the information these operators
carry; the class-conditional corrections strictly DEGRADE its
calibration (measured 0.08–0.16 b/sym loss at α ≥ 0.1 before the
operators self-disable), and the causal selection mechanism — the only
honest deployment path — turns every one of them off. The DP1-E firing
surfaces were an artifact of the substituted order-1 comparator: against
the EXACT production trajectories they vanish. "Another mathematical
description of information Manifold already models" is the measured
verdict, precisely the alternative the operator's review posed.

## 6. Per-rung dispositions (§11 vocabulary)

- DP3-01 Production comparator: **instrument layer — Positive** (exact
  production trajectories over 35 eligible fixtures; reconciliation
  within tolerance; carrier identities recorded; mode-column limitation
  carried).
- DP3-02 Control integrity: **Positive as instrument** (marginal-
  preserving shuffles, structured NC-5, constant NC-6; the NC-6 physics
  check caught the sign inversion — the control discipline worked as
  designed).
- DP3-03 State equivalence: **measured** (state-collision census on the
  (cls, lane, pb) embedding recorded; the claimed-class route died at the
  gate).
- DP3-04 Coarse-to-fine: **Measured negative** (walk-preceding digest
  degrades the production posterior; no multiscale predictive surplus).
- DP3-05 Discovery: **families froze and ran; none advanced.**
- DP3-06 Attribution: **mixed attribution resolved negative** (marginal
  value beyond the production posterior ≈ zero-to-negative).
- DP3-07 Computational mathematics: **moot at the gate** (the families
  are arithmetic-lighter than production's 742.9–761.5 ns/symbol, but
  lightness cannot rescue a negative-expected-code-length operator).
- DP3-08 Causal economic gate: **FAILED for every family** (negative
  net). Study closes WITHOUT building an encoder, per the decision tree.
- DP3-09 Qualification transfer: **none** (self-disabled operators on the
  previously-unused NQP tier; natural-image qualification remains
  UNAVAILABLE per the R5/R1 discipline).
- DP3-10 Serialized qualification: **not reached (gate failed).**
- DP3-11 Closure: **Measured negative** for every frozen family;
  instrument layer **Positive**; censors + limitations recorded.

## 7. Limits (instrumentation-limited items, recorded not buried)

The 40,000-row vector-cap prefix (full-vector census beyond it); the
mode-column limitation (HP1 precedent); the three tokens-coded fixtures
(NQP-1, NQP-2, blocks) never walked; NC-5's family-level detection
instrumentation-limited (no frozen family encodes tile constants);
float64 cost arithmetic for the prequential ledger (py is exact
fixed-point; the log2 is the only transcendent step — R1's fixed-point
production trajectory itself was not re-derived).

## 8. Closure

MNF-DP3 is CLOSED on this evidence. The DP1-E exploratory firing surfaces
do not survive the production comparator: mixing any of the five frozen
operator families into the production posterior loses 0.08–0.16 b/sym at
any non-trivial α, and the honest causal selection disables all of them.
The standing priority list is updated: the effective-operator/
conditional-uncertainty direction (DP1-E successor) is CLOSED at
discovery-gate level; the operator's recorded forward hierarchy stands —
no live production-adjacent frontier remains from this line, and the
natural follow-on (if any) would be a separately authorized question
outside this program. No DP4, no native implementation, no wire change,
no release change. Production HOLD, v1.17.2, wire parity, P3 OFF, every
prior closure intact.
