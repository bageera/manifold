# MNF18-R2 — Profile Economics and Bounded Search: pre-registered protocol

Status: PRE-REGISTERED before execution — RETURN-ONLY (authorizing memo
2026-12-05, "MNF18-R1 Closure and MNF18-R2 Preparation"; awaiting the
separate execution authorization; this commit returns the protocol and
nothing else). No probe code, no runs, no production modifications, no
wire tags, no header changes, no mathematical families, no automatic
promotion. Production HOLD active throughout.

## R1 baseline carried into R2 (accepted at GH 31ba704 / GL 6a653c3)

- Only compression opportunity passing the frozen R1 entry criterion:
  EXISTING profile selection — `--mnf8=balanced` −39.3% / `--mnf8=maximum`
  −43.0% wire vs the shipped-default MNF5 on the 36-fixture census
  population, at 6.5×/42× encode wall (model loop 99.5% of candidate-eval
  wall), RSS ≤ 115 MB, and large-image cap failure from the UNCONDITIONAL
  MNF9 exact-generative arm (2048² > 300 s, 4096² > 580/600 s).
- Excluded as v1.18.0 candidates by the memo: container framing
  (measured ≤2.6%), degenerate constant-field representations, small-image
  overhead. The 17 B external witness stays separately recorded. R1's
  timing-instrument limitations (parent-side clock defect repaired to
  child-side `real` + CLI-ms; stage-C variance band), per-rung deviations
  (C 3,965 s, D 532 s) and unclassified wire buckets are carried as
  standing disclosures.

## Objective

Make existing Manifold compression capabilities computationally
practical — attribute where the profile gains and costs actually come
from, measure retention under bounded search, and determine with frozen
numerical thresholds whether an economically practical ADAPTIVE profile
is justified using existing supported wire mechanisms. The intended
v1.18.0 objective is computational practicality, not additional
compression mathematics.

## Boundaries (fixed by the memo)

Prior negatives stay closed and are NOT re-measured except where an R2
rung reads them as historical context: P3 ordering (isolated candidate
stays in-repo OFF by default; no ordering experiments), P2 closed
mechanisms, XM substitution/numeration production eligibility, harmonic
reconstruction, DEC spanning trees, LTCB, HP/BZ16 dispositions, and the
naive mixed selector. Any adaptive profile, search-policy change or
native optimization requires SEPARATE implementation authorization
after measured diagnostic evidence. No new wire tags, header changes,
mathematical representation families or automatic promotion. v1.17.2,
HOLD, wire compatibility, all research closures preserved.

## Rungs R2-00..R2-11

- **R2-00 Freeze + harness.** Same frozen population as R1 (36 census
  fixtures + synth_2048_lcg + synth_4096_lcg + the synthetic
  solid/gradient size sweep; same seeds), same binary vintage rule
  (release binary built once at the current tree, digest in the
  manifest, no source edits during the census), child-side timing ONLY
  (`/usr/bin/time -l` `real` footnote + CLI ms field, divergence-gated
  medians — the R1-repaired instrument), interleaved repeats, per-fixture
  JSONL rows with resume-skip, budget-censoring markers. Instrument-alive
  checks first: wire digests must reproduce R1's recorded default-wire
  digests on all 38 fixtures before any rung measures.
- **R2-01 Family attribution of the profile gains.** Per fixture, parse
  the shipped CLI's own attribution lines ([mnf8] st: literal, ycocg,
  exact/geom refs, color, transforms, backend, flags; [mnf9] pick lines)
  plus the wire backend byte, and decompose the balanced/maximum wire
  deltas vs the default wire into family shares: record-stream families,
  token arm, ycocg transform, reference/geom families, backend container,
  MNF9 pick. Measured only from CLI outputs + wire bytes; no encoder
  changes.
- **R2-02 Portfolio ablation (standalone and incremental).** Using
  existing CLI forms and env-gated instruments only: per fixture,
  measure each family's standalone contribution (arm sizes printed by
  the encoder) and the incremental chain default → balanced → maximum
  (extra bytes and extra wall per increment, per fixture). Zero source
  modifications; if an ablation requires a switch that does not exist,
  it is REPORTED as not-ablable-by-existing-instruments, never hacked.
- **R2-03 MNF9 exact-generative isolation.** Cost and compression
  contribution of the unconditional arm: wall of the arm (child-clock
  delta between the mnf8 arm completion and the mnf9 pick — measurable
  from repeated whole-run timngs on the frozen cohort plus the CLI's
  pick line), bytes delta on picks, pick frequency by class, and the
  large-image cap explanation (isolation runs censored at the frozen
  caps on 2048²/4096²).
- **R2-04 Model-loop and candidate-evaluation costs.** p1b instrument
  (frozen 6-file cohort, ≥3 repetitions, csv): t_full / twin_prep /
  twin_loop / twin_seal / walk_excl plus the model_calls column per arm;
  per-fixture D6 counters on maximum arms (dominated / completed /
  dom_symbols / mix_symbols / dom_streams). Aggregate: model-loop share,
  model_calls per byte, dominated-arm share of measured wall.
