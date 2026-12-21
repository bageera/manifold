# MNF-DP1 — DP1-00 distinctness audit and literature frontier ledger

Pre-registered 2026-12-20 as part of the DP1 preparation return
(protocol: docs/mnf-dp1-protocol.md). This file is the DP1 entry
license: no experimental candidate advances to qualification without a
classification here, and rows are frozen at pre-registration.

Classification vocabulary: DISTINCT / OVERLAP / REOPEN / UNRESOLVED.
- DISTINCT: the candidate's mathematical object, discovery question and
  value claim are not covered by any standing closure; may execute.
- OVERLAP: a standing closure covers part or all of the candidate;
  may execute only as a control-bearing arm with the nested-control
  obligation (its sole claimed contribution is measured beyond the
  overlapping mechanism on the same fixtures, under the same
  accounting).
- REOPEN: the candidate re-poses a closed mechanism under new
  terminology; barred from DP1 execution.
- UNRESOLVED: the record leaves the question genuinely open with
  neither a closure nor a validated instrument; DP1 executes it only
  with an explicit disclosure and no inferred conclusions.

Per-lane content below: (a) candidate definitions carrying the six
required DP1-00 fields (foundation; discovery mechanism; overlap with
tested mechanisms; exact distinction; information-preservation
properties; source of description-length reduction), (b) the
prior-mechanism reconciliation table.

## 1. Lane M — Matroid / finite-field sparse linear dependency

### Candidates

| id | Candidate | Foundation | Discovery mechanism | Overlap | Exact distinction | Preservation properties | Reduction source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M-c1 | GF(2) bit-plane parity circuits | Vector space GF(2)^8 per bit-plane; circuit axioms of linear dependency families; rank = GF(2) matrix rank | Support ≤ 4 parity templates × translate placements; sample-then-exhaust verification | None measured (no prior exact bit-plane circuit discovery) | Exact zero-residual parity circuits shared across placements; per-position probabilistic prediction is never claimed | Partition of positions into determined (pivots) vs free (basis); basis values + template descriptors reconstruct exactly | Determined positions transmit nothing; descriptor amortized across placements |
| M-c2 | GF(256) affine / separable circuits | GF(2^8) field arithmetic (0x11B); 2×2 additive circuits are exact consequences of separable A⊕B structure | Coefficient alphabets of polynomial Hamming weight ≤ 2; separable A⊕B form; translate placements | Genfunc div2d/rec1 are nested parametric subfamilies (controls, never novelty); XM-0/XM-1 grammars are non-linear (distinct object) | Field-exact shared circuits with rank/basis transmission; no quantized synthesis, no approximation (subspace closures untouched) | Exact reconstruction by pivot substitution; rank certificate by GF(256) elimination | Separability collapses n bytes to |T|+|S|−1 basis bytes + descriptor + exceptions |
| M-c3 | Z/256 affine recurrences | Ring Z/256 (zero divisors; odd multipliers invertible; division-free) | Odd-multiplier × constant scan on row/column translates | **OVERLAP**: genfunc rec1 measured the affine-row family as a class-proven exact-fit arm (MNF10 corpus) | Same family, different population and generalization (2D placements, shared systems) — no novelty claimable on rec1-class content | Exact; ambiguity-free | Only where shared 2D systems beat the measured per-row family after accounting |
| M-c4 | Cross-channel linear (RGB) relations | Channel-fiber placements of the same circuit machinery; mod-256 affines | Equality and affine (a·x+b, c odd) scans over channel fibers | HP1-C measured cross-channel features at ~0 conditional info (probability side, closed negative) | Different question: exact algebraic relations between channels, not conditional-info gains; HP1-C cited as the expected-ceiling control | Channels determined from a basis channel where relations are exact | 1/3 to 2/3 of channel bytes determined where relations hold exactly |
| M-c5 | Patch-equality / cross-patch circuits | Distant placements sharing constraint templates (nonlocal supports) | Block-pair placement families; support ≤ 4 with offsets to frozen block shapes | Atlas/template dedup = equality-dictionary reuse (control); MNF9 tokens = local dynamics (control) | Global circuit systems across distant patches (linear structure beyond equality copying); must beat dedup after accounting | Exact; exceptions charged | One template + class indices instead of repeated patch bytes |

