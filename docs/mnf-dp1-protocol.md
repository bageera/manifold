# MNF-DP1 — Mathematical Dependency Discovery and Research Prioritization: pre-registered protocol

Status: PRE-REGISTERED before any execution — RETURN-ONLY (preparation
2026-12-20; awaiting the separate execution authorization). This commit
returns only the frozen protocol, the per-lane distinctness audit
(docs/mnf-dp1-distinctness.md) and the frozen population design
(docs/mnf-dp1-population.md). No probe code, no runs, no generators
materialized, no `src/` edits, no drivers executed. DP1 is an
independent Frontier B/C mathematical discovery investigation: it is
NOT MNF18-R4, NOT XM-3, NOT an FC2 and NOT a reopening of the closed
v1.18.0 readiness chain or of any closed mechanism under new
mathematical terminology.

## 1. Mission

Manifold remains an image-focused lossless Rust codec. DP1 expands the
mathematical research space beyond the diminishing returns of the
previously investigated representation and probability-model families:
the question is whether alternative mathematical disciplines reveal
exact dependencies, compact generating descriptions or predictive
relationships that existing Manifold mechanisms do not economically
capture. Research priority is decided by comparative mathematical
evidence, not theoretical attractiveness. Entropy coding and complete
serialized description length remain the governing economic criteria.
DP1 does not develop or promote any production mechanism.

## 2. Standing boundaries (preserved verbatim)

- Manifold v1.17.2; production HOLD; existing wire compatibility;
  P3 OFF by default.
- Closures preserved: LTCB study closure; XM-0/XM-1/XM-2 closures;
  MNF18-R0..R3 closures (v1.18.0 deferred); MNF-FC1 closure; P1/P2/P3;
  HP8-0/E/I/R/BT; BZ16 record set; C4-A; every previous measured
  negative disposition.
- No Rust migration, production integration, wire changes,
  default-profile changes, release authorization, or automatic
  successor gauntlet (no FC2/XM-3/R4 initiated by any DP1 outcome).
- DP1 execution, when separately authorized, is a research-only Python
  battery. No repository Rust source changes of any kind are in scope
  (unlike FC1's cfg(test) twin authorization — DP1 needs none; the
  production binary is consumed via its committed CLI forms only).

## 3. DP1-00 — Distinctness audit (the entry license)

Before any mechanism executes, every experimental candidate is
reconciled against all relevant committed research records. The full
audit — per lane, with the six required fields per candidate
(mathematical foundation; proposed discovery mechanism; previously
tested mechanisms with potential overlap; exact mathematical
distinction; expected information-preservation properties; potential
source of description-length reduction) and prior-mechanism
reconciliation tables — is frozen in docs/mnf-dp1-distinctness.md.

Classification vocabulary: DISTINCT / OVERLAP / REOPEN / UNRESOLVED.

- Only DISTINCT candidates advance to experimental qualification.
- OVERLAP candidates may execute only as control-bearing arms whose
  sole claimed contribution is measured beyond the overlapping closed
  mechanism on the same fixtures (the nested-control obligation).
- REOPEN and UNRESOLVED candidates do not execute in DP1.
- Literature investigation remains unrestricted (§8 below).
- Distinctness rows are frozen at pre-registration; any executor-side
  new candidate requires a ledger amendment before it runs.
- Cross-lane overlap: lanes examine the same population (§6). If two
  lanes discover the same content-bearing constraint on a fixture, the
  complete-description byte comparison charges the win to the shorter
  description; on an exact tie both discoveries are recorded and
  neither is double-counted in scoring.

## 4. Frozen experimental constants

- **Language/instrument vintage**: research-only Python, stdlib-only
  preferred (XM-1 precedent). One committed driver tree under
  research/dp1/ after authorization; no binary vintage is required
  because no Rust code changes; the production incumbent arm uses the
  committed v1.17.2 CLI (`manifold` default, `--mnf8 balanced`,
  `--mnf8 maximum`, `--mnf6`) freshly measured at execution, vintages
  (git revision + build digest) recorded in the MANIFEST.
- **GF(256) field**: primitive polynomial x^8 + x^4 + x^3 + x^2 + 1
  (0x11B), multiplication by shift-add reduction, inversion by
  exponentiation to 254. GF(2), GF(256) and Z/256 (ring, zero
  divisors) are kept mathematically distinct throughout; rank is never
  conflated across them, and real-valued rank is not used at all
  (Section 9-Lane M).
- **DP1 keystream** (all synthetic content): s ← (1103515245·s + 12345)
  mod 2^31, byte = (s >> 23) & 0xFF (the repository's committed noise
  fixture generator), advanced once per byte, seeded by the literal
  seeds frozen in docs/mnf-dp1-population.md. All constructed fixtures
  are raw row-major 8-bit planes; dimensions and formats frozen there.
