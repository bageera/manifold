# MNF-DP3 — Effective Operators and Conditional Uncertainty: pre-registered protocol

Status: PRE-REGISTERED before any execution — RETURN-ONLY. This commit
returns the protocol, the distinctness audit, the population design and
unexecuted reproducible probes under research/dp3/ plus a SHA-256 manifest
of the preparation package. No trajectories are dumped, no clock starts,
no measurements run until the operator separately authorizes execution.
Research-only; NO production implementation, wire change, release
candidate or automatic successor (no DP4) follows under any outcome.

## 0. Entry discipline (records read)

The committed records were read before this protocol was written:
docs/mnf-dp1-record.md (+ dp1-protocol, dp1-distinctness, evidence CSVs),
docs/mnf-dp2-record.md (this program's immediate predecessor),
docs/mnf-hp1-record.md (families A/B/D at/below noise level; X_lu/ud/flat
+5.05–5.11 bits/krow held-out at λ*=0.10 = "the only reproducible
conditional information"; near-neighbor λ=0.02 survivors +0.7–1.4 krow
above permutation controls with per-image std ±2 spanning zero),
docs/mnf-hp2-record.md (A2 γ*=1.0; MIX-X_lu +132 B/archive ≈ +0.04%,
98,304/6,192 params, net-negative MDL standalone), docs/mnf-hp8-0-record.md
(backends 742.9–761.5 ns/symbol, twin-loop ≈ 100% share, MixCtx 4,104 B,
65.9–164.8 KB state, corpus 768,303 B), docs/mnf-hp8-e-record.md (E3
CLOSED interface-blocked; E4 exact integer arithmetic CLOSED NEGATIVE),
docs/mnf17-p2ab-audit-record.md (tensor probability hypothesis CLOSED for
the measured production scope; no deficit for any factorized arm),
docs/mnf-fc1-record.md (estimator-invalid finding: retrospective plug-in
estimates are not recoverable bytes), docs/mnf18-r3-record.md (V1
probability-vector buffer reuse audit PASS as placement-only; V2 SIMD
recorded-not-prototyped). All measured negative dispositions preserved.

Explicitly EXCLUDED from candidacy (previously failed or closed
mechanisms, not reopened under new names): repackaged context splitting
(HP8 mix composition), probability tilting (HP2's γ/temperature tilt and
BZ16), dense tensor factorization (P2-A/B), vector caching as stored
model parameters (MIX-X_lu family), per-pair parameter allocation
(HP1's C(b,F,y) corrector with per-neighbor parameters), previously
rejected conditional correction mechanisms (HP1 corrector, FC1's closed
correctors). An operator enters only with a distinct computable
consequence defined in this protocol.

## 1. Mission

Determine whether mathematically distinct, decoder-computable effective
operators reveal conditional dependencies that the production probability
models do not economically capture — measured CAUSALLY against the exact
production posterior, with every parameter, selection and signaling cost
charged, and with qualification restricted to a frozen, previously unused
population.

## 2. Production comparator interface (the DP1-E repair)

The committed, env-gated production census instrument is the comparator
source: `cargo test --release mnf_hp1_census_dump -- --ignored
--nocapture` with `MNF_HP1_OUT=<dir>` and `MNF_HP1_FILES=<list>` driving
arbitrary fixtures (committed Rust test, research-side invocation; NO
src/ changes, NO wire change). It emits per-symbol trajectories of the
production model (semantics per docs/mnf-hp1-record.md and the committed
module documentation at src/mix_coder.rs). DP3-01 replaces DP1-E's
disclosed order-1 comparator substitution with these exact production
trajectories; decoder-accessibility is asserted (the trajectory fields are
production-side computable state). Three ledgers stay separate: (i)
retrospective/plug-in information estimates (FC1: never billed as bytes,
reported only as diagnostics), (ii) causal prequential gains
(cumulative, symbol-ordered, parameters frozen before each symbol's
prediction), (iii) serialized bytes (wire model with the 32-byte framing
+ zlib-9 sections; in-arm meter).

## 3. Rung definitions

### DP3-01 — Production comparator
Dump production trajectories for the population (fixture list frozen in
the population doc); verify per-symbol counts against the wire symbol
counts; compute the production model's own self-entropy baseline; census
the DP1-E families (scale, block-position, flatness) causally against
production P. Deliverable: the firing-surface table with the production
comparator replacing the substituted one, per-family, per-fixture, with
bootstrap CIs (over fixtures, per DP1-E) on the causal gains.

### DP3-02 — Control integrity
Repair the DP1-E NEG-guard defects (DP1's f23/f24 λ-overfit rows):
controls are independent, shuffled, randomized and deliberately
structured — permutation controls preserving per-context marginal
statistics, shuffled-symbol controls, keystream-structured positive
controls with declared parameters. Hindsight/leakage/bias audit: every
operator's parameters (λ grids, feature selections, normalizations) are
frozen on DEV fixtures only and applied unmodified on qualification; the
audit table records which parameters were tuned where. An operator whose
gain survives only under hindsight selection/leakage/estimator bias is
rejected with the control evidence recorded.

### DP3-03 — Predictive-state equivalence
Census over decoder-accessible production states: (a) instantaneous
probability equality (exact vector/state-value collisions in the
trajectory stream); (b) persistent transition equivalence (states whose
NEXT-distributions coincide across occurrences — measured on the dumped
transition pairs); (c) approximate predictive similarity (bucketed
distance census, declared buckets); (d) exact coding-interval equivalence
(interval-relevant equality under the committed constriction ranges).
Deliverable: the state-collision census with counts, class sizes and the
measured predictive spread WITHIN claimed classes. Distinctness: no
stored vectors as parameters (MIX-X excluded) — this is a counting/ID
experiment; any operator built on claimed classes advances only through
DP3-05/06 machinery with its parameters charged.

### DP3-04 — Coarse-to-fine interactions
Operator class: raster-preceding coarse-class features. Definition
(frozen): the coarse value of a 2×k block is defined ONLY over its
raster-preceding constituents (strict causal dependency — constituents
AFTER the predicted cell in raster order are invisible); the feature is
the GF(256) XOR-digest class of those constituents and its 8-bit bucket.
Decoder state required: the already-decoded prefix (no lookahead).
Audit against previously measured spatial (HP1-A L/U families),
coordinate, classification and context features BEFORE any measurement:
the audit table in the distinctness doc states what each prior family
already conditions on; OF-5 claims marginal value only beyond it.

### DP3-05 — Effective operator discovery (frozen candidate families)
FIVE families, frozen before any observation; parameters live only in
this table; no family may be added after observation; no unlisted family
may run:
- **OF-1 scale-coupled conditional (control-bearing vs DP1-E)**: feature
  f = the block-position/scale class from DP1-E's scale family, evaluated
  against PRODUCTION P (the new object being measured is the marginal
  value of the feature GIVEN the production posterior). Parameters: block
  class table (frozen from dev), λ grid {0, 0.01, 0.02, 0.05, 0.10}
  selected causally per fixture from dev only.
- **OF-2 block-position entropy-surface (control-bearing vs DP1-E)**:
  per-block position feature predicting production-uncertainty level;
  same causal λ discipline; distinctness: DP1-E measured vs the disclosed
  order-1 comparator, never vs production posterior.
- **OF-3 flatness/equality indicators (control-bearing vs HP1)**: the
  HP1-X_lu/ud/flat indicators re-evaluated causally against production P;
  the audit bar is HP1's published +5.05–5.11 krow and the DP1-E "at/below
  HP1's numbers, no claim" disposition.
- **OF-4 state-class indicator (genuinely new)**: binary feature = the
  DP3-03 state-repeat class of the current production state (frozen
  dev-class table); charged parameters = table + signaling.
- **OF-5 raster-preceding coarse-class operator (genuinely new)**: the
  DP3-04 feature; parameters = class table + λ grid, dev-frozen.
For each family the evidence row records: mathematical definition,
independent parameters, required decoder state, normalization and
stability (GF/byte arithmetic only; no floating-point re-derivations
billed), discovery cost (candidate evaluations), model-description cost
(table + selection signaling, metered), arithmetic complexity (ops vs the
production 742.9–761.5 ns/symbol budget), and the distinction row from
the excluded mechanisms.

### DP3-06 — Interaction attribution
Marginal-value measurement: for each operator O with feature f and causal
parameter freeze, measure cumulative log2 of the posterior ratio
r_t = P_prod(y_t | prefix) vs the O-augmented probability (the production
posterior re-weighted by the feature's causal odds from its dev-frozen
table) over the whole stream — the gain is the feature's value BEYOND the
production model's own posterior (the production model conditions on its
full internal state; anything additive to that is genuinely additional).
Matched causal controls per operator (marginal-preserved permutations,
shuffled) run in the same arm; attribution is mutually exclusive: a gain
credited to O must survive the controls and must not be reproducible by
any frozen exclusion mechanism's published bar. Plug-in information
estimates are diagnostics, never bytes (FC1 inherited).

### DP3-07 — Computational mathematics
Per operator: ops/symbol vs the production 742.9–761.5 ns/symbol budget
(counted, not assumed — the counted additions/lookups are recorded);
wall time and RSS from the arm accounting; scaling with symbol position.
Exact-equivalent candidates: any claim of coding-interval/probability-
vector identity must hold bit-exactly in the arm (asserted) wherever
identity is claimed; approximate claims never present themselves as
exact.

### DP3-08 — Causal economic gate
Cumulative prequential gain vs production P (ledger-ii only), with all
additional parameter, selection and table costs charged symbol-wise via
the wire model. Advancement floor: CI-separated ≥ 0.01 bits/symbol
(bootstrap over fixtures) AND the standing ≥ 1,000 B aggregate economic
pool ⇒ eligibility for DP3-10's separately authorized isolated coding
probe. If no mechanism identifies a meaningful causal surplus, DP3 CLOSES
without building an encoder — recorded as Measured negative (no encoder).

### DP3-09 — Qualification transfer
Qualification population: NEW previously-unused synthetic natural-class
fixtures (population doc group Q), frozen and digested at DP3-00,
produced through the SAME production dump instrument on their same-content
PNGs; operator parameters and candidate-selection policies never touch
qualification data (dev-frozen tables only). Natural-image qualification:
UNAVAILABLE — the DP2-R1 repository audit is inherited by reference
(every natural image in the repository is in a prior population manifest
or a lossy derivative); re-audited at DP3-00 and re-stated in the record.
Synthetic qualification never substitutes for the unavailable tier.

### DP3-10 — Serialized qualification
Only candidates clearing DP3-08's gate may be considered for a SEPARATELY
AUTHORIZED isolated coding probe (in-memory research wire; no format
change): complete serialized accounting (32-byte framing + sections),
byte-exact reconstruction assertion, comparison against the strongest
matched production controls (B8 CLI rows on identical content/channels —
R4 discipline inherited from DP2 with PNG-twin materialization for
constructed fixtures). DP1/DP2 qualification thresholds preserved.

### DP3-11 — Closure
Outcome vocabulary (two added levels per this program): MATHEMATICAL
positive (exact statement established: e.g. state classes, operator
identities), PREDICTIVE positive (causal CI floor cleared vs production),
SERIALIZED positive (DP3-10 gate cleared), Measured negative,
Instrumentation-limited, Unresolved. Record + MANIFEST + ledger + CHANGELOG
at closure; commit/push/verify.

## 3a. Review amendments DP3-R1..R5 (incorporated before execution)

**DP3-R1 — production anchoring.** The dump trace CSV (gzip) carries per
symbol: pos,y,cls,lane,pix,tx,ty,tw,th,mode,py,rk,ent,pmax,l1..l32,
u1..u32,dg,pa,pb,vi,vu with py/pmax as fixed-point 2^24 production
probabilities and ent as bits×256; the per-image companion file carries
FULL 256-entry probability vectors for the first min(vec_cap, rows)
symbols (committed cap 40,000; MNF_HP1_VEC_CAP at the committed default).
Reconciliation: per fixture, trace-row count vs the ledger's
rows/vec_rows, pick_backend/pick_len vs the B8 payload, and the wire
symbol count — asserted in-arm. Carrier identities (backend pick, per-row
mode) are recorded with the row. HP1's known MODE-COLUMN
instrumentation limitation is carried forward: an unavailable or constant
instrument field is recorded and the affected investigation is classified
INSTRUMENTATION-LIMITED — never read as evidence that a dependency does
not exist. The full-vector census beyond the 40,000-row capped prefix is
likewise instrumentation-limited (not a negative); the operators run on
per-symbol fields that every trace row carries.

**DP3-R2 — operator distinctness.** OF-4's feature is the
OCCURRENCE-PATTERN (repeat-index bucket) of a production state — prior
families (HP1 texture/entropy/rank/flatness features; backend/cls classes)
condition on VALUES, never on occurrence history; the audit row states
the identity risk: if the margin equals the (pb-value)-conditioned
mixture's, OF-4 records the identity, not the novelty. OF-5's feature is
the GF(256) XOR digest of the walk-preceding (l1, u1, pa, pb) — a PAIRED
JOINT bucket, beyond HP1-A's per-feature linear L/U mixes by
construction; the identity rule is armed the same way. Renaming an
existing feature is not a mechanism: each family's evidence row records
the exact feature expression, and OF-4/OF-5 additionally name the prior
feature they must exceed.

**DP3-R3 — decoder causality.** Refined: OF-5 is defined ENTIRELY on
dumped walk-preceding fields (l1, u1, pa, pb — every one designated
decoded-earlier by the committed walk contract: "pa/pb = same-position
bytes of the other lanes (in walk order, lower lane index = decoded
earlier in both layouts)"). No raster-order assumption is used anywhere
in DP3; a candidate needing decoder-unavailable information is either
transmitted and charged or rejected on contact.

**DP3-R4 — economic attribution.** The gate is
G_net = Σ_t log2(p_t(x_t)/q_t(x_t)) − L_parameters − L_selection −
L_signaling, summed over ALL symbols (losses included; no positive-only
summation), with mutually exclusive attribution: no retrospective
operator selection without charging its selection mechanism, and no
combining mutually exclusive operator gains. Passing G_net at the frozen
floor establishes an economic HYPOTHESIS only.

**DP3-R5 — controls and population.** NC-5 (structured tile dependency):
the instrument must DETECT the introduced dependency (a scale-sensitive
operator that fails NC-5 = instrument defect, not a mechanism result);
NC-6 (constant): operators claiming gains on constants are recorded as
smoothing-asymmetry artifacts (DP1-E arithmetic inherited) and excluded
from information claims. Natural-image qualification remains UNAVAILABLE;
the natural reference census informs applicability only, and NQP
synthesizers never establish natural transfer.

## 4. Frozen budgets and thresholds

- Child deadline 120 s per arm; the production dump invocation 600 s per
  fixture (Rust test, separately declared — the dumps are the comparator
  source, not candidate arms).
- Per-rung budgets: dumps ≤ 25 min; DP3-01 ≤ 30 min; DP3-02 ≤ 20 min;
  DP3-03 ≤ 20 min; DP3-04 ≤ 15 min; DP3-05+06 ≤ 30 min; DP3-07 ≤ 15 min;
  DP3-09 ≤ 20 min; DP3-10 (only if gated) ≤ 20 min; summary/manifest
  within the global cap. Global ≤ 3 h; ONE persisted clock
  (research/dp3/.clock.json); censors recorded verbatim.
- Advancement thresholds: causal gain CI-separated ≥ 0.01 b/sym
  (bootstrap over fixtures) AND ≥ 1,000 B aggregate pool; qualification
  reproduction on the frozen Q tier; zero false discoveries on controls.

## 5. Artifact layout

  docs/mnf-dp3-protocol.md (this file), docs/mnf-dp3-distinctness.md,
  docs/mnf-dp3-population.md, docs/mnf-dp3-record.md (post-execution)
  research/dp3/dp3_probes.py (pre-registered, unexecuted),
  research/dp3/manifest.py, research/dp3/MANIFEST.md (preparation
  manifest now; post-execution manifest at close), population.json +
  .clock.json + evidence/ + summary/ on authorized execution.

## 6. Authorization state

Preparation and pre-registration ONLY. Execution is separately authorized;
on authorization, DP3-00 (population materialization + trajectory dumps)
starts the persisted clock and every rung runs under its frozen budget.
No automatic DP4, no native implementation, no wire-format change, no
release authorization under any outcome. Production HOLD, v1.17.2, wire
parity, P3 OFF and every prior closure preserved.
