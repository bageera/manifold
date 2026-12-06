# MNF18-R3 Native Model Execution and Search Isolation — closure record

Executed per docs/mnf18-r3-protocol.md (frozen 2026-12-05, executed same
day under the execution memo). Census totals: p1b-v2 passes 0-2 (3 reps,
292 s each) + corrected final passes 4-6 (black_box twins, ~110-120 s
each); Track B census 1,200 s + sweep re-run 22 s; validation 737 s;
global ≈ 57 min < 2 h. All walls child-side; child-process deadline
policy enforced (subprocess timeout = min(rung remaining, cap);
censors marked).

## R3-00 population/binary

- Population: the matched R1/R2 set (36 census fixtures + 2 LCG
  synthetics + 14-entry sweep + 6/8-file p1b cohorts). Reference
  parity: the instrumented build (research-only env gates, unset)
  reproduces R2's recorded census shas — 36/36 maximum-arm and
  balanced/default shas byte-identical where rows completed (censored
  rows excluded); the MNF9 pick wire (solid 256², 36 B MNF9-magic file)
  identical to R2.
- Gate: `make gate` OK (fmt, clippy, tests, docs) at the instrumented
  tree; the shipped behavior is env-gated OFF.

## R3-01 model-call cardinality — COMPLETE

Exact: exactly ONE model call per data byte on every measured backend
arm (calls == dl in all 96 final-pass rows; calls_per_iter = 1.0). The
R2 "model_calls" column assumption (calls == len) is confirmed exact
for backends 4/6/7 record arms.

## R3-02 per-call cost attribution (arm-level ablation; instrument fixes disclosed)

Per-call latency (plain twins, final pass): B4 ≈ 1.04 μs, B6 ≈ 1.07 μs,
B7 ≈ 1.12 μs per model call. Arm-level ablation attribution (final
pass, one Instant pair per arm):

site                 | B4 share | B6 share
probability-vector construction + mix (probs_with, incl. warm parent)
                     | ≈ 80% (822 ns/call) | ≈ 79% (848 ns/call)
entropy-model/cdf construction (constriction) | ≈ 19% (201 ns) | ≈ 18% (198 ns)
key/state/share glue | ≈ 2% (18 ns) | ≈ 3% (27 ns)

Instrument-fix sequence disclosed: (1) passes 0-2 ran the pre-black_box
twin whose model construction the optimizer could elide; (2) per-site
μs accumulators truncate sub-μs regions (per-byte Instant granularity);
(3) the final attribution uses arm-level ablation variants
(`nowriter_ablate`) with blackboxed probs output — immune to both.
Lane (B7) ablation rows absent (0 cols): B7 attributed at whole-loop
level only — disclosed. The frequency-vs-per-call decomposition required
before candidate evaluation is COMPLETE (frequency = 1/byte exact;
per-call cost ≈ 1.0-1.1 μs with the shares above).

## R3-03 prior-mechanism distinctness audit

| candidate | audit verdict |
| --- | --- |
| V1 probability-vector buffer reuse (isolated prototype measured) | DISTINCT from P1 certified termination, P2 closed mechanisms, P3 ordering, HP8 probability-construction/entropy-representation (HP8 changed WHAT is computed; V1 changes WHERE the vector is stored), dense-materialization floor, BZ16/XM — audit PASS |
| V2 SIMD-shaped reformulation (recorded, never prototyped) | DISTINCT in kind (layout/lanes vs closed mechanisms) but NOT prototyped — frozen definition + parity harness designed only; std::simd is nightly on the pinned toolchain; prototype requires separate authorization |
| backend-search vector reuse (ledger-recorded, promotion-authorized-only) | recorded-and-authorized-only: NOT closed, but receives no automatic implementation authorization per the memo; V1 (its closest cousin in the model loop) measured NEGATIVE (below) |
| P3 ordering | REOPEN-prohibited: closed (economically unqualified) — not audited for reopening |
| HP8 exact probability-construction equivalence | closed NOT MET — not reopened |

## R3-04 frozen candidate definitions + obligations

V1 (prob-vector buffer reuse): isolated p1b-harness twin with per-byte
parity over a 200-byte window (asserted, PASS — the prototype's
probability vector is byte-equal to the production `probs_with` on
every asserted call); parity obligations for any future implementation:
exact probability-vector, cumulative-frequency, model-state, winner +
tie-break rank, production-wire parity. V2 definition frozen in the
protocol (R3-04) with the same obligations.

## R3-05 isolated prototype results — V1 MEASURED NEGATIVE

- V1 loop ≈ 1.18-1.23 μs/call vs shipped-form loop ≈ 1.04-1.07 μs/call
  on the same harness/data → loop_x ≈ 0.87-0.88× (a measured REGRESSION,
  not an acceleration).
