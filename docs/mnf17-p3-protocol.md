# MNF17-P3 search-composition qualification protocol

Status: PRE-REGISTERED before execution (authorizing memo:
2026-12-04, MNF17-P2 acceptance). Research only; production HOLD. This
program is a SEPARATELY PRE-REGISTERED frontier, opened per the P2-C
record's composition finding and its gating memo. No probability
models, arithmetic, wire formats, or winner-selection semantics change;
no production promotion; census certification rates alone do not
authorize promotion. MNF-LTCB remains deferred until P3's closure
(authorized for consideration after; see docs/mnf-ltcb-0-protocol.md).

## Scope (per the authorizing memo)

The opportunity: the shipped production pick loop realizes the D0
certified-termination certificate at 41.5% of would-be mix symbol work
on the full corpus (P1-D6 counters), while the P2-C census's
cheap-first/rank-order incumbent regime certifies 65.348% of the SAME
certificate on the D3 census cohort — the same D0 bound, different
composition. P3 qualifies composition: incumbent discovery, candidate
ordering, and scheduling cost — under the standing native gates.

## Experiments

- P3-1 REPRODUCTION (matched native conditions: one build, this tree,
  same machine):
  a. Re-run the committed P2-C census
     (`MNF_P2C_OUT=<csv> cargo test --release
     mnf8::channel_diff::p2c_bounds_census -- --ignored`) on the D3
     cohort and confirm the 65.348% D0@256 certified share
     reproduces.
  b. Run the shipped production order over the SAME D3 cohort via the
     P3 instrument (below) and measure the shipped certified share on
     the same population. The matched gap (65.348% vs the shipped
     regime on the SAME cohort) is the P3 headline; cross-population
     numbers (41.5% full-corpus from D6) are context, not evidence.
- P3-2 INCUMBENT DISCOVERY + ORDERING: for each of the 8 D3 fixtures:
  pass-1 truth (every mix arm completes; `budget(inc = None)` whose
  completion payloads are byte-identical to the exhaustive encoders per
  the committed D6 gates), then two regimes over the shared records:
  - REGIME A — shipped composition (faithful simulation of the
    production pick sequence: per (predictor, layout) pair, cheap
    zstd19 references, then the zlib proxy class, then mix arms with a
    globally carried live incumbent; token arms last).
  - REGIME B — research D3 order (p1d5's committed order: cheap/cheap
    tier first, mix arms by (kidx, backend, reference), tokens last),
    same live-incumbent certified termination.
  Emitted per file and summed: certified/eliminated arms, would-be vs
  actually-run mix symbols, certified share, mix-loop wall.
- P3-3 DIFFERENTIAL (per protocol gates):
  - Winner identity: (size, rank) of the winner under pass-1 truth,
    Regime A, and Regime B — asserted equal per file.
  - Byte identity: the winner's assembled file bytes identical across
    all three.
  - Zero false eliminations: every certificate domination in BOTH
    regimes must satisfy `arm.size > incumbent` (the committed p1d5
    panic check); any violation fails the program.
  - Determinism: both regimes are static, data-independent orders —
    rerun must be bit-identical (no adaptive or memoized state).
- P3-4 SCHEDULING COST: native wall of the two mix-arm phases
  (certificate checks + budget encodes + incumbent maintenance) +
  process peak RSS (/usr/bin/time -l). The stream-build and cheap-arm
  costs are identical constructs in both regimes (charged once as
  shared setup), so the delta attributes to composition alone.

## Gates (all required)

- G1 identity byte-exact (winner file across truth/A/B).
- G2 accounting: every budget arm, check, and maintenance step counts
  against its regime's wall; no cost left off-wire.
- G3 zero false eliminations (strict, both regimes, all files).
- G4 native improvement: Regime B's mix-phase wall strictly below
  Regime A's at the cohort scale, with RSS matched (≤ +10%). Microbench
  shares alone are not evidence; the measured quantity is the native
  wall delta.
- G5 determinism: bit-identical outputs across reruns.
- G6 attribution: the winner set, winner semantics, and wire are
  unchanged — the ONLY counters that move are work counters (arms
  dominated/completed, symbols run, wall).

## Controls

- Degenerate flat fixture (all-equal candidates, tie ranks) carries the
  certificate edge cases and the (size, rank) tie-break exactly as
  committed.
- A pseudo-random texture fixture carries the weak-termination case
  (few dominations; must stay exact).
- Frozen anchors: pass-1 truth on the cohort must reproduce the
  committed D3 census cohort's mix-symbol total (239,260,400 over the
  census strategies' cohort definition — the p3 instrument records its
  own pass-1 mix-symbol total and the record documents the
  correspondence).

## Failure policy

Any G1–G6 violation closes P3 with the violation recorded as the
falsifying case. No production follow-up without a new authorizing
memo (production promotion of an order change is OUT of this program:
the wire and the pick loop change nothing — a production pick-loop
composition change would be a FUTURE separately-authorized decision).

## Artifacts

`research/results/p3/` (gitignored): `p2c-census.log` (P3-1a),
`p3-composition.csv` + run log (P3-1b/2/3/4). Instruments committed as
env-gated `#[ignore]` tests beside the committed D6/p1d5 machinery;
production paths untouched.
