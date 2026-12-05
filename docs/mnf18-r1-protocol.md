# MNF18-R1 — Production Opportunity Census: pre-registered protocol

Status: PRE-REGISTERED before execution — RETURN-ONLY (authorizing memo
2026-12-05, "MNF18-R0 Closure and MNF18-R1 Preparation"; awaiting the
separate execution authorization). Preparation produces this protocol
and nothing else: no probe code, no runs, no production modifications,
no wire-format changes, no new mathematical candidates, no promotion,
no release publication. Production HOLD active throughout.

## Acceptance recorded (prior state)

- P3-G1..G6 closure ACCEPTED at GH 3ceb9da / GL 4f873dd: all gates PASS
  byte-neutral, end-to-end −0.5% (within reported variance) → **NO
  PROMOTION**. P3 is correctness-qualified but economically unqualified.
- Recorded separately and kept separate forever: the 6.77% mix-wall
  improvement was a RESEARCH-HARNESS (harness attribution) result; the
  −0.5% is the MEASURED production-path change (p3_qual_record.md).
  Historical harness numbers are never quoted as production evidence.
- The ordering candidate remains in-repo isolated behind `MNF18_P3_ORDER`
  (once-per-process gate, OFF by default, wire identity proven). No
  further P3 ordering experiments; not eligible for a published release
  without separate authorization.
