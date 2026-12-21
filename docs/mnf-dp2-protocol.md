# MNF-DP2 — Sheaf Compatibility and Matroid Independence: pre-registered protocol

Status: PRE-REGISTERED before any execution — RETURN-ONLY. This commit
returns the protocol, the DP2-00 distinctness audit
(docs/mnf-dp2-distinctness.md), the frozen population design
(docs/mnf-dp2-population.md) and unexecuted reproducible probes under
research/dp2/ plus a SHA-256 MANIFEST of the preparation package. No
fixtures materialize, no clock starts, no measurement runs until the
operator separately authorizes the gauntlet. DP2 is an isolated
mathematical research investigation; NO production implementation, release
candidate, wire tag or automatic successor follows from any outcome.

## 1. Mission and the new hypothesis

Investigate whether exact compatibility constraints across OVERLAPPING
local representations permit fewer independent variables to be explicitly
encoded, and whether the reduction survives complete serialized accounting
on natural images.

The new hypothesis is NOT DP1's, restated. DP1-S asked whether
compatibility eliminates shared cells inside one partition (measured,
exploratory). DP2 asks about the JOINT independence structure of
constraint systems: which equations are redundant only jointly (rank
structure invisible to any single-section view), which glue constraints
are inconsistent (cohomology-flavored corrections acting on the constraint
system itself via syndrome coordinates rather than on cells), and how
correction economics interact with that rank structure. Concretely:
candidate systems are explicitly defined finite-field systems Hx = b, and
every claimed mechanism must be an exact statement about rank, redundancy,
inconsistency or determining sets of the declared system — evaluated under
the meter, never as elegance.

