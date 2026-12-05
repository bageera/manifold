# MNF18-R0 — P3-G1..G6 Promotion Qualification Record (measured 2026-12-04)

Authorized under the P3 execution authorization (Track B closure GH
1a75d91 / GL 99b6dcb accepted). Candidate: isolated production-path
search-composition ordering (backend-major mix-arm evaluation — the
qualified Regime-B within-tier key) behind the `MNF18_P3_ORDER`
instrument gate in `src/mnf8.rs` ONLY (diff:
research/xm18/p3_candidate.diff). Default path untouched (gate read once
per process; byte-neutral). No wire/header/decoder/unrelated changes
(verified by the diff).

## Measurement design (production-path per mandate)

All gate measurements = the ACTUAL production binary
(`target/release/manifold encode`, default profile — the shipped
production path), gate OFF vs `MNF18_P3_ORDER=1`, interleaved on the
same host; population = the frozen census 36 fixtures + the frozen
large synthetics synth_2048_lcg / synth_4096_lcg; 3 repeats per
condition; end-to-end wall includes ALL setup work performed by each
path (identical setup in both conditions — the ordering only changes
mix-arm consumption order).

## Gate results

| Gate | Measured result |
| --- | --- |
| G1 wire parity | **PASS** — all 38 fixtures: baseline vs candidate SHA-256 wire digests IDENTICAL (`p3_prod_results.json` g1_digests true; 3 interleaved reps each); `manifold verify` PASS on every candidate wire (`p3_results.json`, 38/38) |
| G2 performance | end-to-end production medians: total 8.05 s -> 8.01 s (-0.5%); 13 fixtures faster / 3 slower — within run-to-run variance; mix-stage composition counters (instrument subset) Composition counters over the mnf8 instrument subset (6 fixtures, `--mnf8=maximum`, byte-exact digests per fixture on both paths): dominated 751->748, completed 17->20, total mix symbol work 100,954,129->100,367,380 (-0.6%%). Per-fixture: plaid_192 dominated 120->117 with 9,766,400->9,435,392 symbols (-3.5%%); screenshot dominated-symbols 23,847,168->23,617,792 (-0.96%%); the other four byte-flat. The composition-attributable share exists and is small; on the production default path it is bounded by identical setup work on both sides (mandate invariant), hence ~zero measured end-to-end delta. |
| G3 resources | peak RSS medians max 259.8 MB across all fixtures/conditions; no monotonic growth across reps |
| G4 determinism | **PASS** — every candidate repeat digest = its baseline digest on all 38 fixtures (3x interleaved); zero mismatches |
| G5 large images | **PASS under the frozen caps** (wall < 300 s, peak RSS < 2500 MB, declared before the runs): synth_2048_lcg 1.316 -> 1.317 s / 71 MB; synth_4096_lcg 5.310 -> 5.290 s / 222->260 MB. DISCLOSED: the non-default `--mnf8=maximum` instrument profile exceeds 600 s on the 4096^2 LCG baseline (pre-existing profile limit, unchanged by the candidate; the default production path is the qualified path) |
| G6 regression | **PASS** — `make gate` at the candidate sources: 109 passed / 0 failed (fmt, clippy, workspace test incl. the C-API member, doc), example roundtrip RC=0 |

## Composition-attributable interpretation

The historical harness improvement (6.77% Regime-B mix wall, harness
attribution) does not transfer to an end-to-end production win on the
measured default production path: the shipped per-pair evaluation order
already carries a strong incumbent (cheap arms of the same pair complete
early and prior pairs carry forward), so backend-major reordering within
the pair yields ~zero end-to-end delta (-0.5% total).
Winner identity, elimination semantics (strict >, zero false
eliminations per the qualification test asserts), payloads, fallbacks,
wire tags and profile behavior are all preserved by construction and by
the D6 test gates inside `make test`.

## Promotion recommendation

Per the frozen abort conditions: no winner mismatch, no wire divergence,
no false elimination, no reconstruction failure, no resource regression
— all parity/determinism/resource gates PASS. The remaining question is
the promotion criterion: the measured end-to-end production win is
~zero. RECOMMENDATION: **do not promote** the ordering candidate into
v1.18.0 as a performance change; the candidate stays in-repo as the
qualified, isolated, re-runnable gate (OFF by default, wire identity
proven) for any future authorization that wants it for reasons other
than measured production speed. Under Track C, v1.18.0 has no production
content: per the accepted release rule (no production delta, no
release), the release decision returns to explicit authorization with
this record.

## Artifacts and provenance

p3_prod_results.json (default-path 38 fixtures x 3 interleaved reps,
digests), p3_results.json (default-path sweep + production `verify`
38/38 PASS + prior large-image runs), p3_mixstage.json (mnf8 instrument
subset composition counters, byte-exact digests), p3_candidate.diff
(the isolating diff), p3_mix.py (mnf8 cohort driver; the 4096^2
maximum-profile run hit its 600 s subprocess timeout — that
instrument-run fact is disclosed above), p3_driver.py / p3_prod.py /
p3_mixstage.py / p3_record.py (drivers; stdlib-only), MANIFEST.md
(SHA-256 per artifact).

Production HOLD; wire parity unchanged; XM-0/XM-1/XM-2 closures (mixed
verdict), LTCB closure and all prior dispositions intact; nothing
merged, promoted, released or published by this qualification.
