# MNF-DP2 — DP2-00 distinctness audit

Compiled from the ACTUAL DP1 artifacts, read before this audit was
written: docs/mnf-dp1-protocol.md (§8 lane definitions, §11 gates);
docs/mnf-dp1-record.md (§3 verdicts, §4 DP1-07 tables, §5 priorities,
§6 limits); the ledger ACCEPTED-and-CLOSED entry (commit 0e2f5a4);
research/dp1/evidence/dp1_class_econ.csv and
research/dp1/summary/dp1_verdicts.json. Key measured facts this audit is
reconciled against: S blind 3/3 classes, dev median +55.3%, qual f44
+62.9%, corrections = per-cell exceptions, reference transfer 0.0; M02
exact bases LOSE to the per-window-lag control on f01 (−8.4%) and f13
(−74.7%) while winning f07 (+65.3%) and qual f43 (+53.8%); A16
cross-channel relations exact on constructed content (+52.3% on f03) and
constant-color references, photographic rejection; R20 wire parity with
the lag classifier (nested-control closure); qualification tier
(≥ +5% median, ≥ 1,000 B pool, Level-4 ≥ 15%) met by NO lane.

## 1. Candidate definitions and verdicts (six fields per candidate)

| id | Candidate | Foundation | Discovery mechanism | Overlap with tested mechanisms | Exact distinction | Preservation properties | Reduction source | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| DP2-01 | Constraint-rank census Hx = b | Exact GF(256) elimination; rank/nullity/redundancy/inconsistency of an EXPLICIT, declared system | System-level census instrument (variables, equations, rank, nullity, redundant/inconsistent rows, descriptor cost) | DP1-M's Gaussian elimination + rank certificates (shared machinery); DP1-S's tile-constancy scans touched rank only implicitly | The SYSTEM is the first-class object: redundancy and inconsistency are properties of the joint row set, invisible to any single-section view in the lineage | Partition of variables into determined/free with a verified census; theoretical dof ≠ metered savings (separate ledgers) | None directly — the census is the instrument the value rungs stand on | OVERLAP (control-bearing vs DP1-M) — runs as the instrument layer |
| DP2-02 | Certified determining sets | RREF pivots = determined coordinates; free columns = independent basis; constructive solve | Exact elimination + certificate serialization + INDEPENDENT decode path verifying H·x = b from the transmitted descriptor | DP1-M M06 (basis selection + substitution decode; measured) | DP1-M discovered dependency TEMPLATES; DP2-02 certifies determining sets for a DECLARED system whose rows are themselves billable objects, with scope-limited minimality ("within the fixed system") | Exact; ambiguity-free by construction; certificate = (pivot list, row-space basis) | Fewer transmitted coordinates = nullity bound | DISTINCT-within-scope (claims scoped to the declared system), OVERLAP machinery (control-bearing) |
| DP2-03 | Overlapping-section sheaf compatibility | Joint rank of a system whose rows couple cells across multi-cell OVERLAPS of local sections; H^0/H^1-flavored counting (gluing + obstruction) — exact algebra, no PDE content | Arms A/B/C/D: independent per-section serialization vs compatibility-constrained vs direct-global vs DP1-S control; the joint-rank DIVIDEND = new independent relations from combining sections | DP1-S measured abutting-tile identity/affine restrictions and per-cell corrections (exploratory); atlas/shared templates = equality dictionaries; ordinary graph reconstruction = control class in DP1-S | Multi-cell overlaps + the joint-system accounting + the A/B/C/D equivalence discipline are unmeasured anywhere in the lineage; DP1-S's restrictions were single-cell identity/affine maps on abutting tiles | Exact gluing; decode identical across A/B/C by construction (asserted); corrections carried by DP2-05 coding | Shared overlap cells eliminated; joint-redundant rows eliminated; descriptor locality (B vs C) measured honestly | DISTINCT-pending-evidence (DP1-S arm = mandatory control D) |
| DP2-04 | Constraint redundancy / basis selection | Ranked row set; matroid-style independence of the ROW set (a new object independent of the coordinate basis) | Rank-reduced vs canonical vs cost-aware-greedy row selection, fully charged | DP1-M rank certificates (coordinate basis); DP1-S descriptor amortization | Row-side independence and per-byte selection metadata are unmeasured; the "rank reduction ≠ wire reduction" hazard is EXPLICITLY metered | Exact; deterministic tie-breaks; selection metadata charged | Removing jointly-redundant rows from the wire | OVERLAP (control-bearing vs DP1-M) |
| DP2-05 | Correction economics (syndromes) | Hx = b + e corrected through the CONSTRAINT system: transmit s = P·(H·e) (row-space projection, ≤ r symbols); decode solves Hx = b + lift(s) | Density sweep 0/0.5/2/8/20% with crossover accounting vs per-cell exceptions and vs independent serialization | DP1-S per-cell exceptions; XM-1 canon+exceptions; XM-2 exception economics | Corrections acting on the constraint system itself (syndrome space) are unmeasured anywhere; per-cell streams are the controls | Exact reconstruction preserved: decode recomputes from (H, b + lift(s)) | Sparse e ⇒ sparse syndromes ⇒ compressed correction stream; crossover points measured | DISTINCT |
| DP2-06 | Blind structural discovery (partitions + compat conditions) | Same discovery discipline as DP1-S, extended to multi-cell overlaps and joint systems | Frozen candidate families (partitions {16,24,32} + 8×8 window grids with overlap {1,2}; identity/affine/GF(256) row-affine), ≤ 5,000 candidates, byte-only interface | DP1-S S02 blind partition + affine-restriction discovery (measured, exploratory) | Overlap-condition discovery and joint-system discovery are new search targets; DP1-S's discovery rows run as the nested control | Blind columns separate from known-rule; G7 false-discovery discipline inherited | Same sources as DP2-03/05 | DISTINCT-pending-evidence (nested control mandatory) |
| DP2-07 | Multiscale compatibility | Exact GF(256) scale-coupling rows (coarse cell = exact sum of fine block mod 256); linear statements only | Joint rank with/without scale rows; net accounting of scale descriptors + residuals | Dimensional folding (closed — reordering), learned/low-rank synthesis (closed — approximation), substitution (closed family) | Linear EXACT cross-scale constraints are unmeasured; any reordering/synthesis resemblance = REOPEN on contact | Exact; no approximate intermediate representations exist in any arm | Coarse rows rendering fine coordinates determined | DISTINCT-pending-evidence (REOPEN-on-contact rule armed) |
| DP2-08 | Cross-channel compatibility (GF(256) distinct) | Channel-fiber rows over three SEPARATE arithmetics (GF(256)/Z/mod-256) | Channel-relation scans with DP1-A/M03 census as control; GF(256) affine forms new | DP1-A/M03 measured exact cross-channel determining relations (constructed + constant-color refs); HP1-C measured-zero probability interactions (irrelevant to exact reconstruction, as DP1-A already ruled) | GF(256) channel arithmetic + joint multi-channel systems are unmeasured; plain constant-offset relations are DP1-A's measured object | Exact | Determined channel bytes, GF(256) forms where mod-256 fails | OVERLAP (control-bearing vs DP1-A/M03) |

