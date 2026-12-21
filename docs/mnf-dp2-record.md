# MNF-DP2 — Sheaf Compatibility and Matroid Independence: record (EXECUTED AND CLOSED)

Governing documents: docs/mnf-dp2-protocol.md (rungs DP2-01…11), docs/mnf-
dp2-distinctness.md (DP2-00 entry license), docs/mnf-dp2-population.md
(frozen fixtures, amended pre-execution and disclosed). Pre-registration
commits: e44e576 (amended pre-registration incl. R1–R4), 62baf24
(pre-execution amendments: AS-3 window-local formalization; AN full-rank/
deficient constructions), 423fc44 (arithmetic-domain correction). Execution
under the operator's Completion Directive; final sweep 119 evidence rows,
zero defects. Instrument: research/dp2/dp2_probes.py + dp2_run.py; fixture
digests research/dp2/population.json; per-arm evidence
research/dp2/evidence/raw/d2_*.json; summary research/dp2/summary/.

## 0. Standing boundaries — preserved

Research-only Python battery; NO src/ changes; production HOLD (v1.17.2,
wire parity, P3 OFF); DP1/FC1/XM/LTCB/HP8/R0–R3 closures intact; no
previously measured negative reopened; no DP3, no native implementation, no
wire change, no release authorization. Budgets: 120 s/arm child deadline;
ONE persisted clock (research/dp2/.clock.json); frozen thresholds unmodified.

## 1. Budget and clock accounting

The DP2 clock was restarted once (DP2-00 re-materialization after the
arithmetic-domain correction) and the raw persisted elapsed at the final
sweep was ~4,020 s — inside the 3-hour global cap. Disclosed clock
imperfection (FC1 precedent): the raw persisted timeline spans several
launcher attempts across session interruptions, so phase-wall fields are
polluted by wall-clock gaps; the enforcement accounting uses per-arm walls
and the final battery's contiguous run (rungs ~27 min; repair re-runs
additionally measured). No arm hit the 120 s child deadline; no censored
arms in the final battery.

## 2. Thresholds and gates — quoted, then dispositioned

