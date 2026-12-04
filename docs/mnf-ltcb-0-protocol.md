# MNF-LTCB-0 protocol — entropy-engine portability consideration

Status: PRE-REGISTERED (authorized for consideration upon MNF17-P3
closure; execution is a separately scheduled step under this document).
Research track, FULLY ISOLATED from the production image codec. The
image-specific negative verdicts of HP1, HP8, HP8-I/R, HP8-P, and
MNf17-P2 do NOT transfer to this track, and this track must not change,
touch, or gate production.

## Purpose

Test whether Manifold's entropy engine — the exact integer
renormalized queue-coder arithmetic (constriction 0.5.0 queue backends)
behind the mix backends' exact serialized wires — is reusable as a
standalone entropy engine on TEXT streams, where the LZ77/Grammar-5
portfolio's assumptions (byte-pair locality, reference frames, tile
geometry) do not apply. This is the entropy-engine portability
question, not a text-compression product claim.

## Scope of MNF-LTCB-0

1. ISOLATION: a test-only probe (`tests/ltcb_0_probe.rs`) plus, if
   needed, a new standalone research module — no imports of production
   image modules (`mnf8`, `mnf6`, `img`, `mix_coder`), no production
   feature flags, no build changes. The only shared surface: the
   constriction queue-coder wrapper patterns (already crate-level) and
   the exact fixed-point probability arithmetic idiom exercised by the
   mix backends (2^24 grids, from_nonzero model construction,
   encode_symbols/decode_symbols).
2. MEASURE (a probe, not a product): on a small text corpus (to be
   frozen at execution: committed fixture bytes only — e.g. the repo's
   LICENSE + docs excerpts + a pinned public-domain excerpt), per
   byte:
   - order-0, order-1, and order-2 byte-context models built with the
     SAME fixed-point idiom, prequential (never look ahead), exact
     round-trip (decode reproduces the input byte-exactly — G-identity);
   - engine overhead vs a plain 64-bit counter coder on the same
     models (wall + bytes); all costs charged (G-accounting).
3. GATES (pre-registered now):
   - G-identity: decode(byte stream) == input, 100%.
   - G-accounting: models, contexts, headers charged in the reported
     codelengths.
   - G-codelength: prequential bits/symbol reported per file per
     model; the comparison is informational (no promotion semantics).
   - G-isolation: no production module imports; the wire format is a
     research-only probe format, never shipped.
4. NON-TRANSFERABILITY: image-track verdicts (tensor probability,
   conditional corrections, backend vector reuse, SIMD shapes) are not
   evidence here; the text track starts from its own measured ground
   and may conclude anything its own measurements show.

## Failure policy

Any gate failure or any production-surface coupling discovered during
execution closes LTCB-0 and records the violation. Success does NOT
authorize any production change, release, or wire change; it only
records that the engine port is measured and portable, and opens no
beyond-LTCB-0 scope without a new memo.
