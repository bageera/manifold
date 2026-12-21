# MNF-DP2 — frozen fixture and population design

Pre-registered as part of the DP2 preparation return (protocol
docs/mnf-dp2-protocol.md §6). Freezing mechanics: the numeric seeds below
are symbolic 0x00D2<SYM> literals pinned by the DP1 convention
(int(SHA-256("DP2-<SYM>")[:8], 16)); keystream K(SEED) is DP1's committed
generator (research/dp1/dp1_harness.py, imported — not duplicated); the
research-wire framing, GF(256) field (0x11B) and KPOS rules are inherited
verbatim from DP1. population.json (fixture digests) is written at DP2-00
on authorized execution and never edited after measurement begins. This
file authorizes no execution.

## 0. Scale discipline (frozen)

Exact generic GF(256) elimination runs on the constructed systems at the
48×48 scale (n = 2,304 variables, sparse rows with ≤ 4 nonzeros) — large
enough for non-trivial rank structure, small enough for exact generic
elimination in stdlib Python. DP1-inherited larger fixtures (RF classes,
192²) enter the DP2-03/05/06/08/09 rungs through the structured
partition-based machinery, where their generic rank census is recorded
INSTRUMENTATION-LIMITED (disclosed per row) unless a structured exact
decomposition is declared for that system in this file.

## 1. Group A — known-rank system positives (DEV; 48×48 gray)

Each system is frozen as an explicit row construction over cell variables
x(i,j) (i = row, j = column, n = 2,304). b is computed from the declared
construction so H·x = b holds EXACTLY on the generated fixture; the
census instrument must reproduce the declared expected rank/nullity
(known-rank verification built into the population, per DP2-01).

*ARITHMETIC DOMAIN (amended pre-execution, disclosed): all row evaluation
is GF(256) — the field sum (XOR) of field products over 0x11B. Equality
rows carry coefficients (+1, +1) with beta a GF element (char 2: x_a −
x_b = x_a + x_b); map deltas in betas are XOR deltas of the frozen cmap.
(The originally drafted ±1/integer-delta formulations accidentally mixed
integer mod-256 evaluation with GF products; the correction is domain-
consistent and leaves every declared rank/nullity unchanged, since row
SUPPORTS are identical.)*

**AS-1 tile-band constancy, T = 8 (6×6 tile grid), declared tile map
c(r,s) = (0x3C + 7s + 13r) mod 256.**
Rows: (a) intra-tile horizontal pairs x(i,j) − x(i,j+1) = 0 and vertical
pairs x(i,j) − x(i+1,j) = 0 for cell pairs within one tile (coefficient
+1/−1; b-side 0); (b) horizontal cross-tile anchor rows
x(i, 8s) − x(i, 8s−1) = 7 on EVERY row i (b = the cmap Δ). Expected:
rank 2,298, nullity 6 (each image row is determined by its band-head
chain; the six bands stay independent — no vertical b rows), redundancy
1,974. (Prepared-validated: selftest reproduces these counts exactly.)