- **Research-wire framing convention** (every prototype arm, all lanes):
  L_total = 32 (flat header charge, MNF10-genfunc convention) +
  zlib-9(descriptor stream) + zlib-9(independent-value stream) +
  zlib-9(exception/correction stream); varint-encoded parameters inside
  the descriptor stream; bit quantities rounded up to whole bytes per
  stream. The meter assertion `Σ sections == len(payload)` runs INSIDE
  each arm function, so no caller can bill an estimate. Every arm
  decodes its own payload back to the byte-identical input plane inside
  the measurement run — a cost without an exact roundtrip is not a
  result.
- **Separate ledgers**: research-wire results are never represented as
  native Manifold-format gains; native incumbent wires are reported as
  their own rows (§5-B6) and never mixed into prototype framing claims.
- **Exact decoding gate**: every measured arm round-trips its fixture
  byte-exactly (sha256 equality); failures abort the offending arm with
  a censor marker, never a "close enough" row.
- **Artifacts**: research/dp1/ only (layout in §14). Docs record at
  docs/mnf-dp1-record.md after (separately authorized) execution.
  research/dp1/population.json is written at the first execution rung
  from the frozen specs in docs/mnf-dp1-population.md, sha256-hashed,
  and never edited after measurement begins; any shortfall = explicit
  disclosure, not silent substitution.

## 5. Baseline portfolio (shared, measured once)

Identical image observations (raw 8-bit planes; planes extracted once)
across all comparisons. Applicable arms per fixture:

- B0 raw size.
- B1 zlib-9 raw plane.
- B2 horizontal-delta + zlib-9; B3 vertical-delta + zlib-9
  (plane-level; the v0.6 predictor conventions).
- B4 MED + zlib-9 (PNG a+b−c clamp conventions at plane level, v0.6
  probe convention).
- B5 min(B2, B3, B4) per fixture.
- B6 production incumbent wires: committed CLI default / --mnf8
  balanced / --mnf8 maximum / --mnf6 on the 16 reference fixtures
  (fresh arms, recorded vintage; research-wire comparability caveat
  stated per row).
- B7 competing structural controls (per applicable class):
  periodic lag predictor T=1..64 both axes + zlib-9 (v0.6 mechanism,
  used strictly as a control, not reopened);
  XM-1-style bounded substitution/greedy grammar control;
  XM-0-style greedy quadtree-grammar control;
  template/atlas patch-dedup greedy control
  (equality dictionary of frozen block shapes);
  integer-recurrence/div-form genfunc control (rec1/div2d bounded
  families, MNF10 conventions) on constructed classes.
- C*(f) = the strongest matched control for fixture f =
  min(all applicable arms) in complete accounting bytes. Every lane
  claim is measured against C*(f) per fixture and per class.

Baseline battery budget: ≤ 30 min wall total, inside the global cap.

## 6. Frozen screening population

48 fixtures shared by every eligible lane; composition exactly:
6 mathematical positive controls (one per lane), 12 concealed-generator
fixtures (6 dev + 6 qualification), 6 perturbed mathematical
structures, 8 negative/competing-mechanism controls, 16 production and
independent reference images. Complete frozen definitions — generator
equations, seeds, dimensions, perturbation rules, palettes, the
dev/qualification role assignment, the trap documentation per negative
control, and the concealment enforcement rule — are in
docs/mnf-dp1-population.md. Materialization happens at DP1-00 under
neutral ids dp1_f01..dp1_f48; discovery modules receive fixture bytes
and nothing else (no generator parameters, no class labels, no
derived metadata). Qualification-role fixtures are unavailable to all
development tuning; their verdicts are recorded verbatim.

## 7. The four discovery levels

Every measured arm is labeled with its highest attained level; level
labels are evidence rules, never narrative.

- **L1 Representability** — known-rule arm: the lane constructs a valid
  exact description from its declared family (generating rules supplied
  a priori by the frozen family definition), decodes byte-exactly.
  Known-rule success never establishes blind discovery.
- **L2 Discoverability** — blind arm: the discovery module receives
  fixture bytes only and outputs a description that decodes the fixture
  byte-exactly. Finite exact reconstruction never establishes
  unrestricted generative equivalence (only the declared family's
  reach is claimed).
- **L3 Economic value** — complete serialized accounting (§4 framing
  convention, everything charged) beats the strongest matched control
  C*(f) on at least one completed fixture class.
- **L4 Transfer** — the value survives on qualification-role fixtures
  (unseen during development tuning).

Synthetic success never establishes natural-image applicability; the
reference-fixture tables are kept separate everywhere.

## 8. Lane definitions

Each lane: entry hypothesis (a failure closes the lane without further
implementation work), rungs, core equations and proof obligations,
frozen candidate-search families, and controls. All lanes inherit the
framing meter, exact-decoding gate, budgets and abort conditions.

### Lane M — Matroid theory (rungs M01..M07)

