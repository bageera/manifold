# MNF17-P2-C admissible-bounds verdict record

Protocol (pre-registered before execution): `docs/mnf17-p2c-protocol.md`.
Research only; production HOLD. Census instrument:
`mnf8::channel_diff::p2c_bounds_census` (env-gated `#[ignore]`; bound
policies live in `mix_coder.rs::p1d2::mix_encode_term_p2c` beside the
committed D2 mirror, which is untouched). Run: 8-file D3 cohort, full
candidate surface (128 mix arms/file + cheap + token arms), six
strategies (D0@{256,128,64}, B2@{256,128,64}), pass-1 truth, live
incumbents in the shipped-style order.

**UP FRONT: the certificate is measured SATURATED. Every audited
strengthening direction lands within noise of the shipped D0 bound; the
measured remainder is composition (incumbent strength in the production
pick loop), not bound strength. Zero false eliminations and per-file
winner+wire identity held on all 48 strategy/file cells.**

## 1. Headline numbers (cohort aggregate; 239,260,400 mix symbols)

| strategy | certified share | complete_us |
| --- | --- | --- |
| D0@256 (shipped machine) | 65.348% | 15,216,309 |
| D0@128 | 65.375% | 12,308,090 |
| D0@64 | 65.389% | 9,840,812 |
| B2@256 (bulk + 1) | 65.345% | 9,759,457 |
| B2@128 | 65.372% | 9,024,615 |
| B2@64 | 65.387% | 9,105,221 |

(Wall columns are instrument-run completed-arm encodes, not production
rates; the shares are the wire-honest measure. The D0@256 complete_us
outlier on the first strategy is cold-cache noise, bounded by the B2@256
row on identical arms.)

- Stride refinement (C1a): 256 → 64 gains +0.041% of symbol work for 4×
  the check count. SATURATED — not a promotion-scale lever at any
  check cost.
- B2 vs D0: B2 (the strictly provable floor — bulk words monotone,
  seal ≥ 1 for any non-empty coder) measures 0.003% BELOW D0. What D0
  gains by booking the live seal count (a fact whose monotonicity is
  empirical on this population, not structural) is noise-scale. The
  conservative refinement does not pay because there is nothing left to
  pay for.

## 2. C2 exact-arithmetic audit (256 tracked backend-7 arms)

- Queue surface pinned (constriction 0.5.0): `num_words()` = bulk-queue
  words + current seal estimate (1–2 words + inverted hold-back);
  `bulk()` exposes the append-only emitted-word Vec directly.
- Monotonicity: per-symbol `num_words()` dips = **0 across 256 arms**;
  the incl-seal pre-seal estimate never exceeded the actual emitted word
  count (mono verified 256/256). D0's incl-seal booking is verified on
  this population.
- Shannon invariant: emitted_bits − Σ log2(2^24/p_i) ≥ **+9.7 bits**
  (min), +42.4 mean over all 256 backend-7 arms — the exact
  renormalized coder NEVER emits fewer bits than the model's own
  information sum on this population. Consequence: a Shannon-rate word
  floor coincides with D0 within ≤ ~1 word (the measured slack IS the
  whole gap) — the P1 "Shannon estimates excluded" verdict refines to
  "measured redundant with the word count", not merely unsound.
- The stronger-bound space within this coder family is therefore
  exhausted by D0's own quantity: any bound built from the queue state
  (words, bulk, seal, or the model sum) differs from D0 by at most ~
  1 word = ≤ 4 B of earlier firing.

## 3. The measured remainder: composition, not strength

This census's incumbent regime (cheap arms first, then mix arms in rank
order, live incumbents) certifies **65.35%** of the cohort's would-be
mix symbol work; the shipped production loop (per-pair incumbent
regime) realizes **41.5%** on the full corpus (D6 counters). The gap is
not a bound-form question — the same D0 bound certifies more work as
soon as incumbents strengthen faster. This reproduces the D2→D3
research-order gap (2.51× vs 2.82×) at production composition and is
the remaining measured opportunity within the production model
families. PROMOTION of any order change into the production pick loop
is OUT OF THIS PROGRAM'S SCOPE (no production promotion per the
authorizing memo); the number stands as the measured frontier.

## 4. Class dispositions (per protocol §4)

| class | disposition |
| --- | --- |
| C1a stride | MEASURED: saturated (+0.04% at 4× checks) |
| C1b order/composition | MEASURED: the frontier is composition (65.35% vs 41.5%); production change out of scope |
| C2 exact arithmetic | MEASURED: queue-state bounds coincide with D0 within ≤ 1 word; monotonicity: 0 per-symbol dips over all 256 tracked arms (incl-seal estimate ≤ actual on every arm); Shannon redundant with words (min slack +9.7 bits) |
| C3 approximation (ceilings) | CLOSED BY ARITHMETIC: all 256 model cells nonzero (`from_nonzero` contract, production-verified) ⇒ p_max ≤ 2^24−255 ⇒ per-symbol floor ≈ 1.52e-5 bits — dead |
| C4 universal coding | INAPPLICABLE direction (upper-bounds cost; domination needs lower bounds); retained as the negative-control role |

## 5. Consequences

1. P2-C CLOSED: no admissible bound family materially stronger than the
   shipped D0 exists within the production model families. The
   certificate's strength ceiling is reached at ~65% of cohort symbol
   work with live-incumbent ordering; the shipped wire/backends/pick
   and the D6 machine stand unchanged.
2. P2-D (computational equivalence) is eligible to open NEXT under its
   standing native qualification gates (byte-identical probability
   intervals, byte-identical wire output). Carried prior evidence: the
   HP8-E E2-family verdict (+8.9%…+13.4% slower in situ, wire-exact)
   and the two promotion-authorized-only classes recorded by HP8-I/R
   (backend-search vector reuse; SIMD-shaped mixture reformulation).
   Bounds first, equivalence second — this record gates P2-D's start.
3. Artifacts: `research/results/p2c/` (`p2c-summary.csv`,
   `p2c-summary.csv-arms.csv`, `p2c-summary.csv-track.csv`,
   `census-run.log`; gitignored, regenerable via
   `MNF_P2C_OUT=<csv> cargo test --release mnf8::channel_diff::p2c_bounds_census -- --ignored`).
   Instruments committed as env-gated
   `#[ignore]` tests; production paths untouched.
4. Production HOLD: wire, backends, portfolio, pick loop, release.
