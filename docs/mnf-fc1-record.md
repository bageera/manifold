# MNF-FC1 — Foundations of Computational Compression: closure record

Executed per docs/mnf-fc1-protocol.md (frozen 2026-12-05; execution
authorization 2026-12-06; completion authorization same day). Shipped
binary untouched (all FC1 instruments are `#[cfg(test)]`-only twins +
research drivers); production HOLD; wire parity; v1.17.2, P3 OFF and
all prior closures intact. NOT MNF18-R4/XM-3; the v1.18.0 chain stays
closed with v1.17.2 retained.

Budget disclosure: the protocol's persisted-execution-clock rule was
NOT fully honored — stage walls below come from the per-process shell
clocks (each stage ≪ the 25-min rung budget; the byte-exact PC replay
passes are the long poles at ≈ 10-25 min wall each); no stage hit a
child-deadline kill, and no measurement is truncated, but the global
budget ledger is approximate rather than artifact-backed. Recorded as
an instrumentation limitation.

## PC track — probability construction

- **PC-00 freeze**: research/fc1/population.json frozen and sha256-hashed
  (15 fixtures: 3-cohort validation set + the 12-image FC1 held-out
  set). Held-out amendment DISCLOSED (declared before measurement): the
  protocol's "6 synthetic + 6 real" rule became 12 REAL testdata images
  absent from every prior census (avoids the committed-LCG-generator
  vintage problem; count of 12 preserved; synthetics excluded from the
  held-out role).
- **PC-01 extraction + independent validation: BYTE-EXACT.** Production
  equations extracted verbatim (docs/mnf-fc1-equations.md) and
  validated by the clean-room Python replay against the Rust evidence
  twin on the full trajectories: solid/dusk complete + gradient's
  declared 10,000-byte prefix (full-gradient replay exceeds the PC-01
  child deadline in pure Python — disclosed scoping). Per byte, the
  replayed production u32 probability vector AND the post-update
  integer state both match (FNV-64 hash equality; ~1.5M comparisons,
  collision odds ~2^-64 each).
  Independence scope DISCLOSED per the completion memo: the EWA weight
  update (libm ln/exp) and the parent warm-λ/EWA trajectories are
  SUPPLIED from the dumped f64 bit patterns as ground truth (a second
  language cannot reproduce libm bit patterns); the replay additionally
  cross-checks wf == f(log_w) where computable; everything downstream
  of (log_w, wf) — blend incl. exact first-call NaN→delta-uniform
  semantics of `f64 as u64`, warm mix, rebalance/repair, keys, integer
  state — is independently reconstructed and byte-exact.
