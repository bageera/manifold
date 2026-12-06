# MNF18-R3 — Native Model Execution and Search Isolation: pre-registered protocol

Status: PRE-REGISTERED before execution — RETURN-ONLY (authorizing memo
2026-12-05, "MNF18-R2 Closure and MNF18-R3 Preparation"; awaiting the
separate execution authorization; this commit returns the protocol and
the exact proposed instrumentation scope, nothing else). No probe code,
no runs, no shipped-binary modification. Production HOLD throughout.

## R2 baseline carried into R3 (accepted at GH 2acd7f6 / GL 8a6b1cd9)

- Gate dispositions preserved verbatim: (a) PASS, (b) PASS 6.74×,
  (c) FAIL +6.36%, (d) FAIL negative marginal B/s in every class,
  (e) FAIL large-image caps; **adaptive_justified = FALSE**; no
  adaptive-profile implementation or v1.18.0 publication authorized.
- **R2-05 is six completed byte-identical exhaustive comparisons with
  two censored comparisons (coins, camera). It is NOT a complete
  eight-fixture retention qualification** and is recorded exactly that
  way in the ledger.
- Standing disclosures carried: stage-A rung-budget overrun (2,210.9 s,
  in-flight capped arms), timing-validation scope (3 fixtures × arms ×
  3 reps, divergence-gated), incomplete model-call decomposition
  (call-frequency vs per-call cost unseparated), MNF9 attribution
  limitations (whole-run delta only; not-ablable by existing
  instruments).
- The measured lever this protocol attacks: model loop = 99.5% of
  candidate-eval wall (R2-04, 1 p1b pass — repetition censored); the
  unconditional MNF9 exact-generative arm is the large-image blocker.

## Objective (two tracks only)

Determine whether the computational cost of existing Manifold
compression capabilities can be materially reduced through (A)
distinct native implementation improvements in the model loop and (B)
independently justified MNF9 search-execution policies. Both tracks are
diagnostic; every implementation step beyond the frozen diagnostic
patch scope requires separate authorization.

## Boundaries (fixed by the memo)

No production promotion, default-profile change, new wire
representation, mathematical-family expansion or release publication.
Preserve v1.17.2, production HOLD, all previous research closures, P3
OFF by default (correctness-qualified, economically unqualified). Audit
every proposed optimization against prior P1, P2, P3 and HP8
mechanisms; previously rejected mechanisms are NOT reopened. Any
size-dependent or computationally bounded MNF9 invocation policy
(search-policy class) requires separate qualification and is measured,
never implemented, under R3.

## Rungs R3-00..R3-11

- **R3-00 Freeze + harness.** Population: the matched R1/R2 set (36
  census fixtures, 2 LCG synthetics, the 14-entry size sweep, the
  6-file p1b cohort); binary-vintage rule (one instrumented build,
  one reference build, digests in the MANIFEST; research-only
  instrumentation is env-gated OFF in the reference build). Budgets
  enforced by CHILD-PROCESS DEADLINES: every subprocess receives
  timeout = min(per-rung remaining, frozen cap); a deadline kill
  produces an explicit "censored-child-deadline" marker — no in-flight
  arm is allowed to overrun a rung (this is the R2 stage-A lesson
  enacted). Child-side clocks (`real` + CLI-ms), divergence-gated
  medians ≥3, per-fixture JSONL with resume, explicit censoring.
- **R3-01 Model-call cardinality.** Extend the p1b instrument
  (research-only, env-gated `MNF17_P1B2_OUT=1`): per fixture × arm,
  exact model_calls cardinality, median/μs model-call latency, call
  count split by caller site, and per-arm loop wall (3 repetitions in
  r2/r3 budget permitting — the R2 single-pass censoring is resolved
  here or disclosed again). Byte/wire columns must reproduce R2's p1b
  values exactly (instrument-parity gate).