Verdicts: M-c1 DISTINCT; M-c2 DISTINCT (nested-control obligation);
M-c3 OVERLAP (control-bearing only); M-c4 DISTINCT (HP1-C ceiling
control mandatory); M-c5 DISTINCT (dedup control mandatory).

### Prior-mechanism reconciliation (lane M)

| Prior disposition | Standing verdict | DP1-M relation | Row verdict |
| --- | --- | --- | --- |
| MED / LOCO spatial prediction (production family; v0.6 second-predictor measured at plane level) | Production; lag measured as control-class mechanism, not shipped via DP1 | M requires exact zero-residual shared circuits; predictors are per-position probabilistic residuals | DISTINCT (controls mandatory: B4/B5/lag) |
| Learned low-rank subspaces (subspace E4/E5: learned quantized bases +131..191%; fixed analytic 5-dir −2.3% vs literals but loses to MED) | CLOSED negative | M proposes no approximation, no learned synthesis; exact finite-field only | Preserved, excluded family |
| Dimensional folding (reindexing never wins; repeat-rule/phase = the measured wins) | CLOSED | M excludes every reindexing transform; no positional reordering appears in any arm | Preserved, excluded family |
| Genfunc discovery (rec1 row recurrence; div2d floor forms; exact-fit classes) | Measured class-proven candidate arms (MNF10 corpus) | Nested families inside M-c2/M-c3 candidate space; reported as controls | Nested-control obligation |
| XM-1 substitution + canon+exceptions | QUALIFIED structured positive (levels 1–2) | Non-linear morphisms ≠ linear circuits; exception-ECONOMICS convention inherited, mechanism not reopened | DISTINCT (control) |
| Shared templates / atlas exact-reference (production default-path win, R2-02) | Production mechanism | M-c5 must beat the dedup control; equality-dictionary reuse is already captured | DISTINCT (control mandatory) |
| MNF9 tokens (retained arm) | Retained research arm | Control on structural content | DISTINCT (control) |
| HP8 dense materialization floor (HP8-R closed) | CLOSED, floor documented | No dense-table candidates in M | Preserved |
| P1/P2/P3, BZ16, C4-A, LTCB | Closed per ledger | Untouched by M (pixel-side; no probability-model or backend mechanisms) | Preserved |
| XM-0 quadtree grammar (structured positive, dyadic-align) | Closed mixed | Distinct object (grammar vs linear system); control where both apply | DISTINCT (control) |

## 2. Lane S — Cellular sheaf theory

### Candidates

| id | Candidate | Foundation | Discovery mechanism | Overlap | Exact distinction | Preservation properties | Reduction source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S-c1 | Tile seam sharing (identity restrictions on shared cells) | Sheaf of sets on a tile complex; H^0 = compatible assignments | Blind discovery of exact seam-sharing adjacency + partition (frozen tile-size candidates) | Patch dedup shares values via dictionary copies; DEC spanning tree shares via stored differences | Overlap EQUALITY restrictions determine shared cells by compatibility, not by dictionary or difference storage; H^0 census counts determined cells exactly | Gluing reconstruction exact; seams transmitted zero times where compatibility determines them | Shared cells eliminated from transmission by compatibility |
| S-c2 | Tile-constant compatibility with affine restrictions | Sheaf with affine restriction maps a·v+b mod 256 on shared fibers | Affine map scan (a ∈ {1,2,3,255}, small b) on adjacent-tile fiber pairs; H^0 census per candidate | Lane-M circuits cover linear relations between CELLS; S restricts between LOCAL DATA (tile values → neighbor fibers), a different incidence structure | Restriction-map structure with per-region-class sharing; gluing algebra (dimension formulas) unmeasured anywhere in the lineage | Exact affine gluing; deterministic decode | One shared map + root value determines region-class fibers |
| S-c3 | Correction algebra (certified-minimal global-section correction) | H^1 = incompatible overlaps; minimal correction to restore a global section | Bounded cardinality search 0..16 with exact compatibility verification; lexicographic tie-break | XM-1 canon+exceptions charges per-fixture exceptions but has no compatibility algebra (no global-consistency condition to satisfy) | Corrections computed as certified-minimal restorations of GLOBAL compatibility — a measured mechanism nowhere tested; corrections charged | Decode = gluing + corrections, exact | Corrections replace whole-region literals only at incompatibility points |

