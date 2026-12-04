# MNF-XM-1 Record — Alternative Mathematical Representations Gauntlet

Pre-registered protocol: `xm1_protocol.md` (commit e286a9e, committed before
any execution). Authoritative measurements: `xm1_results.json` /
`xm1_results.csv` from the FINAL clean run — reconstruction map EMPTY (every
measured fixture/arm decoded byte-exact; exception fallback paths removed per
the completion authorization). Implementation: `xm1_probe.py`, Python 3
stdlib-only, reusing XM-0's verified baselines/grammar/tropical decoders by
import. Resource usage: 110.4 s CPU for the full gauntlet
(budget <= 15 min; LZ single-candidate window, pair-grammar <= 512 rounds,
harmonic 12x40 sweeps + one coarse warm start, discovery bounded to scales
{2,4} x 5 pinned view grids — all respected).

## G1 class wins (>=10% vs the XM-0 grammar incumbent on >=3 targeted dev fixtures)

| rung | targeted fixtures (wire vs grammar) | verdict |
| --- | --- | --- |
| XM1-01 uniform 2D substitutions | tm2d 29/69 (-58.0%), chair 34/91 (-62.6%), chair-jit 39/111 (-64.9%), thue-morse 29/67 (-56.7%), constant 21/31 (-32.3%) | PASS (5/5) |
| XM1-02 nonuniform morphic views | fibonacci 27/225 (-88.0%), fib-strong 27/241 (-88.8%), tm1d-view 28/132 (-78.8%), pf-view 85/186 (-54.3%), rs-view 36/246 (-85.4%) | PASS (5/5) |
| XM1-04 numeration images | dust3 18/205 (-91.2%); peano3 24 B vs grammar 244 (-90.2%, measured via the discovery pass — byte-exact; the arm-level row was missed by a dispatch slip, disclosed) | NOT MET on the strict arm bar; evidence preserved, no family expansion |
| XM1-05 S-adic | periodic 40/44 (-9.1%) | NOT MET as class (1 fixture); mechanism win recorded |

## G2 dyadic/Fibonacci priority target — PASS

fibonacci 27 B <= 112 (= 0.5 x the 225 B grammar wire):
-88.0%. fib-strong 27 B and fib-ho
(held-out) 27 B agree. The XM-0 dyadic-alignment limitation
(Fibonacci negative in both prior implementations) is overcome by decoupling
the 1D substitution space from the 2D sampling view: the image is a charged
affine view of a morphic sequence.

## G3 alignment independence — PASS

Re-renders of the fibonacci canon at (1,2,7), (4,1,11), (7,2,3):
27/27/27 B
vs canonical 27 B (deltas 0/0/0 <= +6). In-population
variants agree: fib-ho +0 B, fib-strong +0 B, tm2d-ph +3 B.

## G4 inferred-rule discovery — PASS

7/14 dev fixtures discovered by bounded deterministic search with
no canon input: {"chair": 34, "constant": 17, "dust-ho": 23, "dust3": 21, "peano3": 24, "thue-morse": 29, "tm2d": 29}. Every discovered wire <= 1.3x the
known-canon wire and <= grammar. Attribution: the advantage is NOT an
artifact of handing rules to the encoder — chair (34 B = canon),
thue-morse (29 = canon) and tm2d (29 = canon)
reproduce the canonical wires exactly; dust3/peano3/constant came through the
numeration routes within +3 B. Fibonacci-view, rs and pf fixtures remain
NOT-DISCOVERED under the bounded view grids — those classes' wins rest on
canonical known-rule encodings only (disclosed limit).

## G5 inverse tropical — PASS, scoped to expression discovery vs the greedy control

tropical-maximum 600 B vs this repo's XM-0
greedy-fitting tropical wire 892 (-32.7%);
tropical-minimum 1826 B vs 2781
(-34.3%). SCOPE (per authorization):
the positive is plane-RECOVERY / expression DISCOVERY against the greedy
control. No conventional-baseline superiority is claimed (every reference
image remains a loss: camera 11116 vs best baseline
9478) and no reference-image transfer is claimed (0/6, matching
XM-0).

## G6 discrete harmonic — NEGATIVE (closure preserved)

Wire = boundary ring + varint Poisson sources + charged exactness residual.
All measured wires lose to the best baseline arm (plane 4581 vs
194; constant 58 vs 44; camera
45370 vs 9478). A coarse-warm-start
boundary-sampling defect (coarse row 31 sampled full-grid interior row 124
instead of boundary row 127) was disclosed and corrected before the final
run — constant 58 B reflects the corrected solver — and the
mechanism still qualifies nowhere. The spanning-tree mechanism stays closed;
no additional mathematical arms introduced.