Accounting frame (operator's acceptance frame, adopted verbatim):
L(X) = L(P) + L(R) + L(S) + L(E) — partition structure, restriction and
compatibility rules, sufficient reconstruction information, corrections
required for exact reconstruction. Every arm bills exactly these four
sections.

## 2. Standing constraints (preserved verbatim)

v1.17.2; production HOLD; wire compatibility; P3 OFF; DP1, FC1, XM, LTCB,
HP8 and R0–R3 dispositions preserved; previously measured negative
mechanisms not reopened (DEC spanning-tree, discrete harmonic
reconstruction, dimensional folding, learned/low-rank synthesis,
substitution/numeration closures, BZ16, and DP1's own control-parity
closures); no production Rust changes; no new wire tags. Pre-registration
freezes candidate definitions, controls, populations, thresholds and
budgets before measurement.

## 3. DP2-00 — distinctness audit (the entry license)

The DP2-00 audit (docs/mnf-dp2-distinctness.md) was compiled from the
actual DP1 artifacts: docs/mnf-dp1-protocol.md (§8 lanes), docs/mnf-dp1-
record.md (verdicts, priorities, limits), the ledger acceptance entry
(commit 0e2f5a4), evidence/dp1_class_econ.csv and
summary/dp1_verdicts.json. Verdict vocabulary DISTINCT / OVERLAP / REOPEN /
UNRESOLVED; only DISTINCT (or control-bearing OVERLAP discharging the
nested-control obligation) advances. Specifically:

- DP2-01/02 (system-level rank census, certified determining sets) are
  OVERLAP with DP1-M's elimination machinery → they run
  control-bearing: their claimed contribution must exceed DP1-M's
  measured basis machinery on the same fixtures, else no novelty.
- DP2-03 (overlapping-section compatibility) is DISTINCT-pending: DP1-S
  used abutting tiles with identity/affine restriction maps; no lineage
  measurement covers joint-system rank over multi-cell overlaps or the
  A/B/C/D arm structure. The DP1-S machinery runs as control arm D.
- DP2-04 (redundancy → rank-reduced representation) is OVERLAP
  (DP1-M rank certificates) → control-bearing.
- DP2-05 (syndrome/correction economics) is DISTINCT: no lineage
  measurement codes corrections as constraint-system syndromes; DP1-S
  per-cell corrections and XM-1 canon+exceptions are the controls.
- DP2-06 (blind structural discovery) is DISTINCT-pending with the DP1-S
  discovery rows as the nested control.
- DP2-07 (multiscale compatibility) is DISTINCT-pending; dimensional
  folding / low-rank synthesis / substitution exclusions restated — a
  multiscale row is a linear constraint coupling scales (exact GF(256)
  arithmetic), never a reordering or approximate synthesis.
- DP2-08 (cross-channel exact relations) is OVERLAP with DP1-A/M03
  (exact cross-channel determining relations measured) → control-bearing;
  HP1-C's measured-zero PROBABILITY interactions do not bar exact
  reconstruction relations (already the DP1-A reading), and GF(256),
  integer and mod-256 channel arithmetic are kept distinct.
- DP2-09/10/11 are instrument/governance rungs (no mechanism claim).

Reject-before-execution: any candidate whose win reduces to the measured
DP1-S mechanism without new joint-rank/overlap content, or to DP1-A/M03
relations without GF(256)-distinct or joint-system content, is rejected at
the audit (overlapping candidates are rejected BEFORE execution).

## 4. Frozen experimental constants

- Fields: GF(256) = GF(2)[x]/(x^8 + x^4 + x^3 + x^2 + 1) (0x11B, DP1 §4);
  integer and mod-256 arithmetic kept distinct; real-valued rank banned.
- Keystreams, PNG parsing, framing meter, PNG/RF plane conventions and the
  persisted-clock pattern are INHERITED from the committed
  research/dp1/dp1_harness.py by import — DP2 does not duplicate them.
- Research-wire framing: L_total = 32 (header) + zlib-9(H descriptor) +
  zlib-9(independent coordinates b-side residual) + zlib-9(correction/
  syndrome stream); varint parameters; per-arm decode assertion; meter
  asserted inside every arm.
- Baselines: B0–B7 battery inherited semantics (B1 zlib-9 raw; B2/B3/B4
  predictors; B7 lag, lagw, dedup, qtree-lite, genfunc, LZ) plus
  **B8 = production incumbent CLI wires** (committed v1.17.2 CLI, four
  forms) wherever the fixture is a PNG; C*(f) = min applicable arms.
- Budgets (frozen now; child deadline 120 s/arm; ONE persisted clock,
  global 3 h): materialization ≤ 15 min; shared baselines ≤ 25 min;
  rung budgets: DP2-01+02 ≤ 30 min, DP2-03+04 ≤ 30 min, DP2-05 ≤ 20 min,
  DP2-06 ≤ 30 min, DP2-07 ≤ 20 min, DP2-08 ≤ 15 min, DP2-09 ≤ 30 min
  (incl. B8 rows); summary/MANIFEST within the global cap. Overruns
  censor verbatim; no budget-clock silence.

## 5. Rung definitions (each: object, measurement, controls, stop condition)

### DP2-01 — Constraint-rank census

Object: explicit systems Hx = b over GF(256): H declared sparse (rows of
(cell-index, coefficient) pairs), b declared. For every system measure:
variables n; equations m; exact matrix rank r (GF(256) elimination);
nullity n − r; redundant equations m − r (rows whose rank contribution is
zero, counted by incremental elimination order frozen lexicographic);
inconsistent equations (rank([H|b]) − r, augmented-column test);
constraint description cost = varint coefficient/index serialization.
Separate theoretical degrees of freedom (nullity) from achievable
savings (metered). Controls: known-rank synthetic positives (population
group A, ranks declared by construction and VERIFIED by the census itself)
and random negative controls (group B: random H,b — census must report
full rank and (typically) inconsistency honestly). Stop condition: a
census that disagrees with a declared verified rank = instrument defect
(fix-once rule; second failure closes the rung INSTRUMENTATION-LIMITED).

### DP2-02 — Certified determining sets

Exact GF(256) elimination identifies pivot (determined) and free
(independent) coordinates; the free coordinates are the independent
variables transmitted. Required per fixture: exact reconstruction
(sha256); a rank certificate (pivot list + row-space basis, serialized and
hashed); independent verification — a separate decode path recomputes
H·x = b from the TRANSMITTED descriptor and asserts equality (the arm
never grades its own homework); complete descriptor accounting (P/R/S
sections). Minimality claims apply ONLY within the declared fixed
constraint system ("minimum description for THIS system"); no global-
minimal-description claims anywhere in DP2. Distinctness: control-bearing
vs DP1-M (the contribution claimed is the system-level accounting, not the
elimination itself).

### DP2-03 — Sheaf compatibility over overlapping sections

Populated by group-A systems with multi-cell overlaps (AS-3 class) and
their negatives. Arms, all reconstructing the SAME fixture via the SAME
global equation set regardless of serialization:
A. independent local descriptions (every section encodes its own basis;
   overlap cells duplicated across sections);
B. local descriptions + compatibility constraints (overlap rows in H);
C. the equivalent directly serialized global system (one global Hx = b,
   identical rows, different descriptor layout);
D. strongest previously measured DP1-S control (the committed DP1 lane_s
   partition/restriction/correction arm re-run on the same fixtures).
Measured: whether combining local constraints introduces additional
independent relations (the joint-rank dividend: rank(B-system) vs the
union of section-local ranks), descriptor costs of B vs C ( locality of
description vs global layout at identical algebra), and wall time. Any
advantage attributed to sheaf structure must come from discovery, descrip-
tor cost or computational efficiency — algebraically identical
reconstruction is the premise, not the claim.

### DP2-04 — Constraint redundancy and basis selection

Determine which restrictions contribute new independent constraints.
Arms: full-H serialization vs rank-reduced representation (independent
rows only) vs deterministic canonical-order basis selection vs
description-cost-aware greedy selection (choose rows minimizing descriptor
bytes per rank gained, frozen tie-breaks). Charge coefficients, indices,
selection metadata and reconstruction instructions. Do not substitute rank
reduction for serialized-length reduction (meter decides; rank reduction
that grows the wire is a recorded negative). Control: DP1-M basis rows.

### DP2-05 — Correction economics

Extend to Hx = b + e on group-C fixtures at pre-registered perturbation
densities 0%, 0.5%, 2%, 8%, 20% (keystream cell-perturbations, positions
via the frozen KPOS rule). Two correction codings measured:
(a) DP1-S-style per-cell exception stream (position + byte), and
(b) syndrome coordinates: the decoder-side system Hx = b' with
    b' = b + H·e; transmit only s = P·(H·e) (projection onto the
    row-space basis, ≤ r GF(256) symbols) and reconstruct x exactly.