Verdicts: S-c1 DISTINCT (dedup + spanning-tree controls mandatory);
S-c2 DISTINCT; S-c3 DISTINCT (XM-1 exception accounting inherited as
the accounting convention).

### Prior-mechanism reconciliation (lane S)

| Prior disposition | Standing verdict | DP1-S relation | Row verdict |
| --- | --- | --- | --- |
| DEC spanning-tree representation (XM-0: 0/14 both implementations; −49.6% edges but +30.2% reference aggregate) | Mechanism CLOSED (reproduced negative) | RE-RUN as a control arm on the DP1 population; any S claim must beat it | Preserved; control mandatory |
| Discrete harmonic reconstruction (XM-1 XM1-11: solver residual dominates at the frozen budget; closed twice) | CLOSED NEGATIVE | No approximate/PDE-extension construction in any S arm; exact equality/affine restrictions only with charged exact solve time | Preserved; excluded family |
| XM-0 quadtree grammar / XM-1 substitution | Substitution QUALIFIED; grammar mixed | Distinct objects (sheaf gluing ≠ dyadic substitution); controls on tiled content | DISTINCT (controls) |
| Patch dedup / template atlas | Production mechanism (R2-02 default-path win) | S-c1 must beat it after accounting | DISTINCT (control mandatory) |
| Ordinary graph reconstruction | Comparison control (request §5) | Baseline-class control, no standing DP1 claim | Control |
| Lane M circuits (direct sparse linear constraints) | Same population, different lane | Cross-lane rule (protocol §3): shorter complete description charges the win; no double-count | Cross-lane control |
| HP8 dense materialization floor | CLOSED | S solves are bounded exact eliminations over declared domains — no dense materialization | Preserved |
| P1/P2/P3, LTCB, BZ16, C4-A | Closed per ledger | Untouched | Preserved |

## 3. Lane A — Arithmetic tensor geometry

### Candidates

| id | Candidate | Foundation | Discovery mechanism | Overlap | Exact distinction | Preservation properties | Reduction source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A-c1 | Cross-channel affine mod-256 determining relations | Exact integer congruences on the (row, col, channel) cube | Affine scans (±1,±2,±3,±5) over channel fibers and mode pairs; exactness on complete fibers | HP1-C (probability side, negative); P2-A/B (probability-model factorization, closed) | Value-side exact determining relations, not probability deficits; no factorized probability arm permitted | Determined fibers reconstructed from basis fibers; ambiguity charged | Determining relations remove fiber bytes |
| A-c2 | 2-adic residue-class determining relations | Prime-power structure of Z/256; valuation of differences | Mod-2^k (k ≤ 8) residue-class censuses + checkerboard-class scans | None measured (valuations never censused in this lineage) | Pure class census = instrument with zero claimed saving (8-bit conservation); value ONLY where a class relation DETERMINES fibers from others | Residues + lifts transmitted; both charged | Only through determining cross-fiber relations (A06) |
| A-c3 | GF(2)/GF(256) tensor-mode circuits | Field circuits over tensor positions (lane-M machinery with mode-structured placements) | Mode-pair and mode-triple placement scans; cross-modulus ladder | Lane M shares the field+support machinery BY DECLARATION (the distinctness is the tensor-mode structure + moduli compatibility, recorded in A05) | Mode-cube placements (row × column × channel × bit × residue indices) never censused | Exact field reconstruction | Determining tensor-mode relations |
| A-c4 | Mixed-radix / CRT composite | Chinese remainder composition over the modulus ladder {2,4,...,256} ∪ {3,5,7,17,251}; compatibility = validity mod gcd | Compatibility scans across modulus pairs; composite lift reconstruction | None measured (multi-modulus compatibility unmeasured) | Modulus-combination audit with explicit ambiguity accounting (residues + lifts charged); conservation rule enforced (A07) | Unique reconstruction from lifts + exceptions | Only where composite constraints determine fibers |