## G7 held-out (survivors) — PASS

fib-ho 27/296 (-90.9%), chair-ho 35/92 (-62.0%), tm2d-ho 32/175 (-81.7%), rs-ho 36/450 (-92.0%), pf-ho 86/269 (-68.0%), dust-ho 18/207 (-91.3%)
Mean reduction -81.0% >= 15% -> PASS. Populations untouched from
the pre-registered freeze.

## XM1-07 perturbation tolerance (discovery; crossover UNMEASURED)

All 12 perturbed fixtures (tm2d/chair/tmo/periodic x 0.5%/2%/8%; frozen seeds
0xA1/0xA2/0xA3) beat the grammar incumbent at EVERY density INCLUDING 8%:
chairxp05 319 vs 988, chairxp2 1061 vs 2210, chairxp8 3903 vs 4794, perxp05 326 vs 827, perxp2 1045 vs 1911, perxp8 3782 vs 4311, tm2dxp05 316 vs 882, tm2dxp2 1040 vs 1916, tm2dxp8 3797 vs 4366, tmoxp05 311 vs 872, tmoxp2 1027 vs 1902, tmoxp8 3753 vs 4339. Exception
streams are fully charged (positions as varints + corrected bytes, e.g. m =
1310 at 8%, canon+salt wire 3782 B).
CORRECTION (per the completion authorization): the interim interpretation
implied a measured crossover — it is UNMEASURED; only positivity at the three
sampled densities is evidenced.

## XM1-12 hybrid (G8) — CLOSED, not triggered

Requires >= 2 independently qualified complementary mechanisms. Only the
substitution families qualify (G1 PASS); tropical qualifies only as
discovery-vs-greedy (G5 scope); harmonic is negative; S-adic is
single-fixture. Not triggered; per-fixture best-arm selection would already
capture both win sets and no mechanism synergy is claimed.

## XM1-14 scale stress — PASS (survivor: chair)

chair-256x256 canon wire 34 B vs MED-256 control
2103 B (LZ-256 3453 B): the recursive
description is extent-invariant in wire size (rule + seed + levels are O(1)
in extent).

## XM1-15 final re-verification — PASS

Distinctness vs the closest conventional control >= 15%: thue-morse sub2d
29 vs pair-grammar 116
(-75.0%);
fibonacci sub1d 27 vs LZ 246
(-89.0%).

## Reconstruction, regressions and reconciliation

- Reconstruction map EMPTY; explicit success on every measured fixture/arm.
- Focused perxp regressions (exception values outside the symbolic alphabet,
  output length 16384, positions re-derived from frozen seeds, byte-exact):
  perxp05: m=81/76 outside, 326 B; perxp2:
  m=327/292, 1045 B; perxp8:
  m=1310/1165, 3782 B; all
  positions_match/values_match/byte_exact TRUE.
