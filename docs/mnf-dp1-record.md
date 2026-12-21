# MNF-DP1 — Mathematical Discovery gauntlet record: EXECUTED AND CLOSED

Program: MNF-DP1 (governing protocol docs/mnf-dp1-protocol.md;
distinctness audit docs/mnf-dp1-distinctness.md; population
docs/mnf-dp1-population.md). Execution authorized 2026-12-20 (operator
message "MNF-DP1 — Execution Authorization"); pre-registration commit
bc47360 ("MNF-DP1 PRE-REGISTERED, RETURN-ONLY") pushed and verified on the
GitHub lineage before any measurement began. Research-only Python battery;
NO src/ changes; production HOLD intact (v1.17.2, wire parity, P3 OFF,
production wire consumed via the committed CLI forms for B6 rows only).

## 0. Frozen thresholds and gates — quoted, then dispositioned

Frozen at pre-registration and unchanged: G0 distinctness (audit = entry
license, only DISTINCT or control-bearing OVERLAP advance); G1 exactness in
domain; G2 byte-exact reconstruction on every eligible completed arm (in-arm
assert, sha256); G3 meter `Σ sections == len(payload)` inside every arm
(32 B header + zlib-9 descriptor/independent/exception streams, varint
parameters); G4 blind discovery input = bytes only; G5 two tiers —
exploratory: class ≥ 2 completed fixtures, median net vs strongest matched
control C*(f) ≥ +15% AND best fixture ≥ +15%; qualification: median ≥ +5%
AND ≥ 1,000 B pool AND Level-4 transfer ≥ +15% AND blind reproduction on
qual; for lane E the predictive floor is CI-separated ≥ 0.01 bits/symbol
causal-prequential (= 10 bits/krow in the census units); G6 qualification
fixtures unavailable to development; G7 zero exact discoveries on the 8
negative controls (shuffled fixtures = false-structure calibrators); G8
complete computational accounting with 120 s child deadlines; G9 seeds
literal + digests + MANIFEST + anchor re-runs; G10 research isolation.