Verdicts: A-c1 DISTINCT (P2AB/HP1-C ceiling controls mandatory);
A-c2 DISTINCT (instrument rows expected); A-c3 DISTINCT (mode structure
declared; shared machinery with M disclosed); A-c4 DISTINCT.

### Prior-mechanism reconciliation (lane A)

| Prior disposition | Standing verdict | DP1-A relation | Row verdict |
| --- | --- | --- | --- |
| Tensor probability geometry (P2-A/B audit: deficit pool ≤ +373.99 B vs 1,000 B floor; TG4/TG5 entry DENIED; "tensor probability hypothesis CLOSED for the measured production scope") | CLOSED for audited production classes | Probability-side factorized arms BANNED in lane A; any candidate reducing to a probability-model factorization is blocked at A05 | Preserved; binding ban |
| HP8-E/I/R (dense materialization floor; exact-equivalence lessons) | CLOSED | No dense-table construction; congruence instruments are bounded exact scans | Preserved |
| BZ16 Boltzmann / backend-mixture family (integer Boltzmann weighting; zero-repair pressure; native replay never authorized) | CLOSED preserved (records bz16-r1/r2/r2h/i4b/i5/i7) | No backend-mixture mechanism; modulus language must not re-enter model mixtures | Preserved |
| Learned low-rank tensor decomposition / subspace synthesis | CLOSED negative | Excluded: no approximate decomposition, no float synthesis | Excluded family |
| Dimensional reordering (fold probes: reindexing never wins) | CLOSED negative | Excluded: tensorization is a VIEW, never a mechanism; every A arm charges its full description on the unpermuted cube | Excluded family |
| Genfunc rec1/div2d (additive row/2D affine families) | Measured candidate arms | Nested integer-affine controls inside A-c1/A-c3 | Nested-control obligation |
| XM-2 numeration (base-5 route discovery; representational dependence K_{R,B} framework) | CLOSED MIXED with framework preserved | Representation-choice vs modulus-structure discovery: distinct objects; numeration stays control-class | DISTINCT (control) |
| HP1-C cross-channel census | CLOSED negative (probability side) | Ceiling control for A-c1 | Distinct (control) |

## 4. Lane R — Ramanujan arithmetic

### Candidates

| id | Candidate | Foundation | Discovery mechanism | Overlap | Exact distinction | Preservation properties | Reduction source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R-c1 | Ramanujan coprime-period decomposition | c_q(n) = μ(q/(q,n))·φ(q)/φ(q/(q,n)) exact integers; orthogonality of coprime period subspaces | Deflated multi-component scan (depth ≤ 3, q ≤ 256); component descriptors (q, phase, class means) | v0.6 lag arm (T sweep, single period, whole image) = the strongest control; Fourier/autocorrelation = diagnostic comparisons only | Integer-valued multiplicative-period statistic with exact decomposition semantics; claim space = decomposition, discovery cost, and structure single-T lag cannot express | Residual streams exact by construction (y − ŷ mod 256, then residual coding) | Compact per-component descriptors vs generic lag+residual where decomposition wins |
| R-c2 | Windowed-phase periodicity | Periods valid per window with per-window phase; global period broken | Windowed Ramanujan census on frozen partitions + phase discovery | v0.6 measured whole-image lag (phase jumps break it); per-window lag-with-partition = the matched control; CY01 phase-atlas (multi-view stacks) excluded — images here are 2D planes, not stacks | Phase-shifted classes with integer phase descriptors; per-window descriptors charged | Exact residual coding | Phase descriptor vs per-window lag transmission where cheaper |
| R-c3 | Localized arithmetic periodicity | Same statistic localized per region | Region-partition candidates (frozen shapes) with per-region q | Ordinary period detectors (class-mean scan) = control | Detector-efficiency claims only (integer statistic vs sweep cost); wire parity with the ordinary detector required before any novelty claim | Same as R-c2 machinery | Discovery-cost reduction, not wire, unless class means beat lag |

Verdicts: R-c1 DISTINCT (lag control mandatory; single-period content
excluded from novelty by request §7); R-c2 DISTINCT (per-window lag
control mandatory); R-c3 DISTINCT (efficiency-only claims).

### Prior-mechanism reconciliation (lane R)