- Frozen gate ≥1.5×: **FAIL**. Production-wire/winner/rank identity were
  never reached (the micro stage failed first), as the protocol's
  sequencing requires.

## R3-06/07 Track B — MNF9 diagnostic isolation (exact patch scope executed)

- Patch shipped (env-gated, research-only): `MNF17_MNF9_OUT=<csv>` writes
  one row per invocation (arm wall child-split, per-rule walls r0..r5,
  pick, sizes, dims, sha16); `MNF17_MNF9_SKIP=1` prints "[mnf9] skipped
  (R3 diagnostic)" and skips the arm (wire CHANGES — diagnostic only;
  never shipped; both gates OFF ⇒ byte-identical v1.17.2 path, proven by
  the 36/36 sha parity + `make gate`).
- Invocation cost: median 186 μs on small fixtures (62 invocations; 2
  picks). Rule scaling: r3/r4 (bilinear) ≈ 2.0/3.1 μs per kpx and
  dominate the arm; const/div1d/rec1 ≈ 0-1 μs.
- Winning frequency: picks ONLY on exact-rule-shaped content — 2/62
  invocations (solid 256²: balanced + maximum) at −26 B each; 0 picks on
  noise/photos/heldout/refs corpus; 0 picks on LCG synthetics.
- Incremental wire contribution: +0 B on every non-picking fixture; the
  pick saves 26 B on the single solid fixture class.
- SKIP ablation (diagnostic, child-deadlinend): small/balanced 30 pairs
  byte-exact wires (dwire +26 B total, on solid only) but wall deltas
  inside the disclosed variance band; large: 2048²-balanced
  wall_full/wall_skip = 31.8/32.9 s (Δ −1.0 s, within band), 4096²-
  balanced 166.6/119.8 s → 1.39× with dwire 0 B; **maximum-profile
  large arms censored** (2048² maximum skipped-at-deadline, 4096²
  maximum out cap-exceeded) — the strongest policy evidence remains
  unmeasured; disclosed, not claimed complete.

### Measurement discrepancies preserved

- R3 re-measures 2048²-balanced at ≈ 32 s (both arms, inside the 300 s
  frozen cap) vs R1's recorded >300 s cap-exceed for the same
  population/profile — unresolved; maximum arms still cap-fail
  (censored here), consistent with R1 for maximum. Not resolved within
  the R3 budget; left as a preserved discrepancy.
- Small-fixture wall deltas (skip vs out) are inside the R1-disclosed
  0.3-55% variance band on several fixtures; byte counts exact.

## R3-08 production-path qualification

9/9 validation triples (camera/coins/plaid_192 × default/balanced/
maximum): sha-true + divergence-gate true. Instrument-off overhead vs
R2's recorded walls: mostly −29%..+89% (inside R1's disclosed 0.3-55%
band on heavy fixtures; camera-default +40% flagged within the band)
— byte identity is the hard gate and it is 9/9.

## R3-09 frozen gate verdicts

- Track A ≥1.5× loop acceleration with byte-identical wires:
  **FAIL** — V1 measured 0.87-0.88×. No qualifying candidate.
- Track B ≥2.0× large-arm acceleration with ≤2.0% wire regression and
  large-image caps: **FAIL on measured evidence** — best measured
  large-arm ratio 1.39× (4096²-balanced; 2048² pair Δ −1.0 s within
  band); maximum-profile large arms censored. A successful diagnostic
  policy would need separate implementation authorization regardless —
  not recommended on this evidence.
- adaptive_justified (R2) remains FALSE; unchanged here.

## R3-10/11 dispositions and recommendation

Both tracks closed independently on measured evidence:

1. Track A: no qualifying native optimization candidate. The audited
   recorded candidates (backend-search vector reuse, SIMD-shaped
   reformulation) gain no measured support: V1 (buffer reuse) is a
   measured regression; SIMD-shaped stays frozen-deferred (prototype
   requires separate authorization; std::simd nightly-blocked).
2. Track B: the MNF9 arm's measured marginal value is real but tiny
   (2 picks, −26 B each) and priced at 46.8 s on the one measurable
   large fixture; the frozen 2.0× policy gate fails on the measured
   arms and the decisive arms are censored — no policy recommended.
3. **Recommend retaining v1.17.2**: neither track earns qualification;
   no new research gauntlet is initiated automatically.
4. The model-call attribution (80% probability-vector construction and
   mix, 19% entropy-model construction, 2% glue; ~1 μs/call, exactly
   one call per byte) is the standing measured baseline for any future
   authorization.

Production HOLD; wire parity (9/9 + 36/36-where-completed shas);
`make gate` OK; verify PASS on every R3 wire; the isolated patch diffs
live in research/r3/r3_instrument.diff; all closures intact; P3 OFF by
default.
