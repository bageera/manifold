# MNF17-P2-C — admissible-bounds protocol (stronger bounds)

Authorization: operator memo 2026-12-04 (P2-A/B closure accepted at
62671a7 GH / 62f2696 GL; proceed P2-C bounds protocol, then P2-D
equivalence under its existing entry gates; no production promotion, no
wire-format changes, no new mathematical families, no release
authorization). This document pre-registers the P2-C program BEFORE its
measurements. Verdict record: `docs/mnf17-p2c-bounds-record.md`.

## 1. Baseline being strengthened (the shipped machine)

- Production certified termination (MNF17-P1-D6): per mix arm,
  `B(t) = 32 + 4 + 4·num_words(t)` evaluated every 256 symbols with
  checked u64 arithmetic against the live incumbent; strict `>` only;
  dominated mix symbols = 41.5% of the would-be mix symbol work
  (corpus), 0% on noise-class (sound silence). Mix-wall 322.8 s
  (1.61× vs v1.17.0).
- Prior measured levers: C4-A ×1.136, termination ×1.420; per-pair
  cheap-first ordering shipped; ordering-only ≈ no-op (1.09× noise);
  D2→D3 research-order gap = 2.51×→2.82× (order quality), realized
  production gap to the research 61.5% is composition, not bound
  strength.

## 2. The production model families (explicit; the only scope)

- Mix backends 4, 5, 6, 7 (`MixParams::BACKEND4/5/6/7` — 8/16/20/40
  contexts, byte-context keys `mix_ctx_key`, backend 7 lane child
  +20 on class-1) over the record-arm candidate surface
  (4 predictor kinds × 2 planar × 4 references × 4 backends = 128 mix
  arms/file) plus the token arms and MNF9 whole-frame composition the
  CLI adds. Bounds apply ONLY where they already apply: the mix arms'
  budget encoder. Generic containers (zstd19/zlib arms) complete
  unconditionally (cheap-first); no bound family is proposed for them.
- Wire outputs: byte-identical to the shipped selectors by construction.
  A bound may only terminate an arm that was GOING to lose; candidate
  availability, ranking semantics and the strict-`>`/rank-tie rule are
  frozen.

## 3. Admissibility contract (unchanged from P1-D)