Dispositions: G0 enforced (A16 cross-channel/R-lane classes carried the
audit's binding rows); G1 ✓ on every lane gate arm; G2 ✓ every measured
wire arm (assertions inside arms; no estimate billed); G3 ✓ every arm
(sections_ok recorded per row); G4 ✓ harness-enforced (neutral ids
dp1_f01..f48; parameters only in materialization); G5 dispositions per
lane below; G6 ✓ (qual arms ran only after the dev freeze; dev arms never
touched f25/f26/f41/f42/f43..f48); G7 ✓ zero accepted discoveries on the
eight negative controls after the vacuousness fixes (the two E12
NEG-guard defect rows on f23/f24 are recorded overfit indicators, not
accepted discoveries); G8 ✓ (recorded per arm; zero censored arms in the
final battery); G9 ✓ (digests + MANIFEST; anchor re-runs byte-identical);
G10 ✓ (battery only wrote research/dp1/ + docs/).

## 1. Instrument-fix sequence (disclosed verbatim)

Finalizations between the returned pre-registration and the freeze commit
bc47360: S07/S-c2 wording (b estimated blind by exact difference-mode,
verified exhaustively, descriptors charged); R04 window-partition set
{24,40,44,48} frozen; M02 separable candidates (T,S) list frozen; cell
precedence at tile-seam intersections (h-row wins); Fisher–Yates draw =
advance 31-bit state, j = state mod (k+1); PT-E block indices seed; the
population doc's symbolic seeds 0x00DI<SYM> pinned to
int(SHA-256("DP1-<SYM>")[:8], 16); KPOS orientation fixed to row = b1 mod H,
column = b2 mod W (pre-materialization).

Execution-time instrument fixes, each with the affected arms re-measured
(old rows invalidated, never silently kept): constructed-RGB fixture layout
conformed to the frozen per-channel-concatenated plane format (f03/f09/f45;
loader channel count derived from bytes) — all arms on those fixtures
re-run; f15's corruption override re-pointed to per-plane positions;
f09/f45 product-term coefficients conformed to the frozen doc (f09 k=2,
f45 k=4 — the builder had fused the modulus into the coefficient); f12's
exchange grid re-oriented to its doc spec (56×40 — the builder had
swapped W/H); lane M separable basis normalization corrected (wp must be
the row-class-0 class modes — the m00 XOR made row-class-0 classes
self-inconsistent); M04 index/exception section swap + image reassembly
(not block-stream concatenation); baseline dedup/qtree reassembly fixed the
same way; baseline lag sweep given a sample-screen shortlist for large
planes (whole-image argmin over the shortlist; disclosed in-arm);
E00's keystream drawn from ONE KS instance (a fresh instance per byte had
produced a constant stream); E12's λ grid head-pick initialized at +inf
(best_bits=0.0 made every λ lose and zeroed all gains); R30's C-table
decode index corrected to the encoder's (i-parity-major) order; lane S
decode re-based on the transmitted streams (T from desc; 9 param bytes
i2[0..8]) after an off-by-one that also mislabeled S02-f02 as "S01" and
destroyed the gate row (runner now verifies evidence existence on rc=0);
S02/S03 interior-consistency cap denominator corrected (cells, not
distinct values); lane C acceptance made family-faithful — regen-from-seeds
with the declared zero-fallback, cascade/fallback positions family-covered
and corruptions charged as exceptions (the prior raw-coverage gate
mis-measured the declared family); lane A vacuousness cap added (models
whose exception share exceeds 25% of the plane are exception-storage, not
determining relations — the cap rejected exception-heavy "fits" on noise
and on f41/f12); lane S01's missing ev initialization; summary-side: blind
discovery (B: exact arms) separated from exploratory economics (dev-median
gate), novelty ladder implemented per the frozen anchors (0.25 exact
without dev-median claim; 0.5 dev median ≥ +15%; 0.75 + qual ≥ +15%;
1.0 + gate/obligations), C's two classes filtered by the arm's discovered
family member, R's declared classes marked control-parity (nested-control
rule), and T denominators = classes with qualification attempts.