DP2-09/10/11 are instrument and governance rungs — no mechanism novelty is
claimable through them and none is claimed.

## 2. Prior-mechanism reconciliation (binding rows)

| Prior disposition | Standing verdict | DP2 relation | Action |
| --- | --- | --- | --- |
| DP1-S partition/restriction/corrections (exploratory pass; per-cell corrections; abutting tiles) | Measured exploratory (not qualification-tier) | DP2-03/05/06 extend to overlaps + syndromes + natural census; the DP1-S machinery runs as arm D / nested control on the same fixtures — any DP2 win that does not exceed arm D is arm D's result, not a new mechanism | Control mandatory |
| DP1-M independent bases vs lag prediction (basis loses to lag on f01/f13) | Measured mixed | DP2-01/02/04 inherit the machinery control-bearing; the open question (basis vs lag-head accounting) is carried into DP2-04's cost-aware selection with the lag control charged | Control mandatory |
| DP1-A exact determining relations (constructed wins; reference 0.0) | Measured exploratory | DP2-08 control-bearing; GF(256)-distinct and joint-system content required for novelty | Control mandatory |
| Atlas / shared-template / substitution / generative mechanisms (production + XM closures) | Production + closed | Equality-dictionary reuse and morphism coding are NOT reopened; patch-dedup runs as a baseline arm only | Excluded families stand |
| Low-rank synthesis, dimensional folding, DEC spanning-tree, harmonic reconstruction | CLOSED negatives | Restated bans: no approximate synthesis, no reordering transforms, no spanning-tree difference representation, no PDE-extension content in any arm; DP2-07 arms carry the REOPEN-on-contact tripwire | Excluded families stand |
| HP1-C measured-zero cross-channel probability interactions | Closed (probability side) | Stated explicitly: NOT evidence against exact reconstruction relations (DP1-A reading inherited) | Non-binding for DP2-08 |
| DP1 qualification tier (≥ +5% median, ≥ 1,000 B pool, L4 ≥ +15%, blind qual repro) | Met by NO lane in DP1 | Adopted unchanged for DP2 (operator directive); synthetic and natural populations reported separately | Governance |
| Production HOLD / wire parity / v1.17.2 / P3 OFF | Standing | No src/ changes, no wire tags, no CLI behavior changes anywhere in DP2 | Binding |

## 3. Reject-before-execution rules

- An arm whose measured win does not exceed arm D (DP1-S machinery) on the
  same fixtures records arm D's result as the standing number and closes —
  no re-labeling of DP1-S results as sheaf novelty.
- Plain constant-offset cross-channel relations on constant-color or
  constructed content reproduce DP1-A rows; they charge no novelty.
- Any multiscale arm exhibiting reordering or approximate synthesis
  closes IMMEDIATELY as REOPEN with the fixture/evidence preserved.
- Rank reductions whose serialized wire is not shorter are recorded
  Measured negative for that arm — rank reduction never substitutes for
  wire reduction (meter decides, per DP2-04).
- New audit rows for newly conceived candidates require a ledger amendment
  BEFORE the candidate runs; post-hoc reclassification is a disclosed
  event, never silent.

## 4. Verdict summary

DISTINCT-pending-evidence: DP2-03, DP2-05, DP2-06, DP2-07 (each with its
mandatory control named above). OVERLAP/control-bearing: DP2-01, DP2-02,
DP2-04, DP2-08. Governance: DP2-09/10/11. REOPEN: none proposed; the
on-contact tripwires are armed for DP2-07 and for any arm whose only win
reproduces a measured DP1 mechanism.