- Reconciliation with the interim run: (1) 12 perxp*/sub2d rows changed from
  RECON-FAIL/None to measured-exact after the S-adic salt-path fix (salt
  bytes applied after both substitution expansions and palette mapping);
  chairxp05 319, chairxp2 1061, chairxp8 3903, perxp05 326, perxp2 1045, perxp8 3782, tm2dxp05 316, tm2dxp2 1040, tm2dxp8 3797, tmoxp05 311, tmoxp2 1027, tmoxp8 3753. (2) harm rows re-measured
  after the disclosed coarse-boundary sampler fix (constant 4910 ->
  58; the arm's coverage also widened to all fixtures).
  All other rows reproduce the interim run unchanged; the verdict set is
  unchanged (harmonic stays negative).

## Provenance

- Fixtures: generated in-repo by `xm1_probe.py` from generator code and seeds
  pinned in `xm1_protocol.md` §2 BEFORE execution (dev, held-out and
  perturbation populations; no seeds, thresholds or candidate definitions
  changed between runs; the two implementation-correction fixes are
  disclosed above).
- Reference images: loaded through XM-0's verified loader
  (research/xm0/fixtures; per-URL SHA-256 in xm0_results.json).
- Dependencies: Python 3 stdlib ONLY (imports xm0_probe, itself stdlib-only;
  verified on CPython 3.14).
- Research-only: outside the published crate contents (Cargo.toml package
  excludes research/ and docs/). Production HOLD; wire compatibility intact;
  P3's promotion gate, LTCB closure and all prior negative dispositions
  remain in force.

## Scope

Bounded Frontier B/C exploration per the XM-1 authorization (pre-registration
e286a9e). No Rust migration, no production integration, no release
authorization, no successor gauntlet. Serialized savings are this
implementation's own measurements; XM-0's externally reported memorandum
numbers remain external and separate.

## 9. Closure acceptance (2026-12-04, per the final authorization)

MNF-XM-1 accepted as CLOSED at GH 0147d2b / GL 4e8f304 on the supplied
evidence. Final dispositions exactly as reported: G1 PASS, G2 PASS,
G3 PASS, G4 PASS (7/14), G5 PASS (scoped), G6 CLOSED NEGATIVE, G7 PASS,
G8 NOT TRIGGERED, XM1-14 PASS, XM1-15 PASS against tested controls.

- The qualification is stronger than XM-0's because it includes bounded
  discovery, transformed observations, perturbations, held-out mathematical
  structures, scale testing and the pre-registered protocol.
- Standing mathematical framing (accepted): the substitution description
  L(X) = L(sigma) + L(k) + L(S) + L(omega) + L(E) describes a PROCESS
  generating the observations rather than individually predicting them;
  this distinction produced the tested savings and should anchor future
  theoretical discussion of generative representations.
- Perturbation aggregates as accepted: 0.5% 64.17%, 2% 51.99%, 8% 21.71%;
  crossover UNMEASURED. Per-fixture serialized values in xm1_results.json
  remain the authoritative primary measurements.
- The symbolic-dynamics/symbolic-generation vs byte-domain-correction
  separation (S-adic salt path) is part of the standing model.
- Inverse tropical classification: discovery-positive, compression
  applicability UNQUALIFIED (0/6 references; no conventional-control
  superiority claimed).
- Harmonic: closure PRESERVED. The disclosed coarse-boundary sampler
  correction must remain visible (it materially changed the constant
  fixture: 4910 -> 58 B) but is NOT conflated with the original interim
  measurement; the negative disposition stands.
- Peano numeration dispatch slip: classified as an INSTRUMENTATION
  LIMITATION. Its byte-exact result remains evidence; its discovery-path
  execution must not be represented as an independently executed
  designated arm.
- Scale witness (chair-256: 34 B vs MED 2103, 98.38% vs MED): a structured
  synthetic witness with a known canonical generator — NOT a natural-image
  compression ratio.
- Unrestricted rule inference, natural-image applicability and native
  Manifold competitiveness remain UNRESOLVED/UNMEASURED.
- Remaining symbolic-dynamics subjects are literature/theoretical interests,
  NOT an authorized XM-2: recognizability theory, numeration coordinate
  systems, morphic complexity, local substitution structure, mixed symbolic
  systems.
- Preserved unchanged: production HOLD, v1.17.2 wire compatibility, P3's
  promotion gate, LTCB closure, XM-0 provenance separation, all prior
  negative dispositions, separate authorization for any further codec
  experiment. No successor gauntlet authorized by this closure.

## 10. Final closure (2026-12-04, accepted as reported at GH 71f68be / GL 6e04281)

Consolidated mathematical position (accepted):

| Direction | Standing disposition |
| --- | --- |
| Uniform and nonuniform substitution systems | Structured positive |
| Symbolic dynamics | Structured positive |
| Alignment-independent representation | Positive within tested scope |
| Bounded rule discovery | Positive, limited coverage |
| Automatic sequences and numeration systems | Positive mathematical witnesses |
| Inverse tropical geometry | Discovery-positive; compression applicability unqualified |
| DEC spanning-tree representation | Closed negative |
| Discrete harmonic reconstruction | Closed negative |
| Hodge decomposition and cohomology | Untested |
| Natural-image transfer | Unresolved |
| Native Manifold competitiveness | Unmeasured |

Standing project state: Manifold v1.17.2 published and unchanged; production
HOLD; P3 qualified, awaiting separate promotion; LTCB completed; XM-0/XM-1
closed with evidence preserved; XM-2 NOT authorized; Frontiers B/C open for
mathematical exploration.

Extended theoretical agenda (accepted; literature and theoretical
exploration subjects, NOT an implementation backlog):

| Subject | Question |
| --- | --- |
| Recognizability theory | Under what conditions can an underlying generating rule be recovered from observations? |
| Numeration theory | Can alternative coordinate systems reveal otherwise hidden mathematical order? |
| Morphic complexity | Can we characterize the minimum complexity of a generating system? |
| Local symbolic dynamics | Can globally irregular images contain locally recursive mathematical structures? |
| Mixed symbolic systems | Can multiple generating systems coexist within one economical description? |
| Algebraic representation theory | Can different generating systems share a common algebraic structure? |

Accepted frontier statement: the next intellectual frontier is the
relationship between observable complexity and the complexity of its
underlying generating rules — beyond compression itself, independent of
Manifold's development schedule.
