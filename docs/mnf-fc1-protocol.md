# MNF-FC1 — Foundations of Computational Compression: pre-registered protocol

Status: PRE-REGISTERED before any execution — RETURN-ONLY (preparation
memo 2026-12-05; awaiting the separate execution authorization). This
commit returns the frozen protocol and the distinctness audit — no
probe code, no runs, no source edits, no drivers executed. MNF-FC1 is
a Frontier B/C mathematical investigation: it is NOT MNF18-R4, NOT
XM-3, and NOT a reopening of the closed v1.18.0 readiness chain
(R0–R3 closed 2026-12-05 with v1.17.2 retained and v1.18.0 deferred).
Production HOLD throughout; v1.17.2 wire compatibility, P3 OFF by
default and every prior closure preserved.

## Prior-mechanism distinctness audit (the FC1 entry license)

Per the Frontier B/C closure rule ("any future experiment requires an
explicit account of its distinction from the mechanisms already
measured"), each track's relation to the standing dispositions:

| Prior disposition | Standing verdict | FC1 relation |
| --- | --- | --- |
| P1 certified termination (bounded search) | CLOSED, proven | RS-00 reuses the bounded-search oracle AS an instrument; no bounded-search candidate is proposed |
| P2 closed mechanisms | CLOSED | none reopened; ID/PC may reference P2 math as background only |
| P3 ordering | correctness-qualified, economically unqualified, OFF | RS measures fingerprint→representation correlation only; NO search-ordering mechanism, NO ordering change |
| HP8-E exact probability-construction equivalence | CLOSED, NOT MET | PC extracts production equations as ground truth; PC makes NO equivalence claim without proof-carrying or constructively validated evidence (the HP8-E lesson encoded as a gate) |
| HP8-I entropy-representation gauntlet | CLOSED | PC is representation-neutral extraction/census; no new representation family is proposed |
| HP8-R dense materialization | CLOSED, floor documented | CM-02 enumeration may NOT re-propose dense materialization; the documented floor is cited, not re-measured |
| BZ16 backend-search vector reuse | recorded-and-authorized-only | CM-04's control excludes vector caching; CM candidates must be distinct from it (R3-V1 measured buffer reuse NEGATIVE 0.87–0.88×) |
| C4-A counters incremental | CLOSED positive | counters are reused as instrument facts; no change |
| XM-0/XM-1/XM-2 exact-generative closures | CLOSED (MIXED/limited) | ID measures information content of EXISTING representations only; no new rule or algebraic family is proposed |
| LTCB-1..3 (KT-o1 gain confirmed; per-pair allocation; concentration) | study CLOSED | ID-00 must re-derive distinctness against ALL THREE; ID-03 is a statistical-equivalence census, NOT an allocation mechanism; KT-o1 remains the frozen control estimator |
| R1 framing closure | closed | no framing work |
| R2 adaptive_justified = FALSE | closed | RS is a predictability census; feasibility ≠ eligibility; no adaptive profile |
| R3 V1 buffer reuse (measured negative), V2 SIMD-shaped (deferred, UNTESTED) | preserved | CM-00/04 treat V2's *definition* as a neighboring untested family and audit distinctness before any CM microbench; V1 stays closed |
| R3 MNF9 economics + skip policy FAIL; censored maximum arms; 2048²-balanced discrepancy | preserved | out of FC1 scope entirely (search policy), except PC-01's extraction may cite the measured per-rule MNF9 facts as context with no new claims |

## Frozen experimental constants (apply to all tracks)

- **Binary vintage**: one reference build (research gates OFF,
  byte-identical to v1.17.2) + one instrumented build (research-only,
  env-gated); both digests in the MANIFEST. No shipped behavior change;
  any research instrumentation is a separate authorization AFTER this
  protocol's acceptance, never part of FC1 preparation.
- **Populations** (frozen selection rule, manifest written to
  `research/fc1/population.json` at the first execution rung and never
  edited): (a) the 36-fixture R1/R2/R3 census set + 2 LCG synthetics
  (committed-generator rule, with the disclosed R2 vintage note); (b)
  the 14-entry size sweep; (c) the 8-file p1b-v2 cohort; (d) NEW
  held-out set for ID/RS: 12 images drawn by a frozen seeded rule from
  the committed test generators that appear in NO prior census
  population (6 synthetic classes × 1 + the 6 real heldout/photos
  files not in the p1b cohort), checksums recorded at PC-00. Any
  population shortfall at execution = explicit disclosure, not silent
  substitution.
- **Budgets** (child-process deadline policy, per-rung timeout =
  min(rung remaining, frozen cap)): rung 25 min, per-track 2.5 h,
  global 10 h — enforced from ONE persisted clock; overruns and
  censored rows reported verbatim, never truncated.
- **Exact decoding gate**: every measured wire round-trips
  `manifold verify` rc==0; byte-parity failures abort the offending
  rung with a censor marker.
- **Artifacts**: `research/fc1/` only — population.json, per-rung
  JSONL/CSV with resume, extracted-equations doc, proofs/ (SMT + e-graph
  dumps), traces/, summary JSON, SHA-256 MANIFEST.md. Docs record at
  `docs/mnf-fc1-record.md` after execution.
- **Conditional execution / abort discipline**: each track opens with
  an entry-hypothesis gate (below); a branch that fails its gate closes
  immediately without implementation work. Numerical verdict thresholds
  below are FROZEN before measurement and never moved afterward.

## Track PC — Probability Construction (PC-00..05)

Entry hypothesis: the production probability construction is fully
captured by a finite, exactly-stated equation set, and its
state/quantization structure admits a canonical form that is provably
wire-neutral. Gate: PC-01's extracted equations must reproduce
production per-byte probability vectors and coding-interval sequences
byte-exact on the frozen cohort; failure closes PC without PC-05
(candidate definition) work.

- **PC-00** Freeze + harness: population.json, binary vintage, the
  cohort checksum rule, the measurement harness design (no code run).
- **PC-01** Production equation extraction, verbatim: MixCtx
  probability blend (SCALE fixed-point composition, remainder-to-slot-0
  rule, zero-clamp ≥1), warm-parent weight λ = n0/(n0+n), context key
  derivation (prev/prev2/prev3 → ctx), fast/slow count updates
  (COUNT_INC, sf/ss sums, cap-rescale halving), share_step parent
  coupling, build_parent_tree, the 256-entry u32 categorical
  construction (normalization + rounding + frequency repair), and the
  complete range-coder interval updates with the 24-bit precision
  constraints. One trace-validated markdown artifact; byte-exact
  validation column.
- **PC-02** State-space equivalence census: which context-index
  sequences produce byte-identical (probability vector, cdf, count
  state) trajectories; measure equivalence-class counts and sizes on
  the cohort (this is a census of the EXISTING state space — not an
  allocation change; LTCB distinctness holds per the audit table).
- **PC-03** Quantization equivalence classes: which real-valued
  probability vectors map to identical u32 quantized vectors;
  dead-zone widths, rounding-class counts, and the exact repair rule
  that keeps the categorical normalization; evidence table per backend
  (4/6/7) on the cohort.
- **PC-04** Exact sufficient statistics: identify the minimal
  per-context statistics the production mix actually consumes, then
  constructively verify sufficiency: states with equal sufficient
  statistics produce identical outputs (constructive witness pairs on
  the cohort; failure = the statistics are NOT sufficient, recorded).
- **PC-05** Canonical-construction verdict: IF PC-01..04 establish the
  entry hypothesis, freeze a canonical probability/state construction
  definition with parity obligations (exact probability-vector,
  cumulative-frequency, model-state, winner + tie-break rank,
  production-wire parity) and a parity-harness design. No
  implementation, no precision reduction, no vector caching, no fused
  backend evaluation, no buffer reuse (R3 closures) — definition only,
  for separate authorization.

## Track ID — Information Deficit (ID-00..06)

Entry hypothesis: predictive-information measures on the production
models are causally valid and estimator-stable enough to separate
predictive content from serialized economics. Gate: ID-00's
distinctness audit (LTCB/tensor/Boltzmann/context-allocation) plus
estimator validation must pass, else ID closes after ID-06's
descriptive economics with no inferential claims.

Frozen estimator rules: matched k-NN (Kozachenko–Leonenko) and plug-in
conditional-entropy estimators with the SAME k on both sides of every
comparison; causal evaluation = predictor conditions only on bytes and
model state strictly available before the predicted symbol; 95%
bootstrap CIs (n=1000); effect floor for any "different" verdict =
CI-separated ≥ 0.01 bits/symbol; fully charged model descriptions =
the complete production context/state is included as conditioning,
never a proxy.

- **ID-00** Distinctness + estimator freeze (the audit table row above
  made mechanism-specific; estimator parameters frozen).
- **ID-01** Causal conditional information of production contexts:
  I(next byte; past | production ctx state) per fixture on the held-out
  set, predictive bits per symbol, with charged models.
- **ID-02** Predictive sufficiency: residual information
  I(next; past_raw − past_via_key) after the production context key —
  measures whether the key discards predictive content (diagnostic; NO
  context-allocation mechanism is proposed, per the LTCB closure).
- **ID-03** Statistically justified context equivalence: contexts whose
  conditional distributions are indistinguishable at matched estimator
  CIs (CI-overlap census); classification only.
- **ID-04** Predictive synergy/redundancy between the production
  families (portfolio backends, atlas/geom/planar branches): bounded
  conditional-information decomposition, measured on held-out only.
- **ID-05** Information-bottleneck characterization of the
  context→prediction channel (compression of the context representation
  at matched predictive information) — measurement and curve
  characterization ONLY; any allocation change would be a new mechanism
  requiring its own authorization.
- **ID-06** Serialized-economics separation: predictive bits (model
  cross-entropy on held-out) vs actual wire bytes for the identical
  population; the gap decomposed into coder interval inefficiency and
  container overhead, reported in bits/symbol AND bytes — the two
  ledgers are never mixed in one claim.

## Track RS — Representation Selection (RS-00..06)

Entry hypothesis: inexpensive mathematical fingerprints measured on the
raw image correlate with the economic winner among EXISTING
representations, on this population, at measurable confidence. Gate:
the oracle (RS-01) must be measured first; fingerprint analysis runs
only against the completed oracle. This is a predictability census —
NOT an adaptive profile, NOT a search-ordering change (R2/P3
dispositions preserved verbatim).

- **RS-00** Freeze + oracle protocol: per fixture, full-candidate
  evaluation over existing CLI forms (--mnf8={balanced,maximum},
  --mnf6, default) plus the existing exhaustive instrument
  (`MNF17_P1D6_EXHAUSTIVE=1` oracle where applicable); oracle = min
  wire with walls/RSS; large fixtures bounded by child deadlines with
  explicit censors; 2 held-out images reserved as oracle-holdout.
- **RS-01** Fingerprint extraction census (frozen feature set): byte
  histogram moments (k1..k4), per-tile variance + planar gradient
  energy, run-length class counts, byte-range/tile extremal stats —
  all computed from raw pre-encode data, per-fixture cost measured.
- **RS-02** Fingerprint→oracle ranking: Spearman/Kendall between
  features and (winner family, wire rank, regret); confusion matrix of
  predicted vs actual winner; calibration split = 60% of the census
  set, evaluation on the remaining 40% + the oracle-holdout pair.
- **RS-03** Regret + retained savings: wire delta of
  fingerprint-chosen representation vs oracle winner and vs the shipped
  default, per fixture, with feature cost added to the wall account.
- **RS-04** Uncertainty + abstention: report the regret/coverage curve;
  frozen decision rule — a fixture is "feature-eligible" when predicted
  confidence ≥ τ with τ chosen on the calibration split only; retained
  savings = share of aggregate (default − oracle) bytes kept under
  abstention.
- **RS-05** Failure and censoring analysis: classes where fingerprints
  fail (expected: held-out photos), censored large arms excluded from
  all fits.
- **RS-06** Predictability verdict against frozen thresholds:
  "predictable" requires selection regret ≤ +2.0% wire vs the oracle
  winner on ≥70% of feature-eligible fixtures AND ≥90% of the aggregate
  oracle-vs-default savings retained under abstention AND feature cost
  ≤ 1% of the default encode wall. Verdict is feasibility-only; any
  use would be a separate adaptive-profile authorization (R2's
  adaptive_justified = FALSE is untouched and remains the bar that
  killed the LAST adaptive attempt).

## Track CM — Computational Mathematics (CM-00..06)

Entry hypothesis: extracted production arithmetic circuits admit
exactly-equivalent, machine-arithmetic-preserving rewrites that are
measurably faster than the optimized native production code (the
control). Gate: CM-03 evidence (proof or explicitly bounded
equivocation-free domain evidence) is required BEFORE any CM-04 micro
qualification; approximate probability calculations NEVER substitute
for exact-equivalence claims. Distinctness: all candidates audited
against HP8-R's documented floor (no dense materialization), BZ16
vector reuse (closed as authorized-only), and R3 V1 (measured
negative) / V2 (deferred, untested — its definition is a neighboring
family to audit, not to reopen).

- **CM-00** Arithmetic-circuit extraction: from the PC-01 equations,
  explicit integer/fixed-point circuits (blend multiply-shift, quantize
  + repair, weight log2 + ±20 clamp, count/rescale, coder interval
  arithmetic) with trace validation against PC-01's byte-exact column.
- **CM-01** Symbolic simplification census: equality saturation
  (e-graph) over the extracted circuits; verified identity count +
  dump under research/fc1/proofs/.
- **CM-02** Exact-reformulation enumeration: identity families that
  preserve machine arithmetic (strength reduction, reassociations with
  overflow-free bounds, table-free closed forms); each candidate named
  with its touched circuit nodes. No dense-materialization proposals.
- **CM-03** Formal equivalence evidence: SMT bitvector proofs (or
  explicitly bounded domains with machine-checkable obligations) per
  candidate; verdicts: proven / bounded / unproven. Unproven candidates
  stop here.
- **CM-04** Performance control + micro qualification: the optimized
  native production code is the performance control; a candidate
  qualifies for CM-05 only with measured ≥1.3× vs the control on the
  extracted-circuit microbench (frozen threshold) AND byte-identical
  parity obligations (R3-04-grade: probability-vector, cdf, state,
  winner + tie-break rank, production-wire).
- **CM-05** Production-path qualification design: end-to-end wall +
  RSS on the frozen cohort with child deadlines and instrument-off
  parity gates; microbenchmarks alone never qualify (R3 lesson
  encoded).
- **CM-06** Disposition: earned/not-earned per the gates; a track that
  fails its entry hypothesis closes without implementation — recorded
  in the ledger as a preserved negative with its evidence.

## Deliverables after (separately authorized) execution

Per-track rung dispositions PC-00..05 / ID-00..06 / RS-00..06 /
CM-00..06; extracted production equations (PC-01) and circuits (CM-00)
as trace-validated artifacts; distinctness audit rows with
mechanism-specific verdicts; conditional-closure records for any
branch failing its gate; predicted-vs-oracle economics for RS; proof
corpora for CM; per-fixture CSV/JSON + traces under research/fc1/;
SHA-256 MANIFEST; `docs/mnf-fc1-record.md`; ledger + CHANGELOG
amendments. Production HOLD, wire parity, v1.17.2, P3 OFF-by-default
and all prior closures preserved; no production promotion, wire-format
change, profile promotion or publication is authorized by FC1.