A bound form is admissible iff, for every arm on every fixture, the
bound value at any check point is ≤ the arm's final complete serialized
size (PROOF of the invariant, plus a corpus-exhaustive verification:
every elimination's certificate re-run against the exhaustive truth;
zero false eliminations; equal crossing never eliminates; the pick's
(size, rank) identity asserted against the same run without the bound).
Shannon-style estimates stay excluded as unsound wire bounds unless a
proven slack relation against THIS constriction version's exact queue
behavior is pinned first (see C2's gate).

## 4. Bound classes (prioritized per the memo)

### C1 — discrete optimization (priority 1; executable now)

- C1a: certificate-interval refinement. The D0 check fires only at
  256-symbol multiples; the interval is a pure scheduling knob (the
  bound itself unchanged). Pre-registered sweep: stride ∈ {256, 128,
  64} on the D3 8-file cohort, per arm: certified-symbol share, wall,
  check count, and the soundness asserts. Overhead gate: the
  bound-check share measured in D1 at stride 256 (sub-0.1%) must not
  grow past its own savings; report the crossover honestly (more
  checks = earlier firings AND more overhead; the useful direction ends
  where the marginal 4 B of words per check interval stops paying).
- C1b: further order quality at production composition. The shipped
  order is per-pair cheap-first. The remaining measured gap runs
  through incumbent strength at the first mix arm of each pair.
  Disposition this session: measured-closed as a lever by the D3/D6
  arithmetic (ordering control ≈ 1.0×; termination carries all of it)
  unless C1a's data shows the check interval is the binding constraint
  rather than order. NO production pick-loop edits (promotion boundary).

### C2 — exact probability arithmetic (priority 2; gated)

- The one structural strengthening candidate: bounds that read the
  coder queue's EXACT state (words + queued-bit position) instead of
  words alone. Admissibility gate FIRST (before any instrument):
  pin constriction 0.5.0's public queue surface — what
  `DefaultRangeEncoder` exposes beyond `num_words()` — and the exact
  bit-emission invariant against the model's Shannon sum, measured on
  the pass-1 completed arms of the C1 cohort: emitted_bits_final vs
  Σ log2(2^24/p_i). The measured direction decides:
  - if emitted_bits ≥ S_final (coder never beats the model sum),
    a Shannon-rate word floor is RESEARCH-ELIGIBLE (still needs the
    per-block slack proof before "admissible");
  - if emitted < S_final on any completed arm, the Shannon estimate is
    confirmed unsound (the P1 verdict holds with the measured slack
    pinned as the falsifying evidence).
- Candidate form (only if the gate passes): `B2(t) = 32 + 4 +
  4·words(t) + 4·ceil(queued_bits(t)/32)`-class statements derived from
  the pinned invariant — each carrying its own proof + zero-false-
  elimination verification before any share number is quoted.

### C3 — approximation theory (priority 3; pre-argued, expected dead)

- Reachable-probability ceilings: the production model guarantees
  all 256 cells nonzero (`from_nonzero_fixed_point_probabilities`
  rejects zeros — production never panics ⇒ the invariant holds at
  every encoded symbol), so p_max ≤ 2^24 − 255 per symbol. The implied
  per-symbol cost floor is log2(2^24/(2^24−255)) ≈ 1.52e-5 bits —
  eleven orders of magnitude below the measured 1.69 bits/symbol
  average model rate. A ceil-bound therefore cannot certify anything
  beyond noise. DISPOSED by the arithmetic unless a family with a
  materially larger floor exists (none does in the shipped mixture
  forms: FAST/SLOW ratios reach 1 on cold contexts).

### C4 — universal coding bounds (priority 4; direction mismatch, retained as control)

- Universal-coding statements (KT/Laplace-type redundancy growth,
  e.g. cost ≤ best-in-family + (k/2)·log2 n) UPPER-bound an adaptive
  coder's cost. Domination needs LOWER bounds. The class is therefore
  inapplicable as a termination direction; retained as the conceptual
  negative control for this program (the P2-AB zero-information
  control's role, restated for bounds): any "stronger" bound whose
  measured gains match this class's signature (gains appear where the
  bound could not have sound information) is treated as instrument
  noise, not opportunity.

## 5. Measures (all oracle/causal/serialized distinctions preserved)

- Oracle share: the D1-style counterfactual envelope (avoidable-symbol
  fraction) — never a promotion score.
- Causal/measured share: certified symbol work per (bound, stride) vs
  the D0@256 baseline, with per-arm soundness asserts (bound at fire ≤
  final size, strictly, re-verified against pass-1 truth) and wall
  overhead.
- Serialized equivalence: pick (size, rank) and winner bytes identical
  to the boundless run (asserted per file per arm set) — bounds change
  scheduling, never bytes.
- Zero-information control: D0@256 itself (the shipped machine) is the
  control; any new bound must beat it NET (savings − overhead), not on
  the certified-share line alone.

## 6. Pre-registered decisions

- Soundness failures kill a bound class for production eligibility
  immediately (recorded, family not expanded further same-memo).
- C2's gate failing ⇒ C2 CLOSED for this program (the P1 Shannon
  exclusion stands, now with measured slack).
- P2-D does NOT start until this record's verdict lands (bounds first,
  equivalence second). P2-D's own entry gates (native qualification:
  byte-identical probabilities, wire-identical outputs) are unchanged
  and restated in its record when opened.
- No production promotion, no wire change, no release authorization in
  this program.

## 7. Execution log

| step | status |
| --- | --- |
| Protocol pre-registered | this file |
| C1a stride census | DONE — saturated (see record) |
| C2 queue-surface gate | PASSED — see record (queue surface pinned, audits green) |
| C3 arithmetic disposition | §4 (closed by the floor argument) |
| C4 direction disposition | §4 (inapplicable; control role) |
| Verdict record | `docs/mnf17-p2c-bounds-record.md` |
| Production change | none (HOLD) |