Hypothesis: image-derived variables possess discoverable exact
dependencies that permit reconstruction from a smaller independent
basis. Mathematical content: let x ∈ {0..255}^n be a plane. For a field
F (GF(2) per bit-plane, or GF(256) per byte) and a finite support
s ⊂ Z² containing the anchor, a constraint template is a coefficient
map c: s → F with c(anchor) = 1; applied at a placement set P (pixel
translates, region classes, channel fibers): Σ_{u∈s} c_u·x_{p+u} = 0
for all p ∈ P (affine forms carry a constant τ ∈ F, Z/256 only). The
constraint rows form A ∈ F^(M×n); the solution lattice's free columns
under canonical Gaussian elimination (row-major anchor order,
lexicographic columns, deterministic) are the independent basis B;
determined columns are reconstructed by substitution in pivot order.
The independence structure of the discovered template set is audited by
rank certificates (Gaussian elimination over the declared field):
redundant templates are eliminated (exchange/matroid rank accounting),
and the transmitted basis size |B| plus descriptor bytes plus exception
bytes is the complete description.

Fields are declared per system and never mixed: GF(2) bit-plane parity
circuits; GF(256) affine and separable (A_i ⊕ B_j) circuits (2×2
additive circuits are exact consequences of separability — the
discovered form); Z/256 affine recurrences (odd multipliers only;
division-free ring; genfunc's rec1 family lives here and is a nested
control, never novelty).

- M01 Known finite-field constraint systems (L1): construct + decode
  P-M/PT-M/CGd-M (dev) exactly from known rules in each declared
  field; validates the harness (elimination, basis selection,
  exception handling). Gate: L1 exact on P-M in GF(256) is the lane's
  entry hypothesis; failure = instrumentation defect, fix once within
  budget, repeated failure closes the lane INSTRUMENTATION-LIMITED.
- M02 Blind discovery of sparse linear dependencies (L2): discovery
  input = fixture bytes; candidate families frozen (below); success =
  exact reconstruction + complete accounting. Dev positives/perturbed
  first, then references.
- M03 Cross-channel algebraic dependencies: channel-fiber placements;
  RGB affine/equality circuits; controls = HP1-C closure (cited, not
  rerun) + B5/B6 arms; classification of any found circuit per §3.
- M04 Nonlocal spatial and patch dependencies: distant-patch equality
  and small-support cross-patch circuits vs the atlas/template dedup
  control (B7) on the same fixtures.
- M05 Shared constraint systems across regions: one template + region
  class descriptors vs per-region repetition; shared-placement
  candidates frozen.
- M06 Independent-basis selection and exact reconstruction (L3, only
  for classes that reached L2): canonical elimination, basis
  transmission, framing economics vs C*(f) per fixture and class.
- M07 Complete accounting: constraint count, basis size, exception
  bytes, discovery cost (wall, search count), RSS, roundtrip proof per
  arm; the lane record.

Frozen candidate families (no post-observation expansion): supports
|s| ∈ {2,3,4}; per field: GF(2) all-1 coefficients (parity circuits);
GF(256) coefficients of Hamming weight ≤ 2 in the polynomial basis
plus the separable A⊕B 2×2 form; Z/256 odd multipliers c ∈
{±1,±3,±5,...,±17} with constants τ scanned at ≤ 256 values;
placement families = 2D translates, row/column translates, channel
fibers, block-pair placements; separable-form candidates
(T, S) with T, S ∈ {4,6,8,10,12,16,20,24}; per fixture ≤ 5,000 candidate
(template, field, placement-family) evaluations, enumeration order
lexicographic; verify-by-sample-then-exhaust rule (sample 64
placements, then verify exact over all P before classifying a hit).

Controls: B1..B6, B7 template/dedup, genfunc rec1/div2d (nested family
— reported as control, never as M novelty), XM-1 exception economics
(inherited accounting convention). Excluded by closure: low-rank
approximation and learned-basis synthesis (subspace closures),
representational reindexing (fold closure), any approximate residual
synthesis (exact-zero-residual required for a dependence claim;
exceptions are charged literals, not approximations).

### Lane S — Cellular sheaf theory (rungs S01..S08)

Hypothesis: compatible local descriptions can determine global
information through reusable mathematical relationships. Construction:
cell complex = fixed tile partitions (frozen candidates: tile sizes
{24,20,32} on the fixture grids, adjacency graph, with or without a
1-cell overlap seam); sheaf data F(t) = the tile's content variables
(interior cells + seam cells); restrictions r(t→t∩u) = identity on
shared cells, or affine a·v+b mod 256 for the S07 family. A global
section is an assignment constant across all restrictions; H^0 is its
dimension (computed exactly by elimination over the declared domain);
H^1 is measured as the set of incompatible overlaps when observations
conflict.

- S01 Known local-to-global controls (L1): P-S/PT-S/CGd-S known-rule
  encode/decode; gate = L1 exact on P-S (entry hypothesis, same
  fix-once rule as M01).