| Prior disposition | Standing verdict | DP1-R relation | Row verdict |
| --- | --- | --- | --- |
| Periodic structure prediction v0.6 (T ≥ 4 class wins CONFIRMED as mechanism; T = 1 wins are NOT periodic; hybrid predictor DENIED; retention split into format questions) | Measured; control-class mechanism | The lag sweep re-runs as a control on every R fixture; no R novelty from periods lag already codes; the hybrid stays denied | Preserved; control mandatory |
| Riemann geometry family (shear-wrap 0/30; metric-guided traversal; conformal guidance; riemann-array v0.5 — all DENIED) | CLOSED negatives | R proposes no boundary connectivity, no traversal ordering, no conformal machinery — detector statistics on the raster only | Preserved; excluded family |
| XM-1 substitution (Thue–Morse −75.47% class; aperiodic content positive) | QUALIFIED (levels 1–2) | NG-TM = the required aperiodic negative for R06; substitution arm = competing control | Distinct (control) |
| Fold-probe slice-rule / CY01 phase-atlas (structural modes on stacks) | Candidate-pending on stacks, not shipped | 2D-plane scope only; multi-view machinery untouched | Preserved |
| MNF9 tokens / template atlas | Retained/production arms | Competing controls on periodic-template content | Controls |
| P1/P2/P3, BZ16, LTCB, HP8 | Closed per ledger | Untouched | Preserved |

## 5. Lane E — Effective operator mathematics

### Candidates

| id | Candidate | Foundation | Discovery mechanism | Overlap | Exact distinction | Preservation properties | Reduction source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E-c1 | Scale-organized operator families (block differences/phases at 2^k) | Effective-operator view: relevance survives coarse-graining; exact integer block operators | Causal corrector census over scale families (2,4,8,16,32), prequential, permutation controls | HP1 censused DISTANCE-organized features at a single scale; P2-A/B audited partition families (class/lane/run/flat), not scale-block families | Scale-organized census + stability/redundancy analysis absent from the record | Causal = decoder-reproducible by construction (prefix conditioning) | Smaller corrector tables vs any measured gain's model cost |
| E-c2 | Block-position / interaction families | Operator interactions beyond single features | Pair-interaction scans among census survivors only (bounded) | **P2-A/B audited interaction partitions** (cls/lan/run/flat families) — direct overlap risk | Any new partition family must be declared distinct from ALL audited P2AB partitions before running; otherwise control-bearing | Causal, matched-estimator CIs | Interaction tables at exact quantized cell counts (HP2 method) |
| E-c3 | Flatness/equality family beyond HP1b | The one reproducible HP1 census survivor (+5.05–5.11 b/krow, ≈ 0.2% payload) | Stability replication + interaction extensions | **OVERLAP**: HP1-B measured the family; HP2 closed its economics (standalone negative at every precision; installed-codec +132 B/archive) | Control-bearing only; no novelty claimable from re-measurement | Same machinery as HP1/HP2 | None claimed; measured for completeness of the census matrix |

Verdicts: E-c1 DISTINCT (HP1-family controls mandatory); E-c2 OVERLAP
(P2AB-partition control-bearing only; distinctness declaration required
per family); E-c3 OVERLAP (HP1/HP2 closure; control-bearing, no
novelty).

Explicit exclusion: plain Boltzmann/exponential-tilt features of the
local distribution are classified OVERLAP with the HP2 calibration
closure (A2 γ* = 1.0; A3 per-bucket temperature negative in both
directions) and the BZ16 tilt family (closed preserved), and do not run
unless a structurally different tilt DEFINITION passes §3 first.

### Prior-mechanism reconciliation (lane E)