**AS-2 full affine tile map (AS-1 + vertical band anchors).**
Rows: AS-1's rows PLUS vertical band-crossing pairs
x(i, j) − x(i+1, j) = 13 for i ≡ 7 (mod 8) (b = the cmap Δ). The system
is consistent with the cmap solution and fully determines it up to one
constant: expected **nullity 1**, rank 2,303, redundancy = rows − rank.
This is the DP1-PS-compatible complete-restriction system (the DP1-S
fixture's tile map, expressed as explicit rows). (Prepared-validated.)

**AS-3 overlapping windows: 8×8 windows at stride 6 (8×8 window grid,
2-cell overlaps; edge windows clipped to the grid, interior windows 64
cells).**
*Amended pre-execution (disclosed): the original single-space equality
formulation was vacuous (identity rows on shared pixels, always
consistent). The frozen system is the WINDOW-LOCAL formulation*: the
variable universe is the 3,844 window-cell copies (62×62 — interior
windows 64 cells, edge windows 36 after grid clipping); the overlap
means some grid positions carry MULTIPLE variables. Rows: exactly one
copy-tie row x(w) − x(w') = 0 per duplicated window-cell (1,540 rows;
a forest over the window-variable graph); b-side 0. Expected: rank
1,540, nullity 2,304 (= one free variable per unique grid position),
redundant 0, consistent by construction (each duplicated cell carries
the same byte in both windows). This is the sheaf gluing object in its
honest form: the joint-rank dividend equals the duplicated-cell count,
and DP2-03 measures the economics of discovering and describing those
ties from bytes. Fixture bytes unchanged (2,304 unique positions;
interiors keystream, shared cells written once). (Prepared-validated.)

**AS-4 row-affine with declared constants.**
Rows x(i,j) + x(i−1,j) = d_i (coefficients +1/+1; frozen per-row GF
constants d_i from K(0x00D2AS4), nonzero; content x(i,j) = x(i−1,j) ⊕
d_i); first row cells free. Expected rank 2,256 (48 free first-row
cells); nullity 48.

**AS-5 transpose compatibility.**
Rows x(i,j) − x(j,i) = 0 for i < j (1,128 rows, b = 0). Expected:
rank 1,128, **nullity 1,176** (48 diagonal cells free + one of each
symmetric pair identified). (Prepared-validated.)

**AS-6 separable XOR (GF(256) additive).**
u[8], w[12] from K(0x00D2AS6) (distinct, nonzero); fixture
x(i,j) = u[i mod 8] ⊕ w[j mod 12]. Rows: 2×2 additive rows
x(i,j) + x(i,j+1) + x(i+1,j) + x(i+1,j+1) = 0 (all four coefficients
+1) over every 2×2 block; b = 0. Expected: rank 2,209, **nullity 95**
(the exact solution set of the 2×2 additive system is determined by its
first row + first column = 95 free cells). DISCLOSED finding from
preparation selftest: DP1's separable u⊕w family (19 dof) is a proper
SUBSPACE of this 95-dof solution set — the census object (system
nullity) and the DP1-M basis object (template-family dof) are distinct,
and this population pair measures both. (Prepared-validated.)

## 2. Group B — negative controls (DEV)

- **AN-1..AN-3**: the DP1 noise/wheel fixtures (f19 LCG, f20 LCG-B,
  f21 xorshift) as the variable vector (declared 48×48 crops), under a
  random declared sparse H with FULL RANK BY CONSTRUCTION (row i carries a
  unit anchor on variable i plus 1–2 random off entries with random
  GF(256) coefficients taken from the grid NEIGHBORHOOD of i (right/down
  grid neighbors only — banded by construction, which bounds RREF fill;
  *(amended pre-execution, disclosed: arbitrary random off-entries caused
  catastrophic fill-in and effectively unbounded elimination time; the
  banded form preserves the full-rank-by-construction and zero-dividend
  properties)*); columns beyond the neighborhood are excluded by
  construction and b = H·x computed from the crop. The census must report
  rank 2,304 / 0 redundant / 0 inconsistent with ZERO determining dividend — the
  discovering rungs must find nothing (G7 inherited).
  *(Amended pre-execution, disclosed: the original 8-bit random-column
  formulation cannot reach full rank; the diagonal anchor is the honest
  full-rank construction.)*
- **AN-4**: deliberately RANK-DEFICIENT rows (support confined to a frozen
  256-column subset, 2–4 entries per row) with a random b-side —
  inconsistent by construction: the census must REPORT the inconsistency
  (rank([H|b]) > rank(H)); any serialized wire on AN-4 = instrument defect
  (R3 hard rejection). *(Amended pre-execution, disclosed: a full-rank H
  with a random b is vacuously consistent — the surjection makes the
  inconsistency test meaningless; the deficient construction is the honest
  control.)*

## 3. Group C — perturbation series (DEV; DP2-05 crossover sweep)

Base = AS-2's consistent system. Fixtures PT-00 / PT-05 / PT-2 / PT-8 /
PT-20: the solution x is perturbed at 0% / 0.5% / 2% / 8% / 20% of cells
(positions and delta values from K(0x00D2PT<density>) via the frozen
KPOS rule, deltas nonzero). For each: e is the cell-perturbation vector,
t = H·e the induced b-side deviation — the DP2-05 syndrome object
exactly. The 0% member is the identical-system control (zero correction
bytes expected).

## 4. Group D — natural census (DEV; census/reuse)

All 48 DP1 fixtures (constructed + reference PNGs) enter the discovery
and natural-census rungs (DP2-03/05/06/08/09) through their committed
digests (research/dp1/population.json; materialized by the committed DP1
harness). Rows are census/instrument rows with the 48×48-scale restriction
of §0 disclosed wherever generic elimination does not apply.

## 5. Group E — qualification population (QUAL; previously unused by ANY prior population)

Eight deterministic natural-class synthesizers, generated by the frozen
specs below at DP2-00, sha256-digested into population.json, and excluded
from all development tuning. Sizes 208×208 (NQ-1: 208×256) unless noted.
New keystream seeds use symbols under the 0x00D2 convention.

- **NQ-1 document-like (208×256, gray)**: 9 pixel-margin; text lines of
  height 12 px separated by 8 px; per line, word cells: dark runs
  (value 20) of width 4-14 px (keystream) separated by 4-6 px gaps at
  value 230; line starts offset by keystream jitter 0-6 px; page
  background 230. Structure: real layout rhythm, no global exact system
  declared.
- **NQ-2 graphic-like (208×208, RGB)**: 21 flat-color rectangles on a
  7×3 grid with keystream palette (R,G,B = 3 keystream bytes each);
  1-pixel separators at value 250.
- **NQ-3 screenshot-like (208×208, gray)**: title band rows 0-23 at
  value 60 with a lighter 3-pixel line at row 24 (value 180); sidebar
  columns 0-39 at value 200 with a 1px separator (120); body cells:
  24-row bands with 1px rules at 140.
- **NQ-4 photo-like multiscale (208×208, gray)**: integer value-noise:
  coarse random lattices at scales 32, 16, 8, 4 (values from
  K(0x00D2NQ4) per lattice cell) bilinearly interpolated with integer
  arithmetic (a = (a1*(256−fx) + a2*fx) >> 8 etc. — exact integer
  interpolation, no floats), summed with weights (128, 64, 32, 16) and
  truncated mod 256.
- **NQ-5 gradient+edges (208×208, RGB)**: diagonal ramp
  (2i + 3j) mod 256 with 5 frozen hard-edge rows/columns replaced by
  step discontinuities (±64) at keystream positions.
- **NQ-6 noise (208×208, gray)**: K(0x00D2NQ6) keystream.
- **NQ-7 texture (208×208, gray)**: period-16 tile pattern
  v(i,j) = P(i mod 16, j mod 16) (P a 256-byte keystream tile) with
  per-cell phase jitter ±1 at 10% of cells (keystream positions) —
  near-periodic, NOT exactly periodic (a lag/discovery false-positive
  trap, mirroring DP1's trap discipline).
- **NQ-8 hybrid (208×208, gray)**: four 104×208 quadrants, vertically
  stacked: NQ-1-style band rows, NQ-2-style flat cells, NQ-4-style
  value-noise, NQ-6-style noise (each from its own seed offset).

"Previously unused" verification: the eight NQ digests are cross-checked
at DP2-00 against every committed population manifest
(research/fc1/population.json, research/dp1/population.json,
research/manifests/corpus.lock).

## 7. Review amendment DP2-R1 — evidence tiers and the natural-image audit

DP2's evidence is reported over three separate tiers, never mixed:
(1) constructed mathematical controls (Groups A–C); (2) synthetic
natural-like qualification fixtures (Group E — constructed-class transfer
controls only); (3) genuine natural-image qualification. The Group D
census rows are DEVELOPMENT/census evidence only.

Natural-image availability audit (executed against every population
manifest before this file froze, per the operator's R1 directive):
heldout-photos s31 set — research/manifests/corpus.lock AND
screening.lock; photos s9 set — corpus.lock AND dp1/fc1 populations;
heldout/blocks_192x128.png — fc1 population; heldout/plaid_192.png —
prior program benchmark records (adr-002, benchmarks.md, hp records,
mnf8/9/16/17/18 records); testdata .jpg twins — lossy derivatives of
populated content. **No genuinely unused natural-image population
exists; natural-image qualification is UNAVAILABLE for DP2** and is
reported as such (never substituted by Group E synthetic fixtures).
The Group D census is discovery-only. Any future genuine natural-image
qualification requires a separately frozen, previously unused image
population authorized by the operator.

| group | ids | count | role |
| --- | --- | --- | --- |
| A known-rank systems | AS-1..AS-6 | 6 | DEV |
| B negatives | AN-1..AN-4 | 4 | DEV |
| C perturbation sweep | PT-00, PT-05, PT-2, PT-8, PT-20 | 5 | DEV |
| D census reuse | DP1 f01..f48 (committed digests) | 48 | DEV/census only |
| E qualification | NQ-1..NQ-8 | 8 | QUAL (constructed-class) |