- S02 Discovery of restriction maps (L2): which adjacency pairs share
  cells exactly, which follow affine a·v+b forms; blind to the
  generator.
- S03 Global-section dimension census: per fixture per candidate
  partition, exact H^0 dimension and incompatible-overlap count —
  the measured dof census, reported even when value is absent.
- S04 Independent local-degree-of-freedom selection: transmit a
  canonical section basis (one generator per cell orbit under the
  restriction equivalences; deterministic orbit order).
- S05 Exact reconstruction through compatibility: decode glues from
  the transmitted basis + descriptors; byte-exact.
- S06 Perturbed/inconsistent observations with exact corrections:
  minimal correction = a certified-minimal (by corrected-cell count,
  lexicographic tie-break, exhaustive verification at cardinalities
  0..16) adjustment restoring a global section; corrections charged.
- S07 Shared restriction maps across heterogeneous regions: region
  classes sharing one affine map v ↦ a·v + b mod 256, a ∈ {1,2,3,255}
  with b estimated blind per region-direction by exact difference-mode
  and verified exhaustively (b descriptors charged); must beat
  per-region repetition after accounting.
- S08 Complete serialized economics vs C*(f) (L3 for L2-reached
  classes) and the lane record.

Controls and closures: the DEC spanning-tree arm (XM-0's measured
0/14-negative mechanism) is RE-RUN as a control arm on this population
— any S claim must beat it, not coexist with it; discrete harmonic
reconstruction stays closed (solver-residual disposition cited, not
reopened; no approximate/PDE-extension construction appears in any S
arm — all restriction maps are exact equality/affine forms with
integer or field arithmetic and charged solve time); ordinary graph
reconstruction, patch dedup and direct sparse linear constraints (lane
M circuits) run as controls; plain-lag/template as applicable.
Sheaf-specific value = evidence that overlap compatibility, shared
restrictions or correction algebra contributes beyond ALL controls.

### Lane A — Arithmetic tensor geometry (rungs A01..A08)

Hypothesis: exact dependencies invisible in conventional numerical
representations become discoverable in alternative arithmetic domains.
Object: the byte cube X ∈ {0..255}^(H×W×C) with modes (row, column,
channel) plus derived index modes (bit index, residue class). The lane
separates three ledgers at every claim: communication-cost bounds
(information-theoretic statements, never claimed achieved), algebraic
rank (exact rank of declared unfolding/constraint matrices), and
actual compressed file size (the framing meter). Only DETERMINING
relations — congruences that determine some fibers from others with
net savings after charging modulus, constraint, coordinate,
coefficient, ambiguity-resolution and correction bytes — are value
claims; a pure residue-class census is an instrument, not a saving
(a congruence partition alone preserves 8 bits/fiber by conservation;
A07 makes this accounting explicit).

- A01 Integer-valued tensor dependency census: exact affine
  dependencies v = a·i + b·j + c·k + d (mod 256, small coefficients)
  along and across modes; verified on complete fibers.
- A02 Finite-field tensor dependency census: GF(2) bit-plane circuits
  and GF(256) byte circuits across tensor positions (lane-M machinery
  with tensor-mode placements — the distinctness declaration is the
  mode structure, not the field).
- A03 Prime-power congruence and valuation analysis: 2-adic
  valuation/alignment censuses of differences and residue-class
  structure per modulus 2^k (k ≤ 8); diagnostic ledger only unless a
  determining relation emerges.
- A04 Cross-modulus compatibility: constraints valid mod m1, m2
  verified compatible (valid mod gcd); CRT-composite lifts with
  consistent reconstruction; ambiguity accounting (values determined
  mod M < 256 transmit residues + lifts; both charged).
- A05 Arithmetic dependency overlap and distinctness: the lane's own
  audit rung against P2-A/B (tensor probability closure — any
  candidate reducing to a probability-model factorization is
  blocked), HP8-R dense materialization floor, BZ16, subspace/fold
  closures; recorded per candidate before scoring.
- A06 Compact arithmetic constraint discovery (L2): blind discovery of
  determining-relation families on dev positives first
  (P-A/PT-A/CGd-A), then references; frozen families below.
- A07 Unique reconstruction and ambiguity accounting: transmitted
  (basis + lifts + exceptions) determines the stream uniquely —
  constructive decode; any non-determining component's cost must be
  reported as a no-save instrument row.
- A08 Complete serialized qualification vs C*(f) and the lane record.

Frozen candidate families: modulus ladder {2,4,8,...,256} ∪ {3,5,7,17,
251}; constraint forms: per-fiber affine (coefficients ±1,±2,±3,±5),
cross-channel affines, coordinate-product classes i·j mod m,
checkerboard residue classes mod 2^k; exactness = congruence holds on
every declared fiber. Excluded by closure: low-rank tensor
decomposition and any dimensional reordering (fold closures); tensor
conversion or tensorization alone is never a mechanism (request §6).