Frozen (per DP2-11, DP1's thresholds unchanged): 100% byte-exact
reconstruction; complete serialized accounting; zero accepted false
discoveries on frozen negative controls; ≥ 5% median class savings;
≥ 1,000 bytes aggregate class savings; Level-4 ≥ 15% and blind
qualification reproduction; synthetic and natural populations separate;
separate ledgers for mathematical validity / structural discovery /
practical applicability / native eligibility.

Disposition: G2 byte-exactness — every measured wire/reconstruction arm
asserted in-arm (sha256 equality or original-row evaluation), 119/119 rows
final-sweep clean. G3 meter — every wire arm carries the 32-byte framing +
zlib-9 sections with sections_ok recorded. G4 blind — byte-only interface,
planned-within-arm sample screens disclosed in-arm. G7 — ZERO accepted
false discoveries on AN-1..4 plus all shuffled/noise negatives; AN-4's
inconsistency detected and NO wire emitted (hard rejection honored, R3).
G5 — **the qualification tier is NOT CLAIMED by any lane**: constructed
48×48 class pools are far below the 1,000-byte aggregate floor (largest
class deltas are tens–hundreds of bytes); scale-limited everywhere; the
natural-image qualification tier is UNAVAILABLE (R1). G6 — qualification
fixtures (NQ) never entered development; discovery rungs ran on dev
fixtures and NQ only through the byte-only interface. G8 — complete
computational accounting per arm (wall/rss in every evidence row). G9 —
seeds literal + digests + post-execution MANIFEST. G10 — research
isolation (battery wrote only research/dp2/ + docs/).

## 3. Instrument-fix sequence (disclosed verbatim)

Pre-execution amendments (committed before materialization): AS-3
reformulated from vacuous pixel-equality rows to the window-local copy-tie
tie forest (3,844 window-cell variables, 1,540 ties, nullity 2,304); AN-1..3
re-constructed full-rank-by-construction (diagonal anchors); AN-4 made
explicitly rank-deficient (a full-rank H with random b is vacuously
consistent — the honest inconsistency control); AS-1/AS-2 anchor betas
expressed as per-row XOR deltas of the frozen cmap; AS-4 content switched to
x(i,j) = x(i−1,j) ⊕ d_i. Population selftest validated all declared
ranks/nullities before freezing (AS-1 2,298/6; AS-2 2,303/1; AS-3
1,540/2,304; AS-4 2,256/48; AS-5 1,128/1,176; AS-6 2,209/95 — and the
disclosed finding that DP1's separable 19-dof family is a proper SUBSPACE
of the 95-dof 2×2-additive solution set).

Execution-time instrument fixes, each with affected arms invalidated and
re-measured (fix-once): the harness clock/evidence paths repointed to DP2
(the inherited constants wrote into DP1's closed artifact tree; DP1's
committed .clock.json restored from git); the ARITHMETIC-DOMAIN correction
(the drafted integer mod-256 +/- joins with GF(256) products broke every
reconstruction — the whole evaluation path (census reduction, full_reduce,
substitution, syndrome verification, all builder rows) made GF-consistent
(XOR field sums; (+1,+1) equality rows; per-row XOR-delta betas; AS-4 XOR
content) — declared ranks/nullities unchanged since row supports are
identical, and DP2-00 re-materialized with a fresh clock; AS-4's fixture
bytes changed under the correction); evidence-dir leak (harness write_ev
binds its own module constant — repointed); the banded AN construction's
edge-row fallback drew BELOW-anchor columns (breaking descending
substitution) — fallback constrained to FUTURE columns only, and the
last row carries a unit anchor; full_reduce's backward pass corrupts betas
on the banded AN class — RETAINED AS AN INSTRUMENTATION DEFECT (not a
mathematical negative); the AN determining-set arms use descending
substitution over the transmitted original rows with the five independent
assertions of the completion directive (echelon structure; rank and
consistency preservation; exact satisfaction of originals; byte-identical
reconstruction; deterministic pivot selection across two census passes);
AS-2's H1/H2 discriminator fixed (the band test had to use the anchor
column only — the Δr = 5-vs-0 discrepancy was this bug); AS-3 rank
attribution armed with the independent geometry recount; PT-8/PT-20
diagnostic fields fixed (`perturbed_cells` iterated element values instead
of positions; entropy capped at log2(256)) — candidate wires unchanged.

## 4. Per-rung results (final battery)

**DP2-01 census** — declared ranks reproduced on all six constructed
systems (selftest + in-battery census agree); AN-1..3: full rank 2,304,
zero redundancy, zero dividend; AN-4: rank-deficient by construction and
the inconsistency REPORTED (hard rejection honored; no wire). Scale note:
generic exact elimination runs at the frozen 48×48 scale; 2,304-variable
full-reduce remains feasible; the DP1-inherited 48 fixtures are
census/development rows only (R1).

**DP2-02 certified determining sets** — exact, certificate-bearing,
independently verified determining sets on all six systems (nullities 6,
1, 2,304, 48, 1,176, 95) with in-arm assertions; AN-1..3 reconstructed
byte-identically under the directive's five assertions; AN-4 rejected.
Economics (research wire vs C*): the determining-set wire LOSES
everywhere on these fixtures (e.g. AS-1 9,678 vs 37; AS-3 12,104 vs
2,315) — the row descriptors dominate at this scale. Positive at Levels
1–2 (mathematical validity + structural discovery); NOT positive at Level
3 within the declared systems. Minimality claims scoped to the declared
fixed system.

**DP2-03 sheaf compatibility (A/B/C/D + R2 attribution)** — AS-3
(window-local): 3,844 window-cell variables, 1,540 tie rows; the
independent geometry recount equals the declared tie count (forest ✓);
rank 1,540 = duplicated-cell population; nullity 2,304 = unique positions;
every independent constraint is an overlap-identification row (attribution
recorded per R2). Economics: independent per-window serialization L_A =
3,201 vs compatibility-serialized L_B = 8,349 and direct-global L_C =
8,349 — **compatibility costs MORE than duplication at this scale (+161%)**
(the tie description exceeds the duplicated bytes it saves); arm D
(DP1-S machinery) not-triggered on window content — no DP1-S relabeling.
AS-2 (tile map): H1 = AS-1 subset (rank 2,298), H2 = the 240 vertical band
anchors; joint rank 2,303; **Δr = 5** incremental independent constraints,
235 cross-section redundant rows (attribution to the first system
introducing them per R2 — the earlier 5-vs-0 discrepancy was the
discriminator bug, reconciled); L_B = 9,622 vs L_C = 15,350; arm D finds
the tile-constant structure at 93 B (its result — recorded as the
comparison, not as sheaf novelty). Reconstruction identical across B/C (and
A where defined) — algebraic equivalence asserted byte-exact.