- v1.18.0 is NOT published under the Track C scope (no production
  delta, no release — the operator's rule from R0 Track C).

## Objective

Identify a MEASURED production opportunity that can justify a revised
v1.18.0 scope, by decomposing what the shipped encoder actually charges
(bytes, wall, RSS) and ranking where removable representation overhead
 lives. Measurement-first: every claim after execution traces to a
number in the run artifacts.

## Rungs R1-00..R1-11

- **R1-00 Freeze + harness.** Commit the driver set (stdlib Python, no
  new dependencies), the frozen populations, profiles and caps above;
  verify the incumbent command reproduces the recorded v1.17.2 wire
  digests on the population before any census run. Instrument-alive
  check first (`--mnf8=maximum MNF17_P1D6_STATS=1` prints the `[d6]`
  counters; decomposition driver's section sums must equal file size
  exactly on the control set).
- **R1-01 Complete production wire-byte decomposition.** For every
  population fixture: full byte accounting per wire section
  (header fields w/h/tile/tile_count/plen/flags/backend at the
  documented offsets, metadata/palette, record/tag framing, atlas and
  reference tables, entropy payload(s), tail). Two columns per section:
  format-invariant overhead (container framing the format REQUIRES
  as-is) vs content payload. ACCOUNTING RULE: section sums == file size
  exactly; any fixture where they do not is reported as an
  instrumentation failure, never adjusted.
- **R1-02 Constant-field overhead attribution.** The measured 875 B
  solid_256x256 incumbent is decomposed per section (R1-01 tables),
  attribution per byte class, and extrapolated over the constant-field
  diagnostic controls. The 17 B XM numeration description is RECORDED
  as the degenerate external witness only — NOT assumed attainable in
  the production format; no mechanism is proposed from it here. The
  constant-image framing observation stays the separately-recorded
  engineering interest from the R0 memo (outside v1.18.0, no reopening
  of structural mechanisms).
- **R1-03 Small-image framing economics.** Size sweep on synthetic
  diagnostics (solid + gradient at 32/48/64/96/128/192/256, plus the
  smallest real fixtures): wire size vs image size, fixed floor
  (header + framing floor) extracted by regression in B and B/kpixel;
  the size below which overhead dominates payload is reported as a
  measured crossover, never tuned.
- **R1-04 Channel- and region-framing economics.** Per-fixture
  attribution of wire bytes to channel split and to tile/region
  granularity as encoded (atlas tile tables from R1-01), measured on
  the frozen population: what per-region/per-channel framing actually
  costs vs a computed floor. Diagnostic only — no alternative framing
  is prototyped.
- **R1-05 Encode-stage profiling.** Per-stage wall (prep / candidate
  evaluation / mix / seal/write) measured via the existing in-crate
  instruments (`mnf17_p1b_decomp` family, env-gated `#[ignore]`) on the
  frozen cohort; end-to-end `/usr/bin/time` medians recorded alongside.
  Decode-stage wall measured on the same fixtures (profile
  default/balanced).
- **R1-06 Decode-stage profiling.** As the second half of R1-05 data:
  decode wall + peak RSS medians per fixture/profile, decode wire
  compatibility asserted via `manifold verify` (byte-exact) after every
  decode run.
- **R1-07 Candidate search work and rejection costs.** D6 counters
  (`MNF17_P1D6_STATS=1`, `--mnf8=maximum` path) per fixture: completed,
  dominated, dominated-symbols; combined with R1-05 stage walls to
  attribute measured wall time to winning vs rejected candidate work.
  Zero false eliminations cross-checked (the standing instrument
  asserts; any mismatch aborts the census per the frozen protocol).
- **R1-08 Maximum-profile runtime vs incremental benefit.** Default vs
  `--mnf8=balanced` vs `--mnf8=maximum` across the population: wall
  medians, RSS, and final wire bytes; benefit = bytes(max) − bytes(best
  cheaper profile), cost = wall + RSS delta. The 4096² maximum-profile
  >600 s timeout is carried as a DISCLOSED PRE-EXISTING PROFILE
  LIMITATION (NOT a P3 regression); large synthetics run under
  default/balanced, and `--mnf8=maximum` is capped to ≤2048² inputs in
  this census by the frozen budget invariants.
- **R1-09 Memory and scaling.** Peak RSS and transient footprint
  (usr/bin/time max-RSS medians; any in-crate counters already
  available, no new Rust instrumentation required) over the R1-03 size
  sweep and the large synthetics; scaling exponent reported
  descriptively (bytes and wall vs pixels), no fit claims beyond the
  measured range.
- **R1-10 Opportunity ranking (measured production economics).** One
  ranked table combining R1-01/02/03/07/08: candidate opportunity =
  (measured removable pool in bytes, wall/RSS cost of reaching it),
  ranked by net bytes saved per unit cost; each row carries its source
  rung numbers. Entry proposal floor stated HERE before execution: a
  candidate becomes a v1.18.0 scope proposal only with ≥5% aggregate
  net reduction on a frozen class AND ≥1,000 B aggregate net pool over
  the population (the R0 threshold family), measured byte-exact with
  reconstruction. This protocol pre-authorizes NOTHING: the ranking is
  evidence for the separate scope decision.
- **R1-11 Closure record.** research/r1/ artifacts + docs/mnf18-r1-
  census-record.md (per-fixture/per-class/aggregate tables, resource
  results, digests, MANIFEST SHA-256 per artifact, ledger + CHANGELOG
  updated), explicit MEASURED/ESTIMATED/HISTORICAL separation, and the
  revised-v1.18.0 scope recommendation (or its "no measured
  opportunity" verdict) returned for the separate authorization.

## Frozen before execution

- **Population** (identical to the Track B + P3-G1..G6 population): the
  36 census PNG fixtures (testdata synths: gradient_320x240,
  noise_256x256, repeat_256x256, screenshot_640x400, solid_256x256;
  testdata/photos; testdata/heldout; testdata/heldout-photos;
  research/xm0/fixtures refs) plus synth_2048_lcg and synth_4096_lcg
  (regenerated to /tmp by the driver, seeds 0x11/0x12). R1-03/R1-09 add
  ONLY the synthetic size-sweep diagnostics (solid/gradient constants
  listed above), generated by the driver, seeds fixed, committed as
  generator code not data.
- **Zero-information controls:** the noise fixtures (uniform-seeded
  LCG) — decomposition and counters must show no "opportunity" signal
  on them beyond format framing; any candidate win on random data flags
  the instrument, not the codec.
- **Profiles:** CLI default (the shipped production path) primary;
  `--mnf8=balanced` and `--mnf8=maximum` measured as profile variants
  (compound flag form only — the bare `--mnf8` parser trap stays
  documented). Incumbent = the local release binary built at the
  current tree; rebuilt once per census execution, digest recorded in
  the manifest, and NO source edits between census runs (a source edit
  invalidates the binary vintage).
- **Instrumentation:** stdlib Python drivers under research/r1/
  (reuse xm0 png helpers where needed); `/usr/bin/time -l` wall +
  max-RSS (macOS reports BYTES — divide by 1024²); D6 counters as
  above; wire section tables from docs/format.md offsets; no new Rust
  code paths beyond existing env-gated instruments (a new instrument
  would itself be a change to disclose — none is planned; if one
  becomes required, the protocol is amended BEFORE execution, not
  after observations).
- **Budgets:** ≤20 min CPU per rung (each rung resumable / batched to
  workspace files), whole census ≤2 h total; large-image runs cap wall
  at 300 s and RSS at 2.5 GB per fixture (declared before measurement,
  matching the frozen G5 caps); anything exceeding a budget is reported
  as exceeded, not silently truncated.
- **Measurement definitions:** wall and RSS as medians of ≥3 interleaved
  repeats (base before candidate conditions where applicable — here
  incumbent-only census, so profile arms interleaved); byte counts exact
  integers (no averages); per-fixture → per-class → aggregate reporting
  with sums landing exactly; XM/numerations results quoted only as
  historical external witnesses, never merged into measured production
  columns.

## Distinguishing rules (fixed by the memo)

- Existing format overhead = container framing/header/floor the
  wire REQUIRES unchanged (wire compatibility preserved); removable
  representation overhead = measured bytes attributable to choices the
  encoder could make differently WITHOUT changing the wire format or
  decoder. Every R1-01/R1-02/R1-03 row carries which column each byte
  bucket belongs to; a bucket that cannot be classified is reported
  unclassified, not forced.
- The 17 B constant-image description is external evidence, recorded
  once, never treated as a production-format target.
- Closed mechanisms stay closed: P3 ordering (correctness-qualified,
  economically unqualified — no new ordering experiments), XM
  substitution/numeration production eligibility (closed negative), the
  constant-image exception (engineering interest only), harmonic
  reconstruction, DEC spanning trees, the naive mixed selector, LTCB
  (study closed), HP/BZ16 dispositions, MNF10/GSE isolation.

## Abort conditions (frozen)

Any of these aborts the census and returns the failure record: a wire
digest changes under investigation (no encoder is modified — this can
only mean environment contamination); decomposition sums ≠ file size on
any fixture (instrumentation failure); a false elimination signal in
the D6 instrument; decoder `verify` failure on any roundtrip; any
production source edit during the census. Thresholds above are frozen
before execution; no threshold may move after observations.

## Deliverables (on the execution authorization)

research/r1/ drivers + JSON/CSV per rung + MANIFEST; docs/mnf18-r1-
census-record.md with the R1-10 ranking table and dispositions; ledger
+ CHANGELOG updated; per-remote commit push with ls-remote read-back.
Nothing merged into production; v1.17.2, HOLD and wire compatibility
preserved.
