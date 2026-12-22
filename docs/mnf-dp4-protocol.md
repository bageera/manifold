# MNF-DP4 — Nonlinear Algebraic Representation and Arithmetic Discovery

## Mission

Investigate whether nonlinear algebraic determining relations, finite-ring
arithmetic, congruence hierarchies and arithmetic invariants permit exact
reconstruction from smaller descriptions than Manifold's existing
representations.

The primary experimental object is a decoder-computable set of admissible
values, not another probability-distribution correction.

This is an isolated mathematical research investigation, not a production
implementation or release candidate.

## Standing constraints

- Preserve Manifold as a lossless Rust codec; no production changes, new
  wire tags or automatic release authorization.
- Preserve production HOLD, wire parity and P3 OFF. Release-state note:
  v1.17.3 was published on the repository lineage on 2026-12-21 by direct
  operator direction (crates.io upload pending the operator's token); its
  codec behavior is byte-identical to v1.17.2. The enforced invariant for
  DP4 is identical to all prior programs: research touches nothing under
  src/ except reading pre-existing committed instruments.
- Preserve every previous research closure (DP1 S/E/A/M/C/R dispositions;
  DP2 sheaf/matroid closures + GF-correction lineage; DP3 effective-
  operator closure incl. the R4 sign-convention reconciliation; GSE, MNF9,
  XM, P2AB/P2D, HP8, MNF18-R3 records).
- Pre-register before measurement and return for execution review.

## Entry discipline

Read the actual committed records: docs/mnf-dp1-record.md (A/M/C/S/E lane
verdicts), docs/mnf-dp2-record.md + the GF(256) arithmetic-domain
correction commit (423fc44 lineage: XOR-sum semantics everywhere),
docs/mnf-dp3-record.md (§3/§3a: sign reconciliation discipline; §7
instrumentation-limited items), docs/mnf-gse-record.md, docs/mnf9-record.md,
the XM bit-plane lineage, P2AB/P2D records, docs/mnf-hp8-record.md and
docs/mnf18-r3-record.md. Reject candidates that merely reproduce linear
constraint elimination, existing affine or arithmetic predictors, lag
recurrences, earlier GF(256) exchange mechanisms, bit-plane coding,
probability tilting or conditional correction, or existing generative
mechanisms. Nonlinear algebraic relations must have a distinct computable
consequence before admission. See docs/mnf-dp4-distinctness.md.

## Arithmetic domains (DP4-01)

Four explicitly compared domains; every identity is verified by exhaustive
byte-domain tests where feasible (2-byte tuples: all 65,536 pairs; 1-byte
squares/powers: all 256 values):

1. **GF(256)** with the established 0x11B polynomial and XOR-sum
   evaluation (the 423fc44 convention; reuse research/dp2/dp2_probes.py
   kernels — no new field arithmetic is written).
2. **Integers modulo 256** — a commutative ring WITH zero divisors
   (16·16 ≡ 0): no unique division; solution sets need not be singleton;
   every claimed uniqueness must be proven per-equation, not assumed.
3. **Congruence rings modulo powers of two** (Z/2^k, k = 1..8): the
   hierarchy used by DP4-05; the exponent of the odd-unit group (2^(k−2)
   for k ≥ 3) is a measured property, not assumed.
4. **Bounded integer arithmetic** where exact modular reasoning is
   augmented by integer bounds for wall-time budgeting only; never mixed
   into transmitted semantics.

Recorded side-by-side per relation: solution cardinalities in each
domain (e.g. x·y ≡ c has exactly 255 solutions in GF(256) for c ≠ 0 but
a measured, nonzero-divisor-dependent count in Z/256) — the field/ring
distinction is quantified, not asserted.

## Rung specifications

### DP4-00 — Distinctness audit (docs/mnf-dp4-distinctness.md)

Static audit at pre-registration + executable identity probes. A family
that survives admission but later reduces to an excluded mechanism
(formally or empirically, by the identity tests) is retired with the
reduction recorded.

### DP4-01 — Arithmetic-domain census (research/dp4/dp4_arith.py)

Exhaustive identity census over the four domains: Frobenius endomorphism
x^2 = x·(bit-split) in GF(256); x^256 = x; the multiplicative group order
(255 over nonzero, verified); distributivity over all 65,536 pairs in
Z/256; x^64 ≡ 1 (mod 256) for every odd x; (x+y)(x−y) ≡ x² − y² (mod 256)
over all pairs; the mixed-domain separation test (GF product vs ring
product differ on a measured fraction of pairs); zero-divisor solution-
census for x·y ≡ 0 and x·y ≡ 16 (mod 256). Deliverable: evidence rows +
declared-constants table.

### DP4-02 — Nonlinear determining relations (bounded family)

A bounded, pre-registered candidate family — F1..F6 defined verbatim in
docs/mnf-dp4-population.md with coefficient bounds frozen BEFORE any
measurement:

- **F1 (ring-linear)**: a·x + b·y ≡ c (mod 256), a,b ∈ Z/256 — the RING
  analogue of DP1-A/DP2 linear systems; admitted only to demonstrate the
  zero-divisor cardinality gap (expected to reduce to linear elimination —
  the CONTROL, not a candidate).
- **F2 (bilinear)**: x·y ≡ c (mod 256) and (x+y)·z ≡ c′ forms; singular
  multiplicative structure.
- **F3 (degree-2 sparse)**: x² + ε·y² + a·x + b·y ≡ c (mod 256), ε ∈ {0,1}
  (GF(256) analogue: x² ⊕ ε·y² ⊕ a·x ⊕ b·y = c over the GF table).
- **F4 (congruence-hierarchy)**: solutions of a coarse congruence
  (mod 2, mod 4) refined to (mod 256) — the DP4-05 machinery applied to
  determining relations.
- **F5 (cross-channel shared quantity)**: s ≡ q(x₁,x₂) joint over channel
  pairs, q from {additive-mixed, bilinear, quadratic} — distinctness vs
  DP2's xchan (linear) is the admission gate.
- **F6 (singular-cluster exchange)**: DP4-07's exchange equations with
  singular denominators over finite rings; literature-only unless the
  distinctness gate passes.

For every relation instance: the equation; decoder-known quantities; the
enumerated admissible solution set; ALL coefficient and relation-
descriptor charges; unique/multiple/nonexistent classification.
Polyfitting that encodes the data in coefficients is excluded: coefficient
description cost is charged at full serialization, and any family whose
net descriptor exceeds the literal bytes it reconstructs is reported as
negative, not hidden in the metadata.

### DP4-03 — Solution-set cardinality census

Per symbol / small tuple: counts of unique, multiple, empty solution
sets; membership-failure counts; the full cardinality distribution;
discovery and description costs. Solution-set reduction alone earns
nothing: the DP4-04 serialized accounting is the only economic reading.

### DP4-04 — Exact solution-index representation

Deterministically ordered solution sets (lexicographic over the natural
order of each domain) with exact rank/unrank reconstruction; explicit
exception handling (membership failure, empty set — each charged);
complete serialized accounting (relation descriptor + index + exceptions
+ fallback); independent reconstruction verification (decoder-side
re-evaluation of every relation). Controls: direct conditional lookup
tables and conventional predictors on identical content. A different
algebraic notation for an equivalent conditional table earns no novelty
credit by itself.

### DP4-05 — Hierarchical congruence refinement

Coarse-congruence solutions refined to stronger congruences, with
branching factor, refinement cost, descriptors and exception accounting
measured. Ordinary bit-plane representations relabeled as p-adic
mechanisms are rejected by construction: the refinement tree's node
costs are compared against the equivalent bit-sliced description, and
the family is retired if the two serialize identically.

### DP4-06 — Algebraic invariants

Shared nonlinear quantities across neighbors, channels or regions. The
invariant must be either derivable from already-decoded information
(derivation cost charged) or explicitly transmitted (value charge).
An invariant that discards distinctions is not lossless without the
recovery information charged; multiplicity and ambiguity accounted.

### DP4-07 — Cluster exchange with singular denominators

Only mechanisms demonstrably distinct from DP1-C. Candidate: nonunique
solution reconstruction for exchange equations over finite rings,
including singular denominators. Requires explicit root-set semantics,
complete branch accounting, and comparison against equivalent direct
modular-equation controls. If the distinctness gate fails, DP4-07 is
retained literature-only.

### DP4-08 — Blind discovery

Candidate families, coefficient bounds, search procedures and discovery
budgets frozen before observation. The detector receives source samples
only; known-rule representation and blind discovery are separately
reported; all selected mathematical parameters charged; successful
algebraic reconstruction distinguished from economical reconstruction.

### DP4-09 — Perturbation and exceptions

Frozen perturbation densities 0%, 0.5%, 2%, 8%, 20% across the
admitted families: random, shuffled, misleading near-fit (fits ≥ 95%
then diverges) and deliberately structured positive controls. Membership
signaling, exceptions and fallback representations are charged; measured
crossover points reported without natural-image generalization claims.

### DP4-10 — Natural-image applicability

Development and applicability measurements reuse the production reference
population (the DP3 38-fixture population.json + deterministic builders;
production comparison drives each fixture's own PNG through the real
codec on identical content — the DP2-R4 rule). An independent
natural-image qualification population is frozen before discovery or
tuning; if unavailable, natural-image qualification is reported
UNAVAILABLE (the DP2-R1 audit is inherited and re-verified at
materialization). Four separated evidence tiers: constructed controls /
synthetic qualification / natural reference applicability / independent
natural-image qualification.

### DP4-11 — Qualification and closure

Inherited DP1 qualification discipline: 100% exact reconstruction;
complete serialized accounting; no accepted false discoveries on
designated negative controls; ≥ 15% median class savings for exploratory
economic claims; ≥ 5% median class savings and ≥ 1,000-byte net class
pool for qualification; inherited Level-4 transfer and blind
qualification requirements with the original meaning of each level
preserved. Encoder wall time, decoder wall time, peak RSS and
mathematical discovery cost measured. Standing 120-second arm deadline
and 3-hour global budget with explicit censoring. No candidate advances
solely because its equations are valid or its solution set is small.

## Evidence hierarchy (inherited)

Known-rule representation < blind discovery < serialized savings on
development < qualification transfer; exploratory vs qualification
economics separated; every serialized claim carries the complete charged
accounting. Preserved verbatim from DP1-11/DP2/DP3.

## Budget and clock discipline

One persisted clock per program (research/dp4/.clock.json; the DP2 lesson
— repoint at import, verify at materialization, never inherit). Arm
deadline 120 s (censored, never silently truncated); global budget 3 h
wall with an explicit censor ledger. Fix-once rule: any instrument defect
invalidates the affected arms with disclosure before re-measurement.

## Deliverables and authorization states

1. Pre-registration (this set): docs/mnf-dp4-protocol.md,
   docs/mnf-dp4-distinctness.md, docs/mnf-dp4-population.md,
   research/dp4/{dp4_arith.py, dp4_probes.py, dp4_run.py, manifest.py}
   + SHA-256 MANIFEST. Self-test evidence (DP4-01 identity census,
   declared constants) returned with the pre-registration.
2. Execution: separately authorized by the operator after review.
3. docs/mnf-dp4-record.md after authorized execution only; then
   MANIFEST regeneration, ledger + CHANGELOG entries, commit and push.
4. No automatic DP5, native implementation or release authorization.