Materialization conventions (disclosed): partial block grid edges
(f11's 120 rows vs 16-blocks — ceil row count, row-major const index);
PNG decoding = stdlib, color type 2 only encountered (all 16 reference
files), filters 0–4 handled; baseline B7 quadtree control realized as a
merge-RLE dyadic block grammar (bounded XM-0-class realization, disclosed);
lane E's comparator substitution: the frozen matched causal control is an
adaptive order-1 context model (decoder-reproducible, zero model bytes) in
place of production P0, which is Rust-internal and outside this battery's
Python scope — every E number in this record is measured against THAT
control and is not production-comparable (HP1/HP2/P2AB bars remain the
production-relevant entries).

Budget clock: ONE persisted clock (.clock.json) started at DP1-00. Raw
elapsed at freeze 2058 s; the raw clock includes harness idle and one
session interruption (the FC1 budget-clock imperfection precedent), so the
enforcement accounting uses the cumulative phase walls: materialize +
baseline 1119.1 s, lanes_dev 851.5 s, lanes_qual 13.6 s — battery wall well
inside the frozen 3 h global; per-lane 20-min budgets never bound (largest
lane wall 174 s inside re-runs); zero arms hit the 120 s child deadline in
the final battery.

## 2. Population (materialized, digested)

48 fixtures materialized exactly per the frozen doc; per-fixture sha256 in
research/dp1/population.json (written at DP1-00; byte digests of the
regenerable .bin files excluded from git, per MANIFEST). Reference PNGs all
8-bit RGB color-type-2. Exchange-grid fallback counts: f06 40, f12 50,
f48 0; f18 = f06 + 12 corrupted cells. Multiset property of the shuffled
controls verified at materialization. population.json's digest table was
rewritten twice while fixture bytes were still being conformed to the
frozen doc (RGB layout; f09/f45 coefficients; f12 orientation) — every
affected arm re-measured after each change; the final digests are the
frozen population of record.

## 3. Per-lane verdicts (independent)

Vocabulary per the frozen list. Class tables: full per-class rows in
evidence/dp1_class_econ.csv + summary/dp1_verdicts.json; per-fixture rows
in evidence/dp1_arms_all.csv; C* per fixture in
evidence/dp1_baseline_summary.csv.

### Lane S — Positive (exploratory class claim)

Blind discovery 3/3 declared classes; the S02 mechanism (partition
+ tile-constant compatibility with affine restriction maps + certified-
necessary corrections) reconstructed f02/f08/f14 (dev) and f44 (qual)
byte-exactly at 80/88/114/95 B against C*(f02/f08/f14/f44) = 215/236/—/256
(zlib-9-class arms; lagw/MED dominate on plain periodic content only).
Dev median +55.3% ≥ +15% and qual f44 +62.9% — the exploratory tier passed
end-to-end (L1 gate S01 exact 80 B; L2 blind ✓; L3 median ✓; L4 qual ✓).
Caveats, disclosed: the three declared classes are three facets of ONE
mechanism (partition+maps+corrections) — novelty 1.0 reflects the frozen
rubric applied to the shared evidence, not three independent mechanisms;
correction minimality is necessary-per-cell but the global-section MINIMUM
was not certified (bounded alternative search not executed). Reference
fixtures: no wins (S03 census rows not triggered; transfer median 0.0).

### Lane E — Positive (exploratory firing surfaces; census-only)

Gate E00 PASS (correlated 4.575 vs random 8.0 bits/sym under the frozen
control). Family census over 38 dev + 3 qual fixtures: scale-operator
family and block-position family pass the frozen floor + stability rule on
dev (median > 10 bits/krow, ≥ 60% positive) and qual (f47 +30.0, f41 +21.4
krow); flatness/equality family at/below HP1's published numbers → no
claim (0/3rd class). The PE-class firing surface: f05 blk16 +12.53 krow
(= 0.0125 b/sym) — CI floor met against the frozen comparator. Two-ledger
arithmetic (DISCLOSED: ideal-bit accounting; coder-interval realization
unmeasured, HP2 precedent): PE-class net ≈ +46 B − 11 B descriptor ≈ +35 B
archive-standalone vs the frozen control — NOT a wire result and not
production-comparable (the control substitution is the binding caveat).
Recorded negatives: f19 (noise) −3.79 krow best (λ-overfit on
incompressible content); G7-guard defects on f23/f24 (shuffled controls)
are recorded λ-overfit indicators with the negative-control discipline
applied; constant-content gains (f27 +17.3 krow) are smoothing-ASYMMETRY
artifacts (corrector α=0.5 vs baseline α=128 floors), shown arithmetically
in the arm evidence and EXCLUDED from information claims. Reference-class
median 0.0 with the f41 row flagged (position-structure gain +21.4 krow —
real causal signal against THIS control, not transferable to production
economics without the P0-based rerun).

### Lane A — Positive (exploratory claim on constructed classes)

Determining-relation discovery exact and byte-cheap where the generator
guarantees structure: f03 full-RGB 186 B vs C* 390 (+52.3%), f15 (PT-A)
exact with 16 exceptions/plane, f09/f45 exact post-conformance (187 B,
+7.9%/+... f45 +16 B net), f27 (constant color) relations exact (wire 180
vs C* — LOSES to B4's 60–90 B constant coding, recorded). The 25%
vacuousness cap rejected exception-carried non-relations on noise/shuffle
genuine-negatives (G7 clean). Valuation/CRT/compatibility instruments
recorded as censuses with zero claimed savings where nothing determining
emerged (A03/A04 rows), per the frozen conservation rule. Reference
fixtures: photos reject (ocean/terrain per-plane none) — transfer median
0.0; the exploratory claim is constructed-class only. Verdict: exploratory
class claim (synthetic table median +42.1%), Level-4 transfer NOT met.

### Lane M — Positive (Levels 1–2 witness; Level 3 not met)

Blind discovery 4/5 classes exact: GF(256) separable circuits
(f01/f07/f13/f43 → 167/176/269/148 B with 19–21 basis bytes), GF(2)
bit-plane bases (288/336/517/287 B — LOSES to the byte-level basis, as
predicted), cross-channel affines (exact reconstructs; wires LOSE to B5,
median −(large)), patch row/col equality circuits (exact; lose to zlib
whole-plane framing except f07 +8%). Economics: f07 +65.3% and qual f43
+53.8% are real wins; f01 −8.4% (the per-window-lag control's T=8 head
beats the 19-byte basis by 13 B) and f13 −74.7% (56 exceptions) drive the
dev median negative → NO exploratory claim under the frozen rule. G7 clean
(all 8 negatives reject). The Z256 class ran as its declared control
(genfunc rows); nested-control discipline held. Honest structural finding
for the successor question: on separable-period content the transmitted
basis competes with a same-information lag head — basis-vs-lag-head
accounting is the open question, not rank discovery.

### Lane C — Positive (Levels 1–2 witness; L3 mixed)

Family-faithful discovery on all four exchange fixtures: f06/f12/f48 exact
(157 B = 95 seed bytes + 1 rule byte + framing), f18 exactly with 12
exception bytes; zero-fallback positions (40/50/0) are family-covered and
verified deterministic. Economics split: f12 +87.3% (C* 1237) and f48
+58.1% (qual family member) win; f06 −24.6% and f18 −55.6% LOSE to the
per-window-lag control (126 B) — the c=1 fixture's rows are
lag-compressible within windows. Dev median negative → no exploratory
claim; c=1's qualification was structurally unavailable (no c=1 qual
fixture — disclosed; T counted 1/2). Identifiability: no witness in 1500
bounded draws; integer variant: bounded-closed at fixture scale (growth);
Laurent obligation met on the declared field domain.

### Lane R — Not met (control parity; detection-efficiency witness only)

R00 instrument gate PASS (integer c_q identity exhaustive q ≤ 64 + φ
bounds). The R20 wire arms are byte-identical in class and cost to the
frozen per-window-lag control (f04: 456 vs 410 = −11.2%; f46: 750 vs 413 = −
81.6%): under the pre-registered no-novelty-from-lag-captured-periods rule
the three declared R classes close at novelty 0 (nested-control
disposition), B = 0/3, verdict Not met — recorded as a MEASURED negative
for the Ramanujan wire claim with the machinery retained as instruments.
Recorded positives that do NOT clear Level 3: R30's known-rule
component-table description of f04 (85 B, +79.3% vs C* — evidence that
DECOMPOSED component tables can beat lag-class controls where discovery
succeeds; blind discovery of that decomposition was NOT achieved — the
deflation census reached sub-period evidence (T20→10 at cov 0.835) but the
compact separable solve belongs to lane M's family per the cross-lane
rule); Ramanujan top-8 rankings recorded per fixture (discovery-order
evidence); R06 discipline held (f25 Thue–Morse: no exact period accepted;
top coverage 0.5). Reference textures: f29/f39/f40 arms recorded; f29's
lag-class win confirmed as CONTROL-captured (+ class), no novelty claimed.

## 4. DP1-07 — comparative priority (frozen 35/25/20/10/10)

Composite (research-priority indicator ONLY; raw component columns in
summary/dp1_priority.csv):

  S 0.9107 > E 0.5083 > A 0.3966 > M 0.3950 > C 0.3625 > R 0.0000

Components (N, B, S, E_eff, T): S (1.0, 1.0, 0.553, 1.0, 1.0);
E (0.5, 0.667, 0.0, 1.0, 0.667); A (0.125, 0.5, 0.42, 1.0, 0.0);
M (0.2, 0.8, 0.0, 1.0, 0.25); C (0.25, 0.5, 0.0, 1.0, 0.5); R (0,0,0,0,0).
Novelty rubric applied mechanically from measured evidence (dev/qual
median-gated anchors); "sophisticated mathematics" alone never scored.
Discovery efficiency (E column) = blind classes × 60 s / discovery wall.

Independent Pareto (description bytes · discovery wall s · peak RSS MB ·
qual-transfer classes): S (95, 0.4, 14.5, 3); C (157, 0.4, 21.2, 1);
M (176, 28.7, 20.4, 1); A (187, 18.6, 19.0, 0); E (—, 23.8, 26.7, 2);
R (—, 35.0, 15.3, 0). S Pareto-dominates M, A and C outright (smaller
best-median wire, faster discovery, more transfer); E trades wire
(absent — census lane) for transfer; R is dominated on every axis by S.

Synthetic vs reference tables (median class saving vs C*): synthetic
S +0.5533, A +0.4205, others 0.0; reference 0.0 for ALL SIX lanes — the
Level-4/natural-image boundary is exactly where every DP1 lane stops
(evidence-preserving statement, not a surprise): constructed-class wins do
not transfer to photographic content at this instrument scale.

## 5. Recommended mathematical research priorities (per DP1-07 + evidence)

1. **Sheaf/compatibility (lane S)** — the only lane with an end-to-end
   frozen-exploratory pass. Priority question for any successor protocol:
   certified-minimal global-section corrections and the H^0/H^1 census on
   natural-content partitions, where S03's censuses show the machinery but
   not yet wins.
2. **Effective operators (lane E)** — real causal firing surfaces on
   scale-organized families against the frozen control. The production-
   relevant question (gains vs production P0 + quantized-table economics)
   requires the instrumented-production route and is EXPLICITLY not
   authorized by DP1.
3. **Arithmetic tensor geometry (lane A)** — determining-relation classes
   win on constructed content; reference content rejects. Continue only as
   a constructed/exactness lane unless generalization work is separately
   authorized.
4. **Matroid/finite-field dependencies (lane M)** — honest rank machinery
   with mixed economics; the basis-vs-lag-head accounting question is the
   interesting successor, not rank discovery itself.
5. **Cluster algebras (lane C)** — new exact family with a qual-member win
   and control dominance elsewhere; keep at literature-plus-witness level.
6. **Ramanujan arithmetic (lane R)** — closed control-parity under DP1's
   rules; the recorded detection-efficiency and R30 component-table
   evidence stand as the only retained artifacts.

## 6. Limits

- Population scale (constructed fixtures ≤ 192², references ≤ 640×400);
  no claims beyond it. Transfer to references: none measured anywhere.
- Lane E's comparator substitution (order-1 causal control ≠ production
  P0) bounds its arithmetic to exploratory status (HP2's installed-codec
  bar and P2AB's 1,000 B pool floor remain the production-relevant gates).
- S correction minimality = necessary-per-cell, not certified globally.
- A's 25% vacuousness cap is a fix implemented mid-execution (disclosed
  above; all A16 arms re-measured after it).