Measure per density: correction entropy (bits/cell of e and of s),
correction wire bytes, constraint descriptor bytes, independent-variable
bytes, total serialized bytes — all under the meter with decode
assertions. Deliverable: the measured crossover point — the smallest
density where correction coding eliminates the structural advantage of
the constrained description (arm B+corrections ≥ arm A), per system class.

### DP2-06 — Blind structural discovery

Discover candidate partitions and compatibility conditions from source
bytes alone: partition candidates {tiles 16, 24, 32, 8×8 window grids
with overlap ∈ {1, 2}}, compatibility families (identity on shared cells;
affine a ∈ {1, 2, 3, 255} with blind difference-mode estimation; GF(256)
row-affine forms), search ≤ 5,000 candidate evaluations per fixture
(lexicographic order, sample-then-exhaust). No generator identities,
canonical partitions, target parameters or held-out labelsreach the
discovery code (byte-only interface, harness-enforced as in DP1);
qualification-role fixtures excluded from development. Blind reports are
separate columns; known-rule rows never mix in.

### DP2-07 — Multiscale compatibility

Frozen scale pairs {2, 4}: constraint rows couple coarse and fine
representations exactly — coarse cell = sum of its 2^k × 2^k fine block
mod 256 (a linear GF(256) statement; no reordering, no approximate
synthesis, no substitution). Measure: joint rank with and without scale-
coupling rows; whether coarse constraints render fine coordinates
determined at positive net after charging all scale descriptors,
reconstruction rules and residuals. Crossover vs single-scale systems.
Reject-on-contact: any result whose mechanism is a fold, a low-rank
synthesis or a substitution is recorded as REOPEN and the arm closes.