### Lane R — Ramanujan arithmetic (rungs R01..R08)

Hypothesis: number-theoretic periodic decomposition exposes structural
relationships missed by conventional periodicity detectors. Detector:
Ramanujan sums c_q(n) = μ(q/(q,n))·φ(q)/φ(q/(q,n)) computed in exact
integers (Hardy closed form); instrument validation gate: the closed
form must agree with the direct coprime-root sum exhaustively for all
q ≤ 256, n < q before any detection claim (exhaustive-check proof,
recorded). Statistic per period candidate q and axis: S_q = |Σ_n
c_q(n)·y_n| / φ(q) over the declared stream (row/column/window);
deflated multi-component detection up to frozen depth 3; localized
detection per frozen window partitions. Arms are integer-exclusive:
the wire contains no floats; Fourier/autocorrelation variants run as
diagnostic comparisons only, never on the wire.

- R01 Known integer-period controls (L1): P-R/CGd-R known-rule
  description + decode; gate = L1 exact on P-R (entry hypothesis,
  fix-once rule).
- R02 Overlapping coprime-period discovery: decomposed-period
  description (per-component q, phase, coefficient forms) vs
  single-T lag control; claim space only where the decomposition
  changes complete description length or discovery cost.
- R03 Shifted and cropped periodic structures: window-phase content
  (P-R's windowed class) vs per-window lag control.
- R04 Localized arithmetic periodicity: windowed Ramanujan censuses on
  the frozen window-partition candidates {24, 40, 44, 48} (square,
  aligned); per-window descriptors charged.
- R05 Perturbed arithmetic structures: PT-R exception streams (±1..±3)
  charged; canon+exceptions accounting inherited from XM-1's measured
  convention.
- R06 Aperiodic-substitution negative and competing controls: NG-TM
  (2D Thue-Morse, aperiodic) must NOT be "discovered" as periodic —
  any exact-period fit accepted there = instrument defect (G7);
  competing controls = lag sweep, autocorrelation detector, ordinary
  period scan (class-mean per residue), XM-1 substitution arm.
- R07 Arithmetic-period discovery on reference textures: blind on RF
  (Level 4 territory), reported separately.
- R08 Complete generating-description economics: descriptor (q, phase,
  component) bytes + residual streams vs lag-arm and B5/B6; novelty
  never claimed from recovering periods the lag arm already captures
  economically (request §7) — the R record reports, per fixture,
  whether R beat, tied, or lost to the lag control.

### Lane E — Effective operator mathematics (rungs E01..E07)

Hypothesis: a compact set of mathematically significant operators can
express useful statistical interactions without exhaustive independent
context allocation. Method: decoder-accessible operator census in the
HP1/HP2 corrector framework (matched causal mixture correctors;
prequential evaluation; permutation and null controls inherited).
Estimator discipline frozen: all predictive claims are causal
(prequential, conditioning strictly on decoder-available prefix and
model state); 95% bootstrap CIs (n ≥ 1000 planned, reduction disclosed
if budget-limited); effect floor CI-separated ≥ 0.01 bits/symbol;
fully charged conditioning (production P0 or the frozen matched
control never a proxy). FC1 ID's estimator-invalid finding is
inherited verbatim: plug-in retrospective estimates support NO
inferential claim in any direction, and no candidate probability
model advances without a distinct, measured mathematical firing
surface (net serialized accounting below).

Coarse-graining instrument (EFT/RG as method, exact arithmetic):
block-summed planes at sizes 2^k, k = 1..5 (integer sums, exact);
relevance = conditional causal information carried by an operator
family beyond production P0; stability = replication across disjoint
fixtures; redundancy = collinearity elimination within the census
basis; shared-basis sufficiency = one basis across fixtures vs
per-fixture bases.

- E01 Decoder-accessible operator census (L2-predictive): frozen
  families = scale-difference operators (block sizes 2,4,8,16,32),
  block-position/phase operators, equality/flatness indicators (the
  HP1b survivor class, control), pair interactions among census
  survivors. Plain-tilt/temperature features are classified OVERLAP
  (HP2 calibration closure γ*=1.0; BZ16) and excluded unless a
  structurally different tilt definition is declared under §3 first.
- E02 Operator relevance across spatial scales: the scale-organized
  census HP1 (distance-organized, single-scale) did not measure;
  per-family causal gain with CIs.
- E03 Operator stability under independent observations: per-image
  sign/variance analysis (HP1's per-image variance disclosures are the
  cautionary precedent: near-neighbor families per-image std ±2
  spanning zero; the flatness survivor std 6.36 with per-image sign
  flips); a family repeats only with CI-separated positive aggregate
  AND no median sign flip.
- E04 Redundant-operator elimination: collinearity census; the
  minimal basis reported with per-operator marginal gains.
- E05 Shared operator-basis sufficiency: one shared basis vs
  per-fixture bases, complete accounting.
- E06 Causal predictive log-loss comparison (the firing surface):
  production P0 and KT-o1 controls; a family earns L2-predictive only
  at CI-separated ≥ 0.01 bits/symbol prequential gain.
- E07 Parameter, computation and serialized-cost accounting: table
  bytes at exact quantized cell counts (HP2 method), standalone net =
  net_bits − 8·(table + framing bytes), installed-share arithmetic
  where applicable; coder-interval realization unmeasured and
  disclosed as such (HP2 precedent); the two ledgers (bits, bytes)
  never mixed in one claim.

Controls/closures: HP1 census families (mandatory controls; any family
HP1 measured is reported against HP1's numbers, never re-claimed as
novelty), HP2 economics bar, P2-A/B conditional-deficit closure
(deficit pool ≤ 374 B on the production corpus — population scope
differed; not transferred, cited as prior), context-mixing/EWA
architecture untouched (HP8-E; no model-layer mechanism is proposed —
any model-architecture item is blocked), BZ16 Boltzmann/tilt closure,
LTCB (KT-o1 = control estimator; no allocation mechanism), FC1 ID
estimator rules. No candidate probability model advances without a
distinct, measured firing surface (request §8).

### Lane C — Cluster algebras (rungs C01..C08)

Hypothesis: reusable algebraic exchange relations can describe complex
observations through compact independent seeds. Families frozen:
rank-1 1D exchange x_{n+1}·x_{n−1} = x_n^d ⊕ c (d ∈ {1,2}, c ∈ {0,1});
planar cross-ratio exchange x_{i,j}·x_{i−1,j−1} = x_{i−1,j}·x_{i,j−1}
⊕ c (the "c=0" member is the pure multiplicative coincidence form);
GF(256) arithmetic with the frozen field (inversion exponent 254);
integer variant with early abort when any intermediate leaves
[0,255] (declared, bounded, charged). Division obligations: zero-
denominator positions are generation/decode failures classified as
exceptions (charged bytes at declared positions); Z/256 division is
NOT available (zero divisors) and is never used; reconstruction
uniqueness: seed + rule determines the continuation uniquely by
construction — discovery-side identifiability is reported per XM-2's
five-part framework (observable/generative/discovery complexity,
identifiability, representational dependence), with counterexample
searches recorded as witnesses (C05).

- C01 Known algebraic recurrence controls (L1): P-C/CGd-C encode+decode
  from known rules; gate = L1 exact on P-C (entry hypothesis,
  fix-once rule).
- C02 Blind recurrence discovery (L2): rule family + seed boundary
  identification from bytes only.
- C03 Laurent-phenomenon structural controls: integrality and bounds
  verification obligations per family at fixture scale (exhaustive
  check at the declared sizes; any violation = family bounded, not
  silently widened).
- C04 Two-dimensional exchange relationships: the planar cross-ratio
  grid; interior generation from seed rows/cols; exactness.
- C05 Alternative seed and generator equivalence: distinct (rule,
  seed) pairs generating the same fixture = identifiability witnesses
  (searched, not presumed).
- C06 Arithmetic growth and computational expenditure: growth audits
  (magnitudes per family per fixture), abort rates charged; the
  integer variant's early-abort rate reported.
- C07 Exact reconstruction from discovered seeds and rules: the seed
  rows/cols are the independent values; continuation is deterministic;
  byte-exact decode asserted.
- C08 Sparse exceptions and complete serialized economics:
  PT-C/CGq-C exception accounting; net vs C*(f) (B5/B7 controls:
  substitution discovery arm, genfunc rec1/div2d, template/dedup).

Controls/closures: XM-1 substitution machinery remains the mandatory
control on structured content (distinctness: substitution = morphisms
on words, no arithmetic; cluster = multiplicative/divisive exchange
with Laurent integrality — a family never measured in this lineage);
XM-2 numeration/return-word closures preserved as controls; genfunc
rec1/div2d = nested additive-family control; grammar inference stays
separately unresolved (Frontier C) — C claims no unrestricted rule
inference and no absolute minimum generative complexity.

## 9. Literature-only frontier ledger

A separate literature ledger (kept in docs/mnf-dp1-distinctness.md §9)
covers, with per-subject labels (established result / preprint claim /
conjectural assumption / original hypothesis):

- Birch–Swinnerton-Dyer-inspired correspondence and rank;
- Schanuel-inspired algebraic independence;
- number-field completions and arithmetic compatibility;
- exotic topology;
- categorification and category theory;
- operator algebra;
- additional cross-disciplinary discoveries as recorded.

Rule: every subject carried forward must identify a possible finite,
discrete, computationally testable consequence; conditional results
keep their assumptions labeled. These subjects do not
automatically authorize experimental lanes; any promotion from ledger
to lane requires the §3 audit plus a new pre-registration.

## 10. Measurements (every eligible fixture × mechanism)

Recorded per fixture per arm, in per-lane evidence CSV/JSON:
mathematical dependency count; independent-basis size (where defined);
known-rule vs blind description (separate columns, never mixed);
discovery success and failure; candidate search count; complete
serialized bytes; descriptor bytes; independent-value bytes;
residual/exception bytes; encode and decode wall; successful and
unsuccessful discovery costs; peak RSS; exact reconstruction
(sha256 proof); incremental savings vs the strongest matched control
C*(f). The cost of DISCOVERING a representation is measured, not
merely the cost of evaluating the successful generator (search-count
and failed-search wall columns are mandatory). Censored arms carry
censor markers and are excluded from every denominator; they are
recorded, never silently dropped, and never treated as zero-cost
successes.

## 11. Qualification gates and frozen thresholds

G0 Distinctness — §3 audit rows complete; only DISTINCT (or
  control-bearing OVERLAP with the nested-control obligation
  discharged) advance.
G1 Exact mathematical correctness within the declared domain —
  constructive obligations per lane (§8) verified; failures abort.
G2 Byte-exact reconstruction on every eligible completed arm —
  sha256 equality, 100%; the arm asserts it.
G3 Complete serialized accounting — the in-arm meter assertion
  Σ sections == len(payload); all §10 byte columns populated.
G4 Blind discovery evidence — discovery input = bytes only (harness
  enforced); success = L2 exact + G3 accounting; known-rule columns
  separate.
G5 Incremental value over matched structural controls — two frozen
  tiers, evaluated per class:
  - Exploratory screening tier: class eligible for a positive claim
    iff it has ≥ 2 completed fixtures, median net vs C*(f) ≥ +15%,
    and best fixture net ≥ +15%. Below that: witness-only interest
    (Level 1–2 positive witness, no economic claim).
  - Production-oriented qualification tier: median net ≥ +5% on a
    frozen class AND aggregate net pool ≥ 1,000 B on that class AND
    Level-4 transfer (≥ 1 qualification-role class, median net
    ≥ +15%) AND blind discovery reproduced on qualification fixtures
    without development re-tuning. Qualification earns only a
    separate-authorization proposal; it is not production entry.
  For lane E (predictive), the class metric is the prequential net:
  CI-separated ≥ 0.01 bits/symbol (exploratory) and, at the
  qualification tier, standalone net ≥ 1,000 B aggregate on the class
  with the installed-share accounting shown.
G6 Independent qualification — qualification-role fixtures never
  touched during development; thresholds/families frozen before the
  first qualification run; failures recorded verbatim.
G7 False-discovery resistance — zero exact discoveries tolerated on
  the 8 negative controls at the frozen budgets; the shuffled
  fixtures are the false-structure calibrators; any accepted
  discovery on a negative control invalidates the arm (instrument
  defect: fix, disclose, re-run only if budget remains; positive
  claims never cite a defective instrument).
G8 Complete computational accounting — wall/RSS/search counts per
  arm; child deadlines enforced; overruns censored verbatim.
G9 Reproducibility and provenance — literal seeds, committed specs,
  population.json digests, SHA-256 MANIFEST; ≥ 1 anchor arm per lane
  re-run byte-identically.
G10 Production isolation — research-only Python; no src/ changes; no
  production wire; artifacts under research/dp1/ + docs only;
  production HOLD untouched.

Thresholds were frozen at pre-registration (this document); no
retrospective change of thresholds, fixture membership or scoring
denominators. A positive mathematical witness can earn further
theoretical interest without meeting production-entry requirements.

## 12. Comparative research priority (DP1-07)

Composite weights, frozen: mathematical novelty 35%, blind discovery
25%, net serialized savings 20%, discovery efficiency 10%, independent
transfer 10%.

Operational definitions (frozen now):
- N_l = mean over the lane's declared candidate classes of
  class-novelty: 0 = mechanism identical or nested in a closed family
  with controls only; 0.25 = distinct construction, no measured
  evidence beyond controls; 0.5 = distinct + measured beyond ALL
  controls on development fixtures; 0.75 = distinct + beyond controls
  reproduced on qualification fixtures; 1.0 = 0.75 plus a declared
  mathematical property obligation proven (exhaustive check or exact
  certificate at fixture scale). Sophisticated mathematics alone never
  scores.
- B_l = blind-successful classes / declared classes (success = L2
  exact + G3).
- S_l = max over classes (with ≥ 2 completed fixtures) of the median
  net saving fraction vs C*(f), clipped to [0,1]; negative nets score
  0; raw byte deltas recorded alongside.
- E_l = min(1, (blind-successful classes × 60 s) / W_disc) where
  W_disc = the lane's total wall inside discovery searches
  (successful + failed).
- T_l = qualification-role classes with median net ≥ +15% / eligible
  qualification classes.
- Composite_l = 0.35·N_l + 0.25·B_l + 0.20·S_l + 0.10·E_l + 0.10·T_l.

Raw measurements ride beside the composite (mandatory columns).
Incomplete or censored measurements reduce denominators and are
reported as incomplete — never counted as successes, never scored as
zero-cost. Synthetic and reference-fixture tables are ranked
separately; the composite is a research-priority indicator only, never
a production-promotion gate.

Independent Pareto comparison (no single number): per lane the 4-tuple
(best per-class median description length achieved, discovery wall
seconds, peak RSS MB, qualification-transfer class count) with
dominance counts; reported as a table, not a ranking.

Declared candidate classes per lane (B_l denominators, frozen):
M: 5 (GF(2) parity circuits; GF(256) affine/separable; Z/256 affine
recurrence; cross-channel affine; patch-equality circuits). S: 3
(tile-seam sharing; tile-constant compatibility with affine
restrictions; correction algebra). A: 4 (cross-channel affine mod 256;
2-adic residue-class determining relations; GF(256) tensor-mode
circuits; mixed-radix/CRT composite). R: 3 (coprime-decomposed
periods; windowed-phase periodicity; localized periodicity). E: 3
(scale operator family; block-position/interaction family;
flatness/equality family beyond HP1b). C: 2 (cross-ratio exchange
c=1; multiplicative exchange c=0). Total declared: 20.

## 13. Conditional cross-lane synthesis (analysis-level only)

The theoretical relationship — arithmetic tensor geometry discovers
dependencies (A), cellular sheaf theory expresses compatibility (S),
matroid theory selects an independent generating basis (M) — is
examined AFTER individual verdicts exist, as an analysis note only:
on fixtures where more than one lane produced a complete description,
the note compares what each layer contributed and whether the three
layer-roles compose on paper. No combined mechanism is implemented;
any combined experiment requires separate authorization and
attribution, in its own pre-registration.

## 14. Execution discipline and deliverables

Budgets (frozen now; child-process deadlines enforced by the driver):
- Per-arm hard deadline 120 s; a killed arm is CENSORED, never
  truncated silently.
- Per-lane screening budget 20 min (six lanes = 120 min aggregate).
- Shared baseline battery ≤ 30 min; population materialization +
  digest + MANIFEST + record assembly ≤ 30 min.
- Global hard limit 3 h wall including everything above, enforced
  from ONE persisted clock (research/dp1/.clock.json: start epoch
  written at DP1-00; every rung reads it at start and end; the FC1
  budget-clock imperfection is the precedent this rule exists for).
- Aborts: lane entry-hypothesis failure ⇒ close lane immediately
  (record vocabulary below); global cap exceeded ⇒ all pending arms
  CENSORED; a G7 instrument-defect hit ⇒ arm invalidated as specified
  in §11; no compensation for failed discovery by expanding candidate
  families after observation (families are frozen in §8).

Result classification vocabulary (mandatory): Positive / Measured
negative / Instrumentation-limited / Not met / Unresolved / Censored /
Not triggered. Mathematical conclusions stay separate from apparatus
limitations everywhere in the record.

Artifact layout (proposed; created only on execution authorization):

  research/dp1/
    population.json          frozen digests (written at DP1-00)
    .clock.json              persisted execution clock
    dp1_harness.py           driver: deadlines, meter, materialization
    baseline.py              shared baseline portfolio (B0..B7)
    lane_m.py lane_s.py lane_a.py lane_r.py lane_e.py lane_c.py
    evidence/                per-fixture CSV/JSON rows per lane
    reconstruct/             roundtrip proof logs (sha256)
    witnesses/               mathematical witnesses + counterexamples
    summary/                 per-lane verdict JSON; priority + Pareto tables
    MANIFEST.md              SHA-256 of all artifacts
  docs/mnf-dp1-record.md     the closure record (after execution)

Required execution deliverables: research source code under
research/dp1/; per-fixture CSV/JSON evidence; exact reconstruction
results; mathematical witnesses and counterexamples; resource
measurements; independent per-lane verdicts; comparative priority and
Pareto tables; SHA-256 MANIFEST; docs/mnf-dp1-record.md; ledger +
CHANGELOG amendments. Production HOLD; wire parity; v1.17.2; P3 OFF;
all closures preserved; no production promotion, wire change, profile
promotion or publication is authorized by DP1.

Deliverable → location map: protocol = this file; per-lane distinctness
audit = docs/mnf-dp1-distinctness.md; frozen fixture/population
definitions = docs/mnf-dp1-population.md; equations and proof
obligations = §8 per lane; candidate search definitions = §8 frozen
families; numerical qualification thresholds = §11; scoring
definitions = §12; resource budgets and abort conditions = §14; artifact
layout = §14.

## 15. Authorization state

Preparation and pre-registration ONLY. No DP1 experiment begins, no
generator materializes, and no production mechanism is created until
the operator separately authorizes execution. The objective of DP1 is
to discover which mathematical disciplines deserve greater research
attention on the basis of actual comparative evidence rather than
theoretical attractiveness.
