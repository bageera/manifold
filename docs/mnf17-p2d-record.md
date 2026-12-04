# MNF17-P2-D computational equivalence verdict record

Protocol pre-registered: `docs/mnf17-p2d-protocol.md` (candidate classes
restricted to backend-search vector reuse + SIMD-shaped reformulation;
HP8-E E2's slower-in-situ wire-exact verdict preserved as the negative
performance prior). Research only; production HOLD.

**UP FRONT: both classes are equivalence-green and performance-closed as
promotion candidates. P2D-1 (fused backend6+backend7 vector reuse) is
mathematically proven and measured worthless-to-negative in loop; P2D-2
(one fused argmax+zeros scan) is exact with an isolated ~3% scan signal
only. No production, wire, or release change.**

## 1. P2D-1 — backend-search vector reuse (fused b6+b7)

- Equivalence: PROVEN and asserted. Fused lockstep encoder
  (`mix_coder::mnf17_p2d::fused_b67_encode`) vs production
  `mix_encode_with`/`mix_encode_with_lane` on the 4-file census (solid,
  screenshot, forest, repeat): per-arm payload byte-identity on ALL
  files; every claimed reuse hit independently re-derived and
  bit-compared (VERIFY-ALL mode; 0 vector mismatches of 65,792+3+904+23
  = 65,922 verified hits).
- Exactness findings (instrument evolution, both recorded): the correct
  divergence gate is per-CONTEXT plus the context's PARENT — a class-1
  byte steps b6's base context AND its shared parent while b7 steps
  only the fresh lane child; and `probs_with(c)` in the warm window
  mixes the PARENT's probs, so a parent-flag divergence gates the
  child-context reuse. The first gate (self-flag only) produced exactly
  this falsifying case (ctx 19 at sym 5 of screenshot: parent 15
  diverged, self fresh) — recorded as the boundary case: the reuse
  window closes per base context at its FIRST class-1 byte (for the
  context itself AND every context sharing its parent).
- Yield: collapses on lane-heavy streams (the corpus norm): reuse hits
  = 65,792/65,792 on solid (the window closes with the first class-1
  bytes; 7 contexts diverged), but only 3 of 257,000 class-0 bytes on
  screenshot, 904 of 35,980 on forest, 23 of 66,824 on repeat.
- Performance (the decisive measure): fused-pair wall vs the
  production incumbent sum — solid 528,372 vs 475,259 µs (+11.2%, in
  VERIFY-ALL mode the verification derivations dominate — and even the
  33% derivation saving does not materialize as wall), screenshot
  1,327,406 vs 1,335,795 (−0.6%), forest 210,132 vs 207,596 (+1.2%),
  repeat 333,890 vs 338,510 (−1.4%). Peak RSS (process): 31,621,696
  bytes (31.6 MB, matched to the D5 baseline ~31.3 MB); the run
  counters (603,949,101 instructions / 210,125,361 cycles) are
  harness-level, recorded as available.
- Verdict per the pre-registered rule: equivalence holds, no wall win
  materializes at any consistent scale; the class CLOSES as a
  promotion candidate. This is the HP8-I/R "backend-search vector
  reuse" item now measured and dispositioned NEGATIVE — the record's
  promotion-authorized-only list loses the item.

## 2. P2D-2 — SIMD-shaped reformulation

- Candidate: the trailing three 256-entry passes of the probability
  build (argmax scan, zeros count, floor fixup) fused into ONE scan
  (`mix_trailing_fused`), same integer semantics (strict-greater argmax
  keeps the first maximum; zeros counted pre-floor; dense bump before
  zero-to-one).
- Equivalence: differential asserted over 64 shape-realistic pairs of
  real corpus 2^24 vectors (64+64 rounds in the test); PASSED.
- Performance: isolated timing (48 rounds × 256 vectors): production
  8,950 µs vs fused 8,682 µs (~3% on the scan). Attribution evidence
  ONLY — per the memo, microbenchmark improvements do not authorize
  promotion, and no in-loop carry was built. Given HP8-E's E2 prior
  (in-loop carries of exactly these shapes measured +8.9%…+13.4%),
  the class is recorded promotion-authorized-only with the signal
  marked unproven-in-loop; no further work under P2-D.

## 3. Dispositions

| class | equivalence | performance | disposition |
| --- | --- | --- | --- |
| P2D-1 vector reuse | PROVEN (0 mismatches, 65,922 verified hits, byte-identity per arm) | negative/no-win in loop | CLOSED as promotion candidate (was: authorized-only unmeasured) |
| P2D-2 SIMD shape | exact (differential) | +3% isolated scan only | recorded promotion-authorized-only, unproven-in-loop; no work under P2-D |

## 4. Consequences

1. P2-D CLOSED (both authorized classes measured). The frontier beyond
   the shipped machine is now, by measured records: composition (65.348%
   census regime vs 41.5% shipped certification — SEPARATELY GATED, a
   production-promotion decision this program does not take), and
   nothing else measured this program. MNF17-P2-C's saturated-certificate
   verdict stands.
2. No new mathematical families, production changes, wire-format
   changes, release authorization. MNF-LTCB remains an independent
   deferred track.
3. Artifacts: `research/results/p2d/` (report CSV + run log; gitignored,
   regenerable via `MNF_P2D_OUT=<csv> MNF_P2D_VERIFY_ALL=1 cargo test
   --release mix_coder::mnf17_p2d::p2d_census -- --ignored` and
   `cargo test --release p2d_shape_ab`). Instruments committed as
   env-gated/cfg(test) items; production paths untouched.