### DP2-08 — Cross-channel compatibility

Exact cross-channel determining relations with the three arithmetics
DECLARED AND SEPARATE: GF(256) rows (a·c_R + t forms, a ∈ GF(256)*),
integer-verified rows (relations valid over Z, not just mod 256), mod-256
rows. Controls: DP1-A/M03 channel-relation census rows (already measured:
constant-offset relations on constructed + constant-color reference
content) and B5. Measured-zero probability interactions (HP1-C) are
neither evidence for nor against exact reconstruction relations; the
record states this explicitly.

### DP2-09 — Natural-image applicability

Discovery-first census over (i) the existing repository populations (all
DP1 fixtures + reference PNGs, census-only) and (ii) the separately frozen,
PREVIOUSLY UNUSED qualification population (population doc group E — eight
deterministic natural-class synthesizers: document-like, graphic-like,
screenshot-like, photo-like multiscale, gradient+edge, noise, texture,
hybrid; digests frozen at DP2-00 and excluded from all development).
Measured per fixture/class: candidate discovery frequency; independent
constraints discovered; complete model+correction cost; incremental
savings vs the strongest matched controls AND the real production Manifold
wires (B8 CLI rows on PNG-bearing fixtures). If no natural-content class
presents an economically meaningful firing surface, the track CLOSES
without native implementation — recorded as Measured negative / Not met,
kept distinct from instrument limits.

### DP2-10 — Computational economics

Per rung record: encoder/decoder wall, peak RSS, constraint-discovery
cost, elimination/reconstruction arithmetic counts, scaling with image
size and constraint density (frozen size ladder 96², 192², 384² synthetic
row for the census rungs). Sparse vs dense representations compared ONLY
where the measured systems justify both (declare per arm; do not assume
elegance implies efficiency).

### DP2-11 — Qualification and closure

DP1's frozen qualification requirements preserved (operator directive):
100% byte-exact reconstruction; complete serialized accounting; zero
accepted false discoveries on the frozen negative controls; ≥ 5% median
class savings; ≥ 1,000 bytes AGGREGATE class savings; DP1's Level-4
threshold (≥ 15% qual median) and blind qualification reproduction.
Synthetic and natural populations reported SEPARATELY. Separate ledgers:
mathematical validity / structural discovery / practical compression
applicability / native implementation eligibility. Vocabulary: Measured
negative, Instrumentation-limited, Not met, Unresolved, Censored, Not
triggered — kept distinct everywhere; censored ≠ zero-cost success.

## 6. Population (frozen; detail in docs/mnf-dp2-population.md)

23 new fixtures (6 known-rank system positives AS-1..AS-6 with declared
H,b; 4 negative controls AN-1..4 incl. random-H; 5 perturbation-series
fixtures PT-0/0.5/2/8/20 on AS-2; 8 previously-unused natural-class
qualification fixtures NQ-1..8) + census-only reuse of DP1's 48 fixtures
(regenerable via the committed DP1 harness; digests inherited by
population.json). Concealment: discovery code receives bytes + neutral
ids only; qualification digests freeze at DP2-00 and stay out of all
development.

## 7. Measurements (per fixture × arm)

Variables n; equations m; rank r; nullity; redundant/inconsistent counts;
descriptor bytes (P/R/S/E sections); independent-variable bytes; syndrome
or correction bytes; total serialized bytes; discovery success/failure and
candidate-search counts; encode/decode wall; discovery wall; peak RSS;
sha256 reconstruction proof; incremental savings vs C*(f) and vs B8
production wires on PNG fixtures; crossover densities (DP2-05). The cost
of DISCOVERY is measured (search counts + failed-search wall), never just
the successful generator's evaluation cost.

## 8. Artifact layout and deliverables

  research/dp2/
    dp2_probes.py       the probe module (pre-registered, unexecuted)
    manifest.py         SHA-256 manifest builder (pre-registration manifest)
    MANIFEST.md         generated at preparation (and regenerated at close)
    population.json     fixture digests — written at DP2-00 on execution
    .clock.json         persisted execution clock — starts on execution
    evidence/, summary/ — populated on execution
  docs/mnf-dp2-protocol.md (this file)
  docs/mnf-dp2-distinctness.md
  docs/mnf-dp2-population.md
  docs/mnf-dp2-record.md — only after authorized execution

