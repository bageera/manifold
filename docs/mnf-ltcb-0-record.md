# MNF-LTCB-0 entropy-engine portability verdict record

Protocol pre-registered: `docs/mnf-ltcb-0-protocol.md` (opened per the
MNF17-P3 acceptance memo). Fully isolated, test-only:
`tests/ltcb_0_probe.rs` — std + constriction only, zero manifold
imports, no production surface (G-isolation). Research-only; the
image codec, its wire, and its HOLD are untouched.

**UP FRONT: all four gates PASS. The exact integer renormalized
range-coder idiom is measured PORTABLE to text (exact reconstruction,
negligible serialization overhead). The measured text finding:
empirical conditional entropy and causal prequential cost diverge at
text-file scale — order-2's empirical entropy halves order-1's while
its prequential cost is worse on every frozen file with the +1
Laplace closed-form. No new probability arithmetic, dictionaries, or
higher orders were added; LTCB-0 CLOSES on this measured result.**

## Frozen corpus (committed fixture bytes)

| file | bytes |
| --- | --- |
| LICENSE | 1,067 |
| README.md | 15,609 |
| Cargo.toml | 1,304 |
| CHANGELOG.md | 127,950 |

## Measurement results (per byte symbol)

| file | order | preq b/sym | wire b/sym (bytes) | H_emp b/sym |
| --- | --- | --- | --- | --- |
| LICENSE | 0 | 5.814 | 5.848 (780) | 5.098 |
| LICENSE | 1 | 6.900 | 6.958 (928) | 2.992 |
| LICENSE | 2 | 7.518 | 7.558 (1,008) | 1.099 |
| README.md | 0 | 5.362 | 5.365 (10,468) | 5.267 |
| README.md | 1 | 5.214 | 5.218 (10,180) | 3.663 |
| README.md | 2 | 6.246 | 6.249 (12,192) | 2.208 |
| Cargo.toml | 0 | 5.573 | 5.620 (916) | 4.939 |
| Cargo.toml | 1 | 6.467 | 6.503 (1,060) | 2.858 |
| Cargo.toml | 2 | 7.070 | 7.117 (1,160) | 1.008 |
| CHANGELOG.md | 0 | 5.174 | 5.174 (82,756) | 5.158 |
| CHANGELOG.md | 1 | 4.353 | 4.353 (69,624) | 3.879 |
| CHANGELOG.md | 2 | 4.809 | 4.809 (76,916) | 2.752 |

## Gate verdicts

- **G-identity: PASS** — decode(wire) == input, 100%, on all 12
  file×order cells, from the shipped-class wire layout
  ([u32 LE stream_len][u32 LE words...]) with the decoder mirroring
  the encoder's adaptive tables by construction.
- **G-accounting: PASS** — the wire is header + words only; the
  adaptive +1 prior is by-construction shared (zero description
  bytes, disclosed as the shared-construction convention); peak RSS
  56,295,424 bytes at the test-process level (the order-2 context
  tables dominate; charged).
- **G-codelength: PASS** (as a measurement, not a win) — the three
  quantities are reported separately per the memo. The measured
  relationship: wire tracks prequential within 0.0006–0.05 b/sym
  (the exact coder's serialization is negligible); empirical
  conditional entropy falls steeply with context depth
  (CHANGELOG: 5.16 → 3.88 → 2.75; LICENSE: 5.10 → 2.99 → 1.10) but
  causal prequential cost does NOT follow: order-1 beats order-0 only
  on the two larger files, and order-2 is prequentially worse than
  order-1 on EVERY file. The gap between H_emp and prequential cost
  is the adaptation/parameter cost of the closed-form +1 prior at
  these file sizes — quantified, and NOT closed by any mechanism
  introduced under LTCB-0.
- **G-isolation: PASS** — `tests/ltcb_0_probe.rs` imports std and
  constriction only; no mnf8/mnf6/img/mix_coder references; the wire
  format is probe-local (research-only, never shipped).

## Engine-portability verdict

POSITIVE (measured): the mix backends' exact integer idiom
(2^24 fixed-point grids, zero-free +1-Laplace cells with the
remainder booked on the first argmax cell,
`from_nonzero_fixed_point_probabilities`, one model per symbol
`encode_symbols`/`decode_symbols`) runs on text streams with exact
reconstruction and negligible serialization overhead. The engine is
portable. The context-family ladder STOPS at the authorized
order-2; the empirical-vs-prequential divergence is recorded as a
measured open question and opens NO mechanism work under LTCB-0
(higher orders, better priors, mixing, dictionaries, and structural
transforms are excluded by the protocol).

## Dispositions and consequences

1. **LTCB-0 CLOSED on its measured result.** Engine portability
   verified; text-specific evidence (this record) stands on its own;
   image-track negative verdicts were not consulted and continue not
   to transfer in either direction.
2. No production promotion, release authorization, wire change, or
   portfolio change; production HOLD unchanged. Text-specific
   results are NOT evidence about the image track.
3. Any next rung (prior redesign, context mixing on text, larger
   frozen corpus) requires a new pre-registered protocol and a new
   authorizing decision; it is not opened here.
4. Artifacts: `research/results/ltcb0/` (gitignored) — `probe.log`
   (full measurement log with G-identity ok per cell),
   `ltcb0.csv` (per-cell CSV). Instrument committed as a test;
   production paths untouched.