- Two E12 negative-control defect rows (f23/f24) stand recorded as λ-
  overfit indicators (instrument honesty, not discoveries).
- B6 production-wire rows: encode+decode via the committed CLI on all 16
  reference fixtures; the four CLI forms' sizes recorded (vintage v1.17.2
  at commit bc47360).
- GitLab lineage: no remote for it is configured in this clone; the
  GitHub lineage (origin) was push-verified per commit. The record flag
  for the operator: push/verify the mirror from wherever it is configured
  or provide the remote.

## 7. Closure

MNF-DP1 is CLOSED on this evidence. Per the frozen composite: research
priority order S, E, A, M, C, R. No mechanism earns native implementation;
no DP2, XM-3, R4, FC2 or production work is initiated by this closure.
Standing boundaries preserved verbatim: Manifold v1.17.2; production HOLD;
wire compatibility; P3 OFF; LTCB, XM-0/1/2, R0–R3, FC1, P1/P2/P3, HP8-*/BZ16
closures all intact; DEC/harmonic/fold/low-rank closures untouched; the
literature-only frontier ledger remains record-keeping with no lane
authorization. Artifacts: research/dp1/ (harness, lanes, baseline, summary,
evidence CSV/JSON, MANIFEST.md, population.json, .clock.json) — fixtures
regenerable via the committed harness; docs/mnf-dp1-record.md (this file).