The preparation MANIFEST covers docs + probes ONLY (no fixtures, no
clock, no evidence) — its fixture/evidence entries appear in the
post-execution manifest. Deliverable→section map: audit §3, census §5-
DP2-01, determining sets §5-DP2-02, sheaf arms §5-DP2-03, redundancy
§5-DP2-04, corrections §5-DP2-05, blind discovery §5-DP2-06, multiscale
§5-DP2-07, cross-channel §5-DP2-08, natural census §5-DP2-09, compute
§5-DP2-10, qualification §5-DP2-11, population §6, thresholds/budgets
§4–§5, artifact layout §8.

## 8a. Review amendments DP2-R1..R4 (incorporated before execution)

**DP2-R1 — three evidence tiers, natural qualification status.**
(1) constructed mathematical controls (AS/AN/PT); (2) synthetic natural-
like qualification fixtures (NQ — controls for constructed-class transfer
ONLY); (3) genuine natural-image qualification. Repository audit (performed
pre-execution against every population manifest): every natural image in
the repository is already used — heldout-photos (s31) and photos (s9)
appear in research/manifests/corpus.lock and screening.lock,
heldout/blocks_192x128.png in research/fc1/population.json,
heldout/plaid_192.png in prior program benchmark records, and the
.gradle/screenshot .jpg twins are lossy derivatives of populated content.
**Natural-image qualification is therefore reported UNAVAILABLE** in DP2;
the DP2-09 census runs discovery-only over the used populations as
development/census evidence, never as qualification, and synthetic NQ
fixtures never substitute for the unavailable tier (operator directive,
binding).

**DP2-R2 — joint-rank attribution without double counting.**
For arms combining systems over the same variable universe, report per
arm: rank(H1); rank(H2); rank([H1;H2]); the incremental independent
constraints Δr = rank([H1;H2]) − rank(H1); cross-section redundant rows
(attributed to the FIRST system that introduces them); overlap-
identification constraints (rows coupling sections) as a separate count
with their own descriptor cost; and the cost of describing the section
relationships. Premise asserted in every A/B comparison: compatibility
creates no new information — its claimed compression value must come from
economical discovery, description or reconstruction of EXISTING
dependencies.

**DP2-R3 — independent correction/determining-set economics.**
Correction-bearing arms reconstruct from (reduced rows + syndrome updates
+ free coordinates) and verify against the ORIGINAL rows (the probe's
`reconstruct` rechecks H·x = b from the transmitted originals); each arm
classifies its b-side rows explicitly as exact-system or correction-
bearing, and every correction-bearing reconstruction is charged. Per-arm
meter: L_net = L_constraints + L_free + L_corrections + L_metadata.
The inconsistent-system control AN-4 is a HARD REJECTION for every
exact-system arm: the arm must detect the inconsistency and emit NO wire
(an emitted wire on AN-4 is an instrument defect, not a discovery).

**DP2-R4 — production comparability and scale limits.**
B8 production rows always operate on byte-identical content, dimensions
and channels: the same PNG for PNG-bearing census fixtures, and same-
content PNG twins materialized from the constructed fixture planes for
the AS/PT/NQ classes. Every small-scale result carries the SCALE-LIMITED
tag (constructed 48×48; NQ 208×208) until separately verified at larger
dimensions — and because DP2's frozen population contains no larger-
dimension verification ladder, ALL DP2 scale results are recorded as
scale-limited in the final record.

## 9. Authorization state

Preparation and pre-registration ONLY. The gauntlet runs only on the
operator's separate execution authorization; on authorization the clock
starts at DP2-00 (population materialization) and every rung above
executes under its frozen budget with DP1's deadline enforcement and
complete-accounting discipline. No automatic successor (no DP3), no native
implementation, no wire-format change, no release authorization follows
from DP2 under any outcome.
