# MNF18-R0 Track B — Applicability Census Record (CLOSED 2026-12-04)

Authorized under the census scope in docs/mnf18-r0-ready.md (protocol
commit GH ac33a7b / GL cd8f5d9). Executed 2026-12-04; single run,
5.9 s wall (budget 1200 s — inside). Authoritative measurements:
census_results.json / census_results.csv with digests in MANIFEST.md.

## Scope discipline

Mechanisms: ONLY the qualified SUB2D / SUB1D / numeration table+predicate
families with frozen bounds (2D route skipped at >64 colors, numeration at
>25, 1D requires exactly 2 colors). Population frozen, 36 fixtures in 5
classes: synth 5, photos 10, heldout 5, heldout-photos 10, refs 6
(XM-0 loader). Five known-generator controls (attempted blind) kept
separate from census results. Repairs R1 (population keying, probe-side)
and R2 (wire iters = actually-searched materialization rounds) applied
inside this probe; research/xm2/ untouched (digests intact; XM-2
dispositions preserved verbatim — UNRESOLVED stays UNRESOLVED). R3
(tile-census seed fix) not required — no local-dynamics mechanism in the
authorized scope — skipped, documented. Harmonic, DEC spanning-tree and
the naive mixed selector never opened.

## Census verdict (primary result)

0 of 35 multi-color production fixtures (all 5 classes) have any accepted
discovery candidate. Photograph/texture/page classes sit at 79-256 colors
(out-of-family per the frozen bounds); the 12- and 3-color fixtures
(screenshot, poster, document) failed all frozen families on candidate
read-off (no anchor-consistent rule, no numeration table, no 2-letter
morphism). ZERO non-degenerate classes reach the frozen >=5%
incumbent-beating entry criterion.

Class eligibility: NO class qualifies for native-entry consideration.
The threshold is met by exactly one fixture in one class, disclosed as
degenerate: solid_256x256 (uniform), discovered via the base-2 constant
pair-table route — charged wire 17 B vs production incumbent 875 B,
byte-exact mirror, savings 98.06% (synth: 1/5 hits; the honest aggregate
includes it). Beyond one symbol there is no generative structure to
exploit on that fixture.

## Incumbent and evidence quality

Incumbent = the production binary at Track-A-baseline sources
(byte-identical to published v1.17.2) encoding each fixture: gradient
3,738 B; noise 196,929 B; repeat 1,760 B; screenshot 3,947 B; solid 875 B;
document 1,468 B; poster 1,912 B; camera 235,709 B; full per-fixture
table in the JSON. Production-byte-exactness authority: the codec's own
conformance gate (109/109 at the same sources). The probe-level RGB verify
instrument (stdlib gray-proxy PNG parser) verified 2 of 36 fixtures and is
instrument-limited on multi-channel sources — DISCLOSED. All charged
candidate wires were byte-exact self-checked by the probe's independent
mirrors.

Aggregate opportunity (optimistic estimate per the mandate): concentrated
entirely in the single degenerate fixture; non-degenerate aggregate =
0 B — there is no incremental production savings estimate beyond it.

## Discovery frequency / costs

Per-attempt search cost recorded per fixture in the JSON. Control
instrument fully alive: all five known-generator fixtures re-discovered
blind with byte-exact mirrors — fibonacci sub1d 30 B, nu-b sub1d 32 B,
u2-a sub2d 30 B, u2-b sub2d 32 B, num5 auto 41 B (census-wire framing is
slightly larger than XM-2's canonical 27/27/28/32/41 B because the census
header charges additional fields; wire-iters = searched rounds per R2).
Fibonacci and nu-b discoveries are sample-equivalent realizations — their
materialization lengths differ from the pinned generators while the
sampled sequences agree on the whole observation window (finite
observational equality, per the standing evidence-class vocabulary).

## Dispositions

Track B CLOSED: the qualified mathematical mechanisms show no
production-class applicability beyond one degenerate constant witness.
XM-2 gate dispositions unchanged; no repair beyond R1/R2 required;
closed mechanisms untouched. Native-prototype entry (Track C-5): NOT
earned — every non-degenerate class 0%; recommendation recorded to
proceed to no native prototype from this census.

## Provenance

Probe: research/xm18/census_probe.py (stdlib-only; imports xm0/xm1/xm2
verified arms; SHA-256 digests below; regenerates via
`python3 research/xm18/census_probe.py`). Incumbent produced by
target/release/manifold at the census-run sources. Production HOLD; wire
parity; XM-0/XM-1/XM-2, LTCB and all closures intact; nothing promoted,
released or wire-changed by this census.

| artifact | sha256 |
| --- | --- |
| census_probe.py | ad3678a5419c99b1120809a5540fa90ac2f15e0faf85f877aa27a66077dd8171 |
| census_results.csv | 5335e3efc570dd988aaffd9bba301400c6540cab54ab3e0ed4e97da48e1e6040 |
| census_results.json | e1beba7194d22e125dcd44a2e64492caa89106dc2b8ef1b4cacf3a28146dcf4f |