| Prior disposition | Standing verdict | DP1-E relation | Row verdict |
| --- | --- | --- | --- |
| HP1 feature census (spatial/differential/cross-channel/regional/nonlocal noise-level; flatness survivor) | Measured; gate CONDITIONAL PASS at marginal strength | All HP1 families are mandatory controls with HP1's numbers quoted, not re-claimed | Controls mandatory |
| HP2 offline probability correction (standalone net negative at every precision; γ* = 1.0; calibration closed) | FAILED (gate), preserved | E economics must clear the complete-accounting bar; corrector framework inherited | Preserved; bar inherited |
| P2-A/B conditional-deficit audit (pool ≤ +373.99 B = 0.067% vs the 1,000 B floor; partitions' oracle surplus evaporates causally) | CLOSED for the measured production scope | Population scope differs (DP1 synthetic + reference); NOT transferred, cited as prior; interaction families control-bearing | Preserved; scope caveat recorded |
| HP8-E context-mixing equivalence work; EWA/mixture architecture | CLOSED (SIMD-shaped reformulation left open, promotion-authorized-only) | E proposes NO model-architecture change; any probability-model-layer mechanism is blocked | Preserved; binding block |
| BZ16 Boltzmann/exponential-tilt family | CLOSED preserved | Tilt features excluded (see above) | Preserved; binding exclusion |
| LTCB study (KT-o1 gain confirmed; allocation closures; study closed 2026-12-04) | CLOSED | KT-o1 = frozen control estimator; no context-allocation mechanism | Preserved |
| FC1 ID (plug-in census bias-dominated; estimator-invalid; causal/serialized separation complete) | CLOSED INSTRUMENTATION-LIMITED | Estimator discipline inherited verbatim: causal prequential only; plug-in retrospectives support no claim | Preserved; binding rule |
| FC1 RS/CM closures | CLOSED | No adaptive profile; no native-entry claims | Preserved |
| HP9-style firing-surface requirement (P2AB Part 1; TG4/TG5 denied) | Precedent | The §8-E06 firing surface encodes the same lesson | Preserved; encoded |

## 6. Lane C — Cluster algebras

### Candidates

| id | Candidate | Foundation | Discovery mechanism | Overlap | Exact distinction | Preservation properties | Reduction source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C-c1 | GF(256) cross-ratio exchange, c = 1 | Cluster/exchange algebra: x_{i,j}·x_{i−1,j−1} = x_{i−1,j}·x_{i,j−1} ⊕ 1; Laurent-phenomenon integrality obligation at fixture scale | Rule-family scan (frozen d, c) + seed-boundary identification from bytes | Substitution = morphisms on words (no arithmetic); numeration = representation bases; genfunc = additive recurrences/floor forms (no division) | DIVISION-based exchange with field arithmetic — a family never measured in this lineage; zero-denominator validation, bounds and uniqueness explicitly declared and charged | Seed rows/cols = independent values; continuation unique by construction | Seeds + 1-byte rule id vs whole-content transmission |
| C-c2 | Multiplicative exchange, c = 0 | The pure coincidence form x·x' = y·y' (geometric-mean-type structure) | Same machinery, family member declared separately; identifiability witnesses searched (C05) | Same as C-c1 | Distinct family member (different exchange constant changes generation globally); validated independently per the C05/C07 obligations | Same as C-c1 | Same as C-c1 |
| C-c3 | Integer early-abort variant | Integer exchange with declared magnitude bound [0,255], early abort | Same scans over the integer domain declared per fixture | Somos-type integrality obligations | Declared bounded domain; abort rates charged; expected to close quickly — declared honestly | Exact within declared bounds | As above where generation completes |

Verdicts: C-c1 DISTINCT; C-c2 DISTINCT; C-c3 DISTINCT (bounded-domain
declaration; expected-miss disclosure upfront).

### Prior-mechanism reconciliation (lane C)

| Prior disposition | Standing verdict | DP1-C relation | Row verdict |
| --- | --- | --- | --- |
| XM-1 substitution discovery + qualification (strongest mathematical candidate: rule-discoverable, canon+exceptions positive) | QUALIFIED, CLOSED | Mandatory control on structured content; C must beat it where both apply; distinctness (morphism vs arithmetic exchange) recorded | Distinct (control mandatory) |
| XM-2 numerations / return-words (mixed closure; five-part complexity framework; instrumentation limits preserved) | CLOSED MIXED | Identifiability reporting per the five-part framework; numeration stays control-class | Distinct (control) |
| Genfunc rec1/div2d (additive recurrence/floor families) | Measured candidate arms | Nested additive-family control; no division in that family | Nested-control obligation |
| Grammar inference (Frontier C) | UNRESOLVED | C claims no unrestricted rule inference, no absolute minimum generative complexity | Preserved; scope declared |
| MNF9 tokens (local-dynamics arm) | Retained arm | Control | Distinct (control) |
| XM-2 G8 extrapolation positives (exact continuation witnesses) | Preserved as findings | C07's exact-continuation obligation is the same evidence class, new family | Distinct |
| P1/P2/P3, HP8, BZ16, LTCB, FC1 | Closed per ledger | Untouched (pixel-side arithmetic) | Preserved |

## 7. Cross-lane rules (frozen)

- Shared population: every eligible lane examines the same 48 fixtures
  (protocol §6); the lanes' candidate spaces are distinct by §1–§6.
- Same-constraint collisions: charge the complete-description win to
  the shorter description; tie ⇒ both recorded, neither double-counted.
- Lane-boundary examples (pre-declared): a constant-tile grid with
  affine seam columns may be won by S (restriction/correction framing)
  or M (translational circuits) — both arms run, one charges.
- A lane whose only wins are inside another lane's declared family
  scores 0 novelty on those classes (nested-control rule).
- No combined A/S/M mechanism is implemented (protocol §13).

## 8. Standing global rows (apply to all lanes)

| Prior disposition | Standing verdict | DP1 relation |
| --- | --- | --- |
| P1 certified termination (bounded search) | CLOSED, proven | Bounded frozen searches inside budgets; no bounded-search mechanism proposed |
| P2 closed mechanisms / P3 ordering (correctness-qualified, economically unqualified, OFF) | CLOSED | No ordering mechanism; enumeration orders are frozen and wire-neutral |
| Production HOLD / wire parity / v1.17.2 / P3 OFF | Standing | Untouched; research-only Python; no src/ edits |
| Adaptive profiles (R2 adaptive_justified = FALSE) | CLOSED | No adaptive profile of any kind in DP1 |
| 24-bit exact arithmetic and constriction idiom | Standing production constants | Untouched; lanes use their own declared exact domains |

## 9. Literature-only frontier ledger

Separate from experimental lanes. Labels: EST (established result),
PRE (preprint claim), CONJ (conjectural assumption), ORIG (original
hypothesis). Rule: each carried-forward subject must identify a finite,
discrete, computationally testable consequence; conditional results
keep their assumptions labeled; no subject authorizes an experimental
lane by its presence here.

| Subject | Label | Possible finite, discrete, testable consequence | Standing action |
| --- | --- | --- | --- |
| Birch–Swinnerton-Dyer-inspired correspondence and rank | CONJ (BSD itself conjectural) + ORIG (the correspondence) | Torsion/rank invariants of byte-lattice difference structures mod declared moduli (exact, finite) — analysis-only | Ledger only |
| Schanuel-inspired algebraic independence | CONJ (Schanuel) + ORIG (analog) | Algebraic-independence censuses over declared finite fields reduce to linear/matroid machinery (lane-M adjacent by reduction) — distinctness analysis only | Ledger only |
| Number-field completions and arithmetic compatibility | EST (adelic product structure) + ORIG (image correspondence) | CRT-compatibility censuses (lane A's A04 is the discrete shadow) | Ledger only |
| Exotic topology | PRE/EST mixed (case-by-case) | Finite cell-complex invariant censuses (Betti-type counts on tile complexes) — S-adjacent | Ledger only |
| Categorification / category theory | EST (field) + ORIG (application) | Commuting-diagram consistency audits on restriction maps (S-adjacent) | Ledger only |
| Operator algebra | EST (field) | Finite factorization censuses on transition operators of byte Markov chains — probability-adjacent, P2AB ban applies | Ledger only |
| Additional cross-disciplinary discoveries | — | Same rules; appended only by committed amendment | Ledger only |

## 10. Audit maintenance

Rows are frozen at pre-registration. A previously unrecorded candidate
discovered during execution requires a ledger amendment and an audit
row BEFORE it runs. If an executing arm is found to re-pose a closed
mechanism (any row reclassifiable as REOPEN), the arm stops
immediately and the record documents the stop. Distinctness verdicts
are never revised after measurement; post-hoc reclassifications are
recorded as their own disclosed events, never silently.
