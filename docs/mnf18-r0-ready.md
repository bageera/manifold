# MNF18-R0 — v1.18.x Release-Readiness Report

Prepared 2026-12-04 under the release-readiness directive (preparation only;
no promotion, no release, no wire change, no XM-3). Authoritative records
cited; every standing disposition preserved (XM-0/XM-1/XM-2 closures incl.
mixed verdict + four-way classification, LTCB closure, all previous negative
dispositions, production HOLD, P3's separate gate).

## Track A — Engineering readiness

### A1. Fresh matched v1.17.2 reference baseline (measured this session)

| Reference | Value |
| --- | --- |
| Repo version (HEAD, GH `67592e2`) | `Cargo.toml` 1.17.2 — matches published crates.io lib+capi 1.17.2 (ver. id 4064437) |
| Production source parity vs publish reference (`d4ae24a`) | `src/` EMPTY diff; `docs/format.md` EMPTY diff — byte-identical (`src` tree aggregate SHA-256 `f17e92e2…`) |
| Packaging diff vs publish reference | `Cargo.toml` +2 lines only (post-publish `research/`+`docs/` excludes) |
| Fresh `make test` (this baseline) | **109 passed / 0 failed**, MAKE_EXIT=0 (incl. mnf6 5, mnf8 16, ltcb suites, conformance) |
| Fresh local crate pack | SHA-256 `cb94f9d7…` — differs from the published digest (`ea249581…`) exactly because of the post-publish packaging files (excludes + changelog); surface verified: **0** `research/xm*` entries, src/benches/examples/tests only |
| Wire policy | `docs/format.md` unchanged since publish — v1.17.x wire frozen |

Baseline is **matched**: production sources identical to the published
v1.17.2; all divergence is packaging-only. This is the reference for every
v1.18.x performance/compat gate below.

### A2. P3 promotion protocol (returned; NOT executed; no promotion before
its separate gate is accepted)

Pre-conditions: baseline A1 valid at execution time; P3 branch/patch set
unchanged since its qualification record; no XM work may execute
concurrently.

| Gate | Content | Pass condition |
| --- | --- | --- |
| P3-G1 wire parity | Encode with P3 → decode with the current incumbent decoder and vice versa, on a frozen fixture set: all production `testdata/` classes + 16 structured fixtures reused from the XM-0 loader | Every stream round-trips byte-exact through both encoders in both directions; stored encodes decode identically via incumbent and P3 decoders |
| P3-G2 performance | Matched release benchmarks vs baseline A1 (existing `benches/decode.rs` suite + corpus run) | Encode ≥ the qualified P3 numbers; decode within 0% regression of baseline median; corpus medians recorded in the promotion record |
| P3-G3 resource behavior | Peak RSS and allocation stability on 512², 2048² roundtrips (10× repeat) | Peak RSS ≤ recorded v1.17.x budget on 2048²; no monotonic growth across repeats; results recorded per run |
| P3-G4 determinism | 10× double-encode byte-identity per fixture; one cross-platform CI validation run | Byte-identical streams per fixture across repeats and runners |
| P3-G5 large-image workloads | 2048² and 4096² synthetic + largest testdata fixture: full roundtrip with time and resource caps | Byte-exact; time and RSS within A1-scaled caps; recorded |
| P3-G6 full regression | `make gate` + fuzz smoke + corpus + conformance suites | 109+/green, same-or-more coverage than baseline; zero failures |
| Abort conditions | Any parity failure, any decode regression, any unbounded growth → P3 excluded from v1.18.0, no retry within the same authorization | — |

Output artifact: `docs/v1.18-promotion-record.md` with all measurements +
explicit recommendation. Promotion itself requires separate acceptance.

## Track B — Mathematical applicability census (protocol; discovery-first)

In scope: ONLY mechanisms qualified in XM-1/XM-2 — 2D uniform substitution
(`sub2d`), nonuniform/1D substitution (`sub1d`), and the numeration
table/predicate route (XM-2 G4/G11-qualified classes). Explicitly out of
scope (never reopened): discrete harmonic reconstruction, DEC spanning-tree
integration, the failed naive mixed selector, tropical arms beyond their
closed discovery-scoped disposition, all other negative closures.