- **R3-02 Per-call cost attribution.** Within the existing model loop,
  decompose per-call cost into: probability-vector construction,
  cumulative-frequency/arithmetic cost, memory access (reference and
  tile reads), and fixed per-call overhead — measured with the same
  env-gated instrument (one counter per site; no reordering of
  evaluation; parity-checked against the winner/rank outputs so the
  instrument cannot change the loop's semantics). Deliverable: cost
  shares per site with confidence intervals from repeats.
- **R3-03 Optimization-candidate census + closed-mechanism audit.**
  Enumerate candidate optimizations surfaced by R3-01/02 (ledger
  records two prior candidates: backend-search vector reuse and
  SIMD-shaped reformulation — both promotion-authorized-only) plus any
  new distinct ones, and audit EVERY candidate against P1 (certified
  termination), P2 (closed mechanisms), P3 (ordering — closed),
  HP8 (entropy-representation gauntlet, exact
  probability-construction equivalence, dense-materialization floor,
  counters-incremental C4-A), and the BZ16/XM closures. Verdict per
  candidate: distinct / recorded-and-authorized-only / REOPEN (only
  "distinct" candidates may proceed).
- **R3-04 Frozen candidate definitions.** For every "distinct"
  candidate: exact change scope (isolated function or loop), parity
  obligations (exact probability-vector equality, cumulative-frequency
  equality, model-state equality, winner identity AND tie-break rank,
  production-wire parity on the full census), resource cap, and the
  measurement it must beat. No candidate is implemented under R3;
  definitions + parity harness design only.
- **R3-05 Isolated micro-measurement plan (harness only).** For each
  frozen candidate: a bench inside the existing p1b harness measuring
  the loop cost delta on the frozen cohort, PLUS the production-path
  wall comparison (R3-08) — microbenchmarks alone never qualify.
- **R3-06 Track B — exact proposed instrumentation scope (the patch
  proposal).** Research-only, two env gates in the release binary's
  research config (never shipped behavior):
  `MNF17_MNF9_OUT=1` — per encode, one CSV row per MNFx9 invocation:
  child-split wall inside vs outside the arm, invocation count, search
  nodes/rules considered, candidate payload size, pick boolean,
  bytes-vs-mnf8-arm delta; and `MNF17_MNF9_SKIP=1` — diagnostic
  ablation that skips the exact-generative arm (wire CHANGES; this is
  a measurement knob only and must be rejected from any ship shape).
  Files touched: the MNF9 entry point + the CLI encode path + a new
  research csv writer; the reference build (gates OFF) must produce
  byte-identical wires and walls within variance vs the R2 recorded
  census (instrument-off overhead gate). Skipped wire columns are
  diagnostic-only and are excluded from retention claims.
- **R3-07 Track B measurement rungs (with the patch, after separate
  execution authorization).** MNF9 invocation cost (arm wall split),
  incremental wire contribution (picked size vs mnf8-arm size vs skip
  size per fixture), winning frequency by class/size, search scaling
  (wall vs px on the sweep + large synthetics, child-deadline censored
  at the frozen caps), memory (RSS deltas per arm).
- **R3-08 Production-path qualification sweep.** End-to-end
  default/balanced/maximum walls on the census population for the
  instrumented build (gates OFF) vs the reference build: instrument
  overhead must be within the frozen variance gate and wires
  byte-identical, else the instrument is repaired before any
  measurement counts.
- **R3-09 Acceptance thresholds (frozen pre-measurement).**
  Track A: a candidate qualifies for a separate implementation
  authorization only at ≥1.5× model-loop wall reduction AND byte-
  identical wires on the full census AND winner/rank identity AND no
  RSS regression beyond the frozen gate. Track B: an invocation policy
  is "independently justified" only at ≥2.0× large-arm wall reduction
  with wire regression ≤2.0% on the census classes and large-image
  runs inside the frozen caps — measured as diagnostics; the policy
  itself is not implemented. Model-call frequency vs per-call cost
  decomposition is REQUIRED complete before any Track A threshold is
  evaluated (the R2 gap closed here).
- **R3-10 Validation + integration.** Timing re-check pass (frozen
  sample, divergence gate), censoring ledger, per-fixture/per-class
  tables, the audit table from R3-03, and the R3-09 evaluation.
- **R3-11 Closure record.** research/r3/ artifacts + MANIFEST
  (SHA-256); docs/mnf18-r3-record.md with rung dispositions, the
  candidate/audit table, Track A verdicts and Track B economics, the
  possibility-that-nothing-qualifies stated as a permitted outcome,
  and ranked recommendations returned for the separate authorization;
  ledger + CHANGELOG; per-remote commit with ls-remote read-back.

## Frozen before execution

Population/binary vintage/instrumentation definitions; child-process
deadline policy; the R3-09 thresholds; abort conditions (below); the
parity obligations of R3-04. No threshold moves after observation.

## Abort conditions (frozen)

Reference-build wire drift on any reproduction check; instrument-off
overhead breaching the variance gate after one repair attempt; any
parity-obligation violation in a micro-measurement (probability vector,
cumulative frequency, model state, winner/rank, wire); a decoder
`verify` failure anywhere; any modification leaking into shipped
behavior; global 2 h census budget exhaustion (remaining rungs marked
not-run and disclosed).

## Deliverables (on the execution authorization)

research/r3/ drivers + per-rung JSON/CSV + MANIFEST; docs/mnf18-r3-record.md
(R3-03 audit table, R3-04 candidate definitions + parity harness, R3-07
Track B economics, R3-09 verdicts); ledger + CHANGELOG. The exact
proposed instrumentation scope is R3-06 — nothing implemented, nothing
promoted, v1.17.2/HOLD/parity/closures/P3-OFF preserved throughout.