**DP2-04 redundancy and basis selection** — full vs rank-reduced vs
canonical vs cost-aware greedy, all exact: AS-1 13,940/9,672/6,146/6,179;
AS-2 15,258/9,621/6,187/6,212; AS-4 7,765/14,213/7,765/8,782; AS-5
4,212/6,766/4,212/4,212; AS-6 9,698/11,757/9,698/9,698. The AS-1 case
shows a 55.9% canonical-vs-full constraint-representation reduction —
**a serialization result about the CONSTRAINT representation, not a
saving against the matched content controls** (C* = 37 B). AS-4/AS-5/AS-6
show canonical = full (the anchors dominate) and rank-reduction LOSING.
Rank reduction ≠ wire reduction — metered, recorded.

**DP2-05 syndrome correction economics** — exact syndrome reconstruction
at every density (0/0.5/2/8/20% → 0/11/46/184/460 perturbed cells; PT-00
zero-correction control clean). Crossover interpretation (post-diagnostic-
repair): on this system class (full-reduceable, cell-local perturbations)
the syndrome support EQUALS the perturbation support (each perturbed cell
is exactly one reduced-row pivot), so the syndrome stream ≈ the per-cell
exception stream at every density (L_synd = L_cell measured at all five
densities; both arms carry the same 9.6–11.0 kB system descriptor). The
structural-advantage crossover the rung sought (corrections eliminating
the constrained description's advantage) is therefore an H1-vs-
independentserialization question ALREADY answered negative at these
sizes: the constrained arm starts ~9.6 kB underwater. Syndrome coding
shows no measured advantage on the tested classes; its promised sparsity
did not materialize. Recorded as Measured negative for the tested regime,
instrumentation-limited for sparser/heavier-overlap regimes not tested.

**DP2-06 blind structural discovery** — byte-only, screened families:
tile-constant T = 4/8 discovered blind on AS-1/AS-2 (desc digests
recorded), window-overlap discovered on AS-6, GF(256) affine-dx discovered
on NQ-3/NQ-5 (and NQ-2); zero accepted discoveries on AN-1..4 (G7 clean);
DP1-reference census rows: no false discoveries. Discovery frequency and
cost recorded per fixture; blind columns separate from known-rule rows.

**DP2-07 multiscale compatibility** — exact GF(256) scale-coupling rows
conditioned on transmitted coarse values: Δr on the fine space = 0 for
both AS-2 and AS-6 (the coarse rows determine the derived coarse plane,
not fine coordinates); net multiscale bytes = 0 (AS-2/AS-6) and the NQ-4
coarse-only accounting row is strongly negative (−26,607 B against raw
zlib of the fine plane — transmitting a derived coarse plane buys
nothing). **Approximately zero net benefit; no fold/synthesis content**
(REOPEN tripwire never fired).

**DP2-08 cross-channel compatibility** — GF(256) channel-relation scans
on NQ-2/NQ-5 with the DP1-A/M03 controls: zero relations found at the
coverage cap on the tested fixtures (flat-palette and synthetic-ramp
content carries no GF affine channel law with ≥ 95% coverage beyond the
identity rows DP1-A already measured). No findings on the tested
fixtures; nothing reopened.

**DP2-09 natural-image applicability** — R1 disposition: natural-image
qualification UNAVAILABLE (the repository audit: every natural image is
in a prior population manifest or a lossy derivative of one — recorded in
the population doc §7). The census ran discovery-only over the used DP1
populations as development evidence. B8 production rows: byte-identical
content/dimensions/channels (R4), v1.17.2 CLI, all 19 PNG-bearing fixtures
round-trip byte-exact (e.g. AS-1 76 B at mnf8-max vs C* 37 — the
production wire is stronger than the research C* everywhere it applies).
No natural-content class presented an economically meaningful firing
surface; per the protocol the track would close without native
implementation — with the qualification tier formally UNAVAILABLE rather
than failed.

**DP2-10 computational economics** — per-arm wall/rss recorded in every
evidence row; elimination cost dominates the census rungs; discovery
costs recorded via candidate counts + walls (sample screens disclosed);
smaller is faster throughout; no elegance-implies-efficiency claims.

**DP2-11 qualification and closure** — evaluation against the unmodified
DP1 thresholds: NO mechanism meets the qualification tier (median ≥ 5%
class savings: not met on any natural wire comparison; ≥ 1,000 B
aggregate pool: not approached; Level-4 ≥ 15% + blind qual reproduction:
only the constructed-class rows pass Level-2/4-style reproduction on NQ
synthetic controls, which R1 forbids from counting as natural transfer).
The three ledgers stay separate: (i) mathematical validity — ESTABLISHED
on the tested domains; (ii) structural discovery — ESTABLISHED for
constructed families (blind, byte-only); (iii) practical compression
applicability — NOT ESTABLISHED (every exact-math wire loses to C* and
B8 on these fixtures; compatibility/redirection mechanisms cost more than
they save at this scale); (iv) native implementation eligibility — NOT
EARNED.

## 5. Final verdicts

- DP2-01 Constraint-rank census: **instrument layer — Positive (measured,
  zero-defect; declared ranks reproduced; AN-4 hard rejection honored).**
- DP2-02 Certified determining sets: **Positive (Levels 1–2, within
  declared systems; Level 3 not met — descriptors dominate).**
- DP2-03 Sheaf compatibility: **Mixed/Measured negative at this scale** —
  exact gluing + rank attribution established (Δr 1,540 on AS-3, 5 on
  AS-2) but compatibility DELIVERS NO SERIALIZED ADVANTAGE (AS-3: +161%
  cost vs independent locals; AS-2: arm D at 93 B dominates); the
  sheaf-specific claim fails the meter within the tested regime.
- DP2-04 Redundancy/basis selection: **Positive serialized economics
  within the constraint representation** (AS-1 canonical-vs-full −55.9%)
  — explicitly NOT a saving against matched content controls.
- DP2-05 Correction economics: **Measured negative for the tested regime**
  (syndrome ≈ per-cell; both underwater vs independent serialization);
  instrumentation-limited beyond it.
- DP2-06 Blind discovery: **Positive on constructed families; zero false
  discoveries (G7).**
- DP2-07 Multiscale: **Measured negative (≈ zero net; no fold/synthesis).**
- DP2-08 Cross-channel: **Not triggered on tested fixtures** (no relations
  beyond DP1-A's measured object).
- DP2-09 Natural applicability: **Qualification UNAVAILABLE (R1);
  census-only; B8 comparability established (R4).**
- DP2-10 Compute economics: **measured; elimination-dominated.
- DP2-11 Qualification: **not earned by any lane under the unmodified
  frozen thresholds.**

Composite: the DP2 hypothesis — that JOINT independence structure across
overlapping sections beats single-section views under complete accounting
— is REFUTED at the tested scale for the description-economics question:
identifying independent constraints (which DP2 does, exactly and blindly)
is a different objective from compressing (which costs more than it saves
here). Constraint independence and compression efficiency are different
mathematical objectives; DP2 measured both and the record separates them.

## 6. Limits

48×48 constructed scale (population §0; scale-limited tags throughout);
no larger-dimension ladder; natural-image qualification unavailable (R1);
syndrome crossover interpretation confined to cell-local perturbations on
fully-reduceable systems; E-lane comparator substitution from DP1 does not
apply here (no probability-model mechanisms were measured in DP2). The
full_reduce beta-corruption on banded systems is retained as an open
instrumentation defect with the failing class recorded.

## 7. Closure

MNF-DP2 is CLOSED on this evidence. Research-priority implications: the
compatibility/rank direction (DP1-S successor) moves DOWN the queue
(description costs dominate at tested scales); the operator's forward
question hierarchy stands — effective operators vs production probability
models remains the live production-adjacent frontier, separately
authorized. No DP3, no native implementation, no wire change, no release
change. Production HOLD, v1.17.2, wire parity, P3 OFF, every prior closure
intact.