### B1. Fixture classes (census population)

Production-relevant first: (a) every class in production `testdata/`
(photographic, synthetic, text-like, flat, gradients — whatever the tree
holds, categorized once), (b) the XM-0 reference images (already cached),
(c) structured generators reused from XM-1/XM-2 fixtures (already
committed; rebuilt by the census probe from pinned rules, zero new
artifacts). Population = existing artifacts only; no new fixture design.

### B2. Measurements per fixture

1. **Incumbent wires**: the real production codec's complete encoded bytes
   per fixture (the actual incumbent, not a surrogate), plus the XM-0
   grammar and LZ/pairs controls for context.
2. **Discovery-first attempt**: frozen XM-2 families applied without
   generator knowledge; per attempt record candidate frequency (found /
   attempted), search overhead (CPU seconds per attempt), and — where the
   wire wins — complete charged description bytes.
3. **Incremental savings**: candidate wire − incumbent wire, counted only
   where the candidate would replace the incumbent; aggregate potential
   savings per class.
4. **Useful-image classes**: the census names the classes where
   substitution/numeration beats the incumbent (if none: the census
   reports zero-wins honestly — a valid result).

### B3. Required XM-2 instrumentation repairs (only-when-required rule)

Repairs are made exclusively inside the census probe if selected mechanisms
need them; original XM-2 artifacts and gate dispositions remain untouched
(UNRESOLVED stays UNRESOLVED; no retroactive PASS):

| Repair | Needed by | Note |
| --- | --- | --- |
| Tile-census seed from the tile's anchor symbol (was id-0) | local-dynamics counting only | if the census stays global-only, skip entirely |
| Discovery-result keying across dev/qual dictionaries | candidate-frequency counting | one-line bookkeeping fix |
| Wire iters = actually-searched materialization rounds | any sub1d-class charged-wire comparison | required for honest wire charging on nu/a-class fixtures |

Budget: ≤ 20 min CPU; byte-exact mirror required for every charged wire;
research-only, excluded from crate contents; results under `research/xm18/`
with digests.

## Track C — v1.18.0 release scope (proposed; separate authorization required)

1. **Content**: production code only. v1.18.0 includes P3 **iff** gates
   P3-G1..G6 are accepted under Track A; if P3 is rejected or unexecuted,
   no v1.18.0 is cut (a release with no production delta has no purpose).
   Mathematical candidates (substitution/numeration) are NOT part of
   v1.18.0 regardless of census outcomes.
2. **Performance requirements**: no decode regression vs baseline A1
   medians; encode improvements recorded per-class from the corpus suite.
3. **Compatibility policy**: wire format frozen at v1.16..v1.17.x layout —
   no MNF-format or header changes in v1.18.0; any future wire extension
   requires a separate design record + decision.
4. **Security gates**: `cargo audit` clean at release time; published
   digest match verified post-publish; crate surface limited to
   src/benches/examples/tests (per A1 surface check) with `tests`
   intentional; no credential or absolute-path material in crate files
   (grep gate).
5. **Conditional native prototype entry** (Rust implementation of any
   qualified mathematical mechanism): only after ALL of: Track B census
   executed; at least one production-relevant class with measured
   incumbent-beating savings ≥ 5%; wire/format implications scoped to a NEW
   versioned format (never silently into current wire); a separate
   qualification protocol authored. Entry is a recommendation, not an
   authorization.
6. **HOLD discipline**: production HOLD persists through Tracks A/B and
   until any release is separately authorized.

## Recommended path (for separate authorization, in order)

1. Authorize Track B census execution (it reuses committed instruments and
   fixtures; zero new mechanisms; repairs limited to B3).
2. Authorize Track A P3-gate execution when the P3 patch set is presented.
3. Cut v1.18.0 only per Track C, decision deferred until 1–2 report.
