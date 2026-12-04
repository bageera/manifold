# MNF17-P2-D — computational equivalence protocol (native qualification)

Authorization: operator memo 2026-12-04 (second memo; P2-C accepted at
60d92c3 GH / ba33823 GL). Pre-registered BEFORE execution. Verdict
record: `docs/mnf17-p2d-record.md`. Research only; production HOLD; no
promotion authorization in this program (microbenchmark wins alone do
NOT authorize promotion — any carried candidate is recorded
promotion-authorized-only, exactly as D2/D3 were before D6).

## 1. Scope: the two authorized candidate classes

- **P2D-1 backend-search vector reuse.** The one HP8-I entry item the
  record left unmeasured (HP8-I/R record): skip probability-vector
  re-derivation across candidate arms of one encode when the context
  state is provably unchanged. The exact pairing (analyzed against the
  shipped machinery, asserted by measurement): **BACKEND6 ↔ BACKEND7
  on the same stream** — identical caps (MIX5 fast/slow), identical
  warm_n0/refine_heavy/share, identical parent tree; backend 7 adds
  ONLY the lane children (context 20..39) for class-1 bytes. For every
  base-context byte (classes 0 and framing), the two arms' context c
  receives the SAME step and share updates from cold — the contexts are
  bit-identical throughout, so `probs_with(c)` and the constriction
  model built from it are bit-identical and derivable ONCE per symbol
  for both arms. All other pairings are disposed NO by key-form
  divergence: backend 4 (nctx 8, key = pb) vs 5/6/7 (16/20/40, banded
  keys) — different context indexes and distributions; backend 5 vs 6/7
  — the heavy-band remap (pb==7 → ctx 16..19) splits update streams;
  backend 6 vs 7 diverge at the first class-1 byte into the child
  contexts (which are NOT shared — they are the b6 arm's base context
  stepping a different symbol history).
- **P2D-2 SIMD-shaped reformulation.** The E4 carryover named by the
  HP8-E/HP8-R records: restructure the exact integer pipelines of the
  probability-vector build (u64→u32 conversion, LR rebalance,
  zero-fixup pass) as contiguous branch-light passes so LLVM can emit
  NEON — SAME integer operations in the SAME order, no mathematical
  change. Candidate A/B (one): fuse the conversion into the fixup pass
  (one contiguous scan instead of a separate copy pass), the smallest
  diff on the dominant 256-entry loop. NEGATIVE PRIOR PRESERVED:
  HP8-E's E2 family (E2c run-fused, E2e fused-sum) measured WIRE-EXACT
  but +8.9%…+13.4% slower in situ; the separate-pass form is what the
  optimizer executes well. The prior applies to this class; the A/B
  exists to measure the one unmeasured shape, not to re-argue E2.

## 2. Equivalence requirements (standing native qualification)

For every candidate, byte-for-byte identity of the ENTIRE pipeline:
1. **Probability vectors**: per-symbol `probs_with(c)` vectors
   bit-identical (u64 fixed point 2^24) — asserted on every shared
   derivation (P2D-1) or differential point (P2D-2). A single mismatch
   is fatal: the class closes.
2. **Integer frequencies/cumulative intervals**: the constriction
   models built from the vectors — bit-identical CDFs; the range
   coder's state evolution identical (same words emitted at the same
   symbols; D1-style monotonicity preserved).
3. **Integer rounding / normalization / overflow / boundary**: the
   P1-D2 differential set, extended: (a) first-symbol and cold-parent
   states; (b) cap boundaries at MIX_FAST_CAP/MIX_SLOW_CAP sweeps
   (halving with the +1>>1 rounding); (c) LR grant order and the
   `p[0]` zero-fixup; (d) heavy-band remap edges (pb == 7, band 2/3
   0↔1 crossovers); (e) lane-walk edges (class transitions
   0↔1↔255, child context first touch); (f) u64 checked-arithmetic
   paths in the bound/check machinery (unchanged and re-asserted);
   (g) zero-length and single-symbol streams. Fixture list: the D2
   differential fixtures (constant, alternating, long constant, random
   20k, lane 16×4 geom) plus four corpus arm pairs.
4. **Winner identity / serialized bytes**: the fused prototype emits
   BOTH arms' wires; each byte-identical to the production
   `mix_encode_with` / `mix_encode_with_lane` output on the same
   stream; any virtual-selector use asserts the frozen pick identity
   (768,303 / 810,816 / 1,438,848 anchors if exercised corpus-wide).

## 3. Measurement (native performance, vs the production incumbent)

- Incumbent = the SHIPPED per-arm forms (`mix_encode_with`,
  `mix_encode_with_lane`) summed over the same candidate arms, on the
  same binary run where possible.
- Metrics: wall time (per arm and per fused pair), CPU cost
  (user-mode counters via the harness where available), peak RSS
  (process-level, /usr/bin/time -l on the run), memory traffic
  proxies: model-build counts (derivation counter), 256-entry pass
  iterations (per candidate where instrumented), constriction model
  constructions. Candidate-specific work counters: reuse-hit and
  miss-detection counts (P2D-1 — every claimed hit is verified against
  a real derivation; false hit = fatal).
- Discipline: microbenchmark improvements alone do not authorize
  promotion (operator memo). The decisive measurement is the in-loop
  arm/pair encode wall on real streams; isolated function timers are
  attribution evidence only.
- P2-C's saturated-certificate verdict stands untouched: P2-D does not
  strengthen or re-measure bounds, and the stride/bound machinery is
  used only as-is inside the fused prototype.

## 4. Out of scope (per the memo)

Bound-strength research (P2-C CLOSED), HP8-P, HP1, the HP8-I/R closed
families beyond the two authorized classes, tensor geometry,
conditional probability correction, candidate-order changes
(**composition frontier recorded separately**: the P2-C census measured
65.348% certification under a global cheap-first regime vs the shipped
41.5% per-pair regime — a separate production-gate decision, not
reachable through P2-D), MNF-LTCB (independent deferred track), any new
mathematical family, any production/wire/release change.

## 5. Pre-registered decisions

- Any equivalence failure (vector, CDF, word stream, wire, boundary) ⇒
  the candidate class closes for this program with the falsifying
  fixture recorded.
- Wall regression vs the incumbent at the HP8-E prior scale (or any
  consistent regression) ⇒ class closes as a promotion candidate; a
  negative result does not invalidate the equivalence record.
- A wall win + clean equivalence ⇒ the class is recorded
  promotion-authorized-only with its measured deltas; NO integration.
- Both classes close regardless of outcome; the record is terminal for
  P2-D unless a genuinely new, independently justified surface exists.

## 6. Execution log

| step | status |
| --- | --- |
| Protocol pre-registered | this file |
| P2D-1 fused b6+b7 prototype + census | see record |
| P2D-2 SIMD-shape A/B | see record |
| Verdict record | `docs/mnf17-p2d-record.md` |
| Production change | none (HOLD) |