- **R2-05 Compression retention under bounded search.** On a frozen
  sub-cohort (the 5 synths + plaid_192 + coins + camera + noise-class
  representative), run the shipped bounded search vs the
  `MNF17_P1D6_EXHAUSTIVE=1` oracle arm (existing instrument): winner
  identity and wire bytes asserted equal per fixture (retention is a
  byte-equality gate, not a percentage), and measure the bounded-search
  wall saving (the certificate value). Any winner mismatch aborts per
  the frozen abort rule.
- **R2-06 Large-image search scalability.** Size sweep with EXPLICIT
  censoring: runs capped at the frozen 300 s (2048²) / 580 s (4096²)
  wall budgets produce censored-at markers, measured-so-far rows, and
  are never silently dropped; scaling fit (wall vs px) on the uncensored
  ranges only; the R1 large-image cap findings re-measured once for
  reproducibility.
- **R2-07 Compression/runtime/memory Pareto frontier.** Per fixture and
  per class: points (wire B, wall s, RSS MB) across shipped-default,
  balanced, maximum, and the R2-05 oracle cohort; dominance table +
  frontier points; wire and RSS exact integers, walls with the R1
  variance band disclosed (balanced/maximum arms ±0.3%..55% on the
  heaviest arms).
- **R2-08 Adaptive-profile feasibility VERDICT (diagnostics only).**
  Frozen thresholds, pre-registered HERE before any measurement:
  (a) retention gate — any profile variant must keep byte-identical
  winners vs the shipped profile on every measured fixture;
  (b) wall gate — projected wall reduction ≥ 2.0× vs maximum on the
  frozen cohort (matched conditions);
  (c) wire gate — projected wire within +2.0% of maximum on the frozen
  cohort;
  (d) marginal-gain gate — an adaptive arm activation is economically
  visible only at ≥ 50 B saved per marginal second on the class
  aggregate (chosen against the R1-measured scale of dominated-arm
  savings);
  (e) scale gate — projected 2048²/4096² large-image runs inside the
  frozen R1 caps (wall ≤ 300 s / 580 s class, RSS ≤ 2,500 MB).
  The rung measures the quantities (marginal bytes per arm-second by
  class, per-arm wall costs from R2-04 data) and returns a MEASURED
  verdict on whether an adaptive profile justified by (a)-(e) is
  constructible using existing supported wire mechanisms. It does NOT
  design or implement one: that is the separate implementation
  authorization.
- **R2-09 Memory and transient footprint.** RSS medians per profile vs
  pixels across the sweep and large synthetics (censored where capped);
  transient allocation signals from existing instrument counters; no new
  Rust instrumentation.
- **R2-10 Wall-column validation + integration.** Independent re-check
  pass on a frozen sample (3 fixtures × all profile arms × 3 reps):
  every wall column re-measured child-side and compared to the census
  columns with the divergence gate; discrepancies disclosed and the
  affected rows re-measured. Integrates all rungs into the ranked
  evidence table for the record.
- **R2-11 Closure record.** research/r2/ artifacts + JSON/CSV per rung +
  MANIFEST (SHA-256); docs/mnf18-r2-record.md with per-fixture,
  per-class and aggregate tables, the R2-08 verdict, censoring ledger,
  budget accounting, and the revised-v1.18.0 recommendation for the
  separate authorization; ledger + CHANGELOG updated; per-remote commit
  push with ls-remote read-back.

## Frozen before execution

- **Population/binary/instruments:** identical to R1 (no fixture design,
  no new instruments, stdlib drivers under research/r2/, xm0 png helpers
  reused); profiles: shipped-default (primary), `--mnf8=balanced`,
  `--mnf8=maximum` (compound flag form only), `MNF17_P1D6_EXHAUSTIVE=1`
  oracle on the R2-05 sub-cohort only; `MNF17_P1D6_STATS=1` counters as
  in R1; p1b cohort frozen (6 files), ≥3 repetitions.
- **Budgets, independently enforced:** ≤20 min per rung (a rung that
  hits its budget returns measured-so-far rows plus explicit
  censored-at markers; never silently truncated) and ≤2 h census total
  (on breach, remaining rungs are marked not-run and the record
  documents exactly what was executed).
- **Measurement definitions:** wall = child-side clock, medians of ≥3
  interleaved repeats, divergence gate (relative tol + 0.08 s absolute);
  byte counts, RSS and counters exact integers; per-fixture → per-class
  → aggregate with sums landing exactly; censored runs never enter mean
  or scaling fits.
- **Thresholds:** the R2-08 gates (a)-(e) above are frozen BEFORE
  measurement; no threshold may move after observations. Retention is
  byte-identity (100%); it cannot be traded below 100% by any threshold.

## Abort conditions (frozen)

Wire digest change on any reproduction check (environment contamination);
any winner/byte mismatch in R2-05's retention gate; a decoder `verify`
failure on any roundtrip; any production source edit during the census;
an instrument divergence beyond the gate that a re-measure cannot clear.
Thresholds frozen before execution; none may move after observations.

## Deliverables (on the execution authorization)

research/r2/ drivers + per-rung JSON/CSV + MANIFEST; docs/mnf18-r2-record.md
(R2-08 verdict + Pareto frontier + censoring ledger + budget accounting);
ledger + CHANGELOG updated. Nothing merged, promoted, released or
published; v1.17.2, HOLD, wire compatibility and all closures preserved;
the isolated P3 candidate stays OFF by default.