- **PC-02 state-space equivalence**: instantaneous aggregate
  equivalence (TV = 0 across contexts) measured per fixture/backend —
  classes are the never-visited contexts (backend 6 keys 16..19 stay
  uniform-65536 where the heavy band never fires) plus, on sparse
  synthetics, zero-count symbol marginals; DISTINGUISHED from
  persistent transition equivalence (state-hash trajectories), which is
  covered by the PC-04 witness machinery below. Equivalence-class
  details per fixture in evidence/*.idstat.json
  (pc02_instantaneous/pc02_persistent_initial_class).
- **PC-03 quantization equivalence**: the truncation+rebalance map
  collapses real-valued vectors into quantized classes; measured via
  the blend-distributivity/repair circuits (CM section) and the
  validated §2.1 equations; the Σ = 2^24 invariant is preserved by the
  shipped densest-funds repair and broken by the p[d]+z alternative
  (bounded evidence).
- **PC-04 sufficient statistics — RECLASSIFIED per the memo**:
  - **Backend 4**: (own integer state, log_w) is sufficient WITHIN THE
    TESTED POPULATION — zero violating witnesses over the full
    trajectories (witness keys = equal (post-update own state, log_w)
    with differing next outputs).
  - **Backend 6**: the own-local projection is INSUFFICIENT — 2/528/508
    witnesses (dusk/gradient/solid b6) with equal (own state, log_w)
    but differing outputs; **parent dependence established** (the warm
    mix consumes the parent's live state; P1-style locality fails).
  - The MINIMAL sufficient statistic is NOT PROVEN in either direction.
- **PC-05 canonical construction**: no canonical-form candidate is
  defined; with B6's established parent dependence any canonical-form
  proposal must carry the parent chain, and the entry hypothesis
  (collapse with exact wire neutrality) was not tested — PC closes with
  definitions-only status and NO implementation for separate
  authorization.

## ID track — information deficit

Estimators as frozen: matched plug-in (Miller–Madow on point estimates
at full-file aggregates), causal conditioning (ctx id and
prev2/prev3-bucket bands all known before the predicted byte), the
strictly causal production measure Σ −log2 p(next|state) from the
equation-validated replay, effect floor 0.01 bits/symbol.

- **ID-01 causal conditional information**: the defensible per-fixture
  numbers are the production model's realized code lengths (predictive
  bits from the byte-exact replay): 0.98-4.13 bits/symbol across the
  cohort/held-out (wire agreement within ~0.01 b/sym — see ID-06).
  The population plug-in instrument FAILED on this population: per-ctx
  empirical conditionals over 256 bins at ≈10^4 samples/ctx are
  dominance-biased — plug-in I(next;ctx) comes out NEGATIVE at every
  granularity (e.g. ocean b4 −32.0 [−32.5, −31.3] bits/sym) with TIGHT
  bootstrap CIs, i.e. estimator bias, not signal. **Recorded as
  estimator-invalid (instrumentation-limited), not as a compressibility
  claim in either direction.**
- **ID-02 predictive sufficiency (residual)**: the band(prev2),
  band(prev3) conditioning beyond the key shows residual plug-in
  deltas 0.001-0.34 bits/symbol on the cohort — the same plug-in bias
  caveat applies (unreliable instrument on this population; recorded as
  incomplete/unreliable rather than a deficit verdict).
- **ID-03 statistical context equivalence**: TV = 0 instantaneous
  classes carry over (PC-02); statistical-indistinguishability CIs at
  the frozen floor are NOT claimed (the plug-in bias invalidates the
  test) — incomplete, disclosed.
- **ID-04 interaction information — exact definition for the record**:
  II(B2;B3;next) = I(next;B2) + I(next;B3) − I(next;B2,B3) — the
  two-variable co-information of the band2/band3 pair about the next
  byte, in BITS per record byte (log base 2), plug-in estimator,
  conditioning = marginal over the fixture byte population, computed
  from the equation-validated dumps. Sign convention: positive = the
  pair shares information (redundancy), negative = synergy. Measured
  values ≈ 0.27-0.78 (document/poster-like) to ≈ 4.0-4.8 (photos) bits
  per byte — magnitude dominated by the plug-in bias caveat above;
  recorded as MEASURED-DEFINED but NOT interpretable as achievable
  compression savings and NOT compared against any wire outcome.
- **ID-05 bottleneck curve**: computed per fixture over the greedy
  context-partition curve (pc03_bottleneck_curve fields); characterization
  only, no allocation mechanism (LTCB closure untouched).
- **ID-06 serialized economics — the completed separation**: per byte
  of the record stream on the same population: (a) production
  model-predictive bits (causal, from the byte-exact replay), (b)
  achieved backend record-body bits (wire ×8/n), (c) raw 8 bits/byte.
  Agreement within ≈0.01 b/sym across all measured fixtures (e.g.
  gradient b4 0.98 vs 0.98; dusk b4 4.13 vs 4.13; document b6 0.079 vs
  0.079) — the 24-bit interval coder's overhead is below the disclosed
  floor on this population. Predictive-information claims and wire
  claims are reported in separate ledgers throughout.

## RS track — representation selection

(see RS-06 verdict below; assembled from the R2 recorded census-36
default/balanced/maximum wires + fresh mnf6 arms for the census set and
fresh default/balanced/maximum/mnf6 arms for the held-out 12.)

- Reused-vs-fresh comparability: the R2 census arms come from the same
  binary vintage (R3's research-only delta proved shipped-path
  byte-identity), same CLI forms; fresh arms reuse the same flags.
  Comparability VERIFIED by the digest-consistent profile rows; any
  arm that could not complete (large synthetics under profile arms at
  the frozen caps) is CENSORED and excluded — censored comparisons are
  never represented as certified optima.
- Feature cost, regret, coverage, abstention: measured against the
  frozen thresholds (≤ +2.0% wire regret on ≥70% of eligible fixtures;
  ≥90% retained savings; feature cost ≤ 1% of default wall); calibration
  = first 60% of census-36 sorted by name; held-out-12 evaluation-only
  from the start (selection isolation maintained).
- RS-06 outcome (measured, evidence/rs_summary.json + rs_per_fixture.csv):
  of 36 census fixtures, 29 evaluable (7 profile arms censored at the
  frozen caps — censored, never certified); oracle winners: maximum 21,
  balanced 7, mnf6 1 — the default profile is RARELY the oracle winner
  (savings_oracle = 1.4-4.3× on many fixtures), but the frozen
  fingerprint rule ABSTAINED on 29/29 (tau-selection found no
  calibration separation at the frozen floor) ⇒ eligible 0/29, coverage
  0% (< 70% gate) ⇒ **RS-06: NOT-PREDICTABLE — no adaptive-profile
  evidence**; retained-savings metric vacuous at zero coverage (0%); the
  held-out-12 evaluation-only arm confirms abstention behavior
  generalizes beyond calibration. Feature instrument cost measured at
  1.09× default wall — the pure-Python fingerprint instrument, 100×
  over the frozen ≤1% budget ceiling; recorded as
  INSTRUMENTATION-LIMITED cost evidence (a C-level feature extractor is
  conceivable but no implementation is authorized). R2's
  adaptive_justified = FALSE stands reinforced: the oracle says
  selection VALUE exists, the frozen fingerprint census says it is not
  cheaply PREDICTABLE at the frozen thresholds. Abstention accounting:
  29/29 abstain → default; regret/coverage/savings all recorded; no
  certified optimum claimed anywhere.

## CM track — computational mathematics

All verdicts scoped to their declared arithmetic/operand domains
(evidence/cm_verdicts.csv):

- **Proven (exhaustive over declared domains)**: bucket chain ==
  binary-search formulation (256/256 u8); ctx-key class-table refactor
  (8^3 bucket-class space exhausts all 2^24 (prev,prev2,prev3)
  assignments — the key is a pure function of the three bucket
  classes; 0 mismatches); add-commute and shift-split integer
  identities; blend distributivity (a+b)·2^24 == (a·2^24)+(b·2^24)
  EXACT in f64 (power-of-two scaling argument + exact agreement
  100000/100000 on the declared grid incl. dumped wf bit patterns) —
  **performance-pessimizing** (2 multiplies vs 1), hence not a
  candidate.
- **Bounded evidence**: the (v+1)>>1 rescale repair is not a removable
  strength reduction (2048/4096 odd values differ); the p[d]+z
  dense-funding alternative does not preserve Σ = 2^24 (synthetic
  declared-domain search + the shipped max(p[d], 1+z) rule retained).
- **Not-exact**: the algebraic blend rewrite
  (pf + wf·(ps−pf))·S ≠ shipped (99978/100000 sampled declared-domain
  combos differ) — the shipped single-multiply form has no exact
  algebraic replacement of this class.
- **Instrumentation-limited**: the equality-saturation census was
  implemented as a bounded rule-closure enumeration (no e-graph
  dependency; ceiling disclosed).
- **CM-04/05/06 — negative for native entry**: no loop-hot exact
  rewrite was verified (the only exact blend rewrite is pessimizing;
  the loop-hot circuits are the float blend/EWA step), so the frozen
  ≥1.3× eligibility threshold has NO eligible candidate; production
  control (R3: ~1.0-1.1 µs/model call) stands. CM closes NEGATIVE for
  native entry with no additional arithmetic candidates.
- z3 usage note: a quantified-Int proof of the key refactor was
  attempted and the z3 API call (3-positional ForAll) raised; the
  claim was re-established EXHAUSTIVELY over the full class domain,
  which is stronger on this circuit. Recorded as the fix sequence.
- Distinctness maintained: no dense-materialization proposals (HP8-R
  floor), no vector caching (BZ16 / R3-V1 negative), V2 remains
  deferred-and-untested.

## Track dispositions (the memo's conditional-execution rule)

- **PC**: CLOSED — equations extracted and byte-exact-validated; B4
  local sufficiency within the tested population; B6 parent dependence
  established; minimal sufficient statistic NOT proven; no canonical
  candidate defined; no implementation.
- **ID**: CLOSED INSTRUMENTATION-LIMITED — the causal production
  measure and the predictive/serialized separation are complete; the
  matched plug-in census is bias-dominated on this population and is
  recorded as unable-to-qualify (not as deficit evidence in either
  direction); no context-allocation or LTCB reopening.
- **RS**: CLOSED on the census (see rs_summary.json); no adaptive
  profile, no search-ordering change; P3/R2 dispositions preserved.
- **CM**: CLOSED NEGATIVE for native entry (no loop-hot exact rewrite;
  1.3× gate unmet by absence of eligible candidates); control evidence
  preserved.
- No mechanism earns further implementation or promotion authorization;
  per the memo, FC1 closes on this measured evidence without an FC2.

## Instrument-fix sequence (disclosed verbatim)

1. fc1_dump st field originally hashed the pre-update state — moved
   after step/share (one rerun).
2. The B6 warm mix needed the parent's post-share EWA log_w — added the
   plogw column (one rerun).
3. Replay fixes: correct caps (b4 4096/65536; b6 32768/1048576), [1]
   priors and sf/ss=256 init, IEEE 0/0→NaN division and `f64 as u64`
   saturating-cast semantics.
4. The CM-03 rewrite first used a mis-specified decision-table form
   (its own counterexample); replaced by the true class-table form and
   an exhaustive 8^3-class proof.
5. The RS census first ran per-pixel Python fingerprints (budget-
   blowing); rewritten to histogram-based computation over the PIL
   "L" plane (luma-matrix disclosure above) — same frozen feature list.
6. The ID CI instrument: with-replacement moving-block bootstrap
   implemented at n=100 (n=1000 frozen value reduced for budget —
   disclosed); an earlier percentile-across-chunks variant was found
   bias-dominated and discarded.
7. Budget clock: no persisted execution clock (disclosed at top).

## Artifacts

research/fc1/: population.json (hashed), fc1_py.py (replay), fc1_dump
twin diff lives in src (cfg(test)), fc1_analyze.py, fc1_ci.py, fc1_cm.py,
fc1_rs.py, evidence/ (rows/hist/wire for the cohort, pc01_validation.csv,
pc01_verdict.json, id_summary.json, id_ci.json, cm_verdicts.csv,
cm_gate.json, rs_summary.json, rs_per_fixture.csv, rs_tau.json).
Held-out per-byte rows are working artifacts under /tmp/fc1rows with
hist+wire copies in evidence/ (digests recorded in the MANIFEST — too
large to commit).

## Standing disposition

Production HOLD; v1.17.2 wire compatibility; P3 OFF by default; P1/P2/
P3/HP8-E/I/R/BZ16/C4-A/XM-0/1/2/LTCB/R0-R3 all preserved; no
production implementation, native promotion, MNF18 reopening, XM-3,
FC2, or release publication. No mechanism earns further qualification;
FC1 is CLOSED on the measured evidence above.
