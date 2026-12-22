# MNF-DP4 — Distinctness Audit

Static audit performed at pre-registration, per the DP4-00 gate. Each
candidate family must expose a distinct computable consequence beyond
every listed prior mechanism — formally identifiable, not a renaming.

## I. Prior mechanisms that disqualify a candidate

| Prior mechanism | Where recorded | What it covers | DP4 exclusion consequence |
| --- | --- | --- | --- |
| Linear constraint elimination over GF(256) | DP1-A; DP2 census/full_reduce/reconstruct | Hx = b systems, determining sets, banded substitution | F1 is the ring-analogue CONTROL only; GF-linear candidates are reproductions |
| Affine / arithmetic predictors | production src (sub, left, med), DP1-M | order-k lag prediction | any candidate reducing to a·x ⊕ b·y style prediction is excluded |
| Lag recurrences + residual stack | DP1-M, MNF18-R3 | lagw/med/hd/vd families | no recurrence re-parameterization |
| GF(256) exchange mechanisms | DP1-C (exchange grids, zero-fallback) | cluster-exchange relations over the field | DP4-07 must show singular-denominator or ring root-set structure DP1-C lacked |
| Bit-plane coding | XM lineage | per-plane residual planes | DP4-05 must serialize differently from bit-slicing (identity test vs bit-split) |
| Probability tilting / conditional correction | P2AB, P2D, DP3 closure | mixing/tilting/correction of posteriors; class-empirical corrections | DP4's primary object is a decoder-computable admissible-value set, NOT a probability correction; any candidate needing q-mixtures is excluded |
| Dense tensor factorization, vector caching, per-pair parameters | GSE, HP8 closures | low-rank/attention-style representation | excluded from admission |
| Generative / atlas substitution mechanisms | MNF9 | generative reconstruction | excluded |
| Sheaf/rank redundancy economics | DP2 closures | description economics of overlapping constraint systems | cardinality claims require serialized accounting (DP4-03/04 discipline) |

## II. Candidate admission table (frozen at pre-registration)

| Family | Equation shape | Distinct computable consequence | Admission test |
| --- | --- | --- | --- |
| F1 ring-linear | a·x + b·y ≡ c (mod 256) | zero-divisor solution multiplicity (vs GF) | CONTROL: expected to reduce to linear elimination; retained only to quantify the field/ring gap |
| F2 bilinear | x·y ≡ c (mod 256); (x+y)·z ≡ c′ (mod 256) | multiplicative singular structure; root counts driven by factor pairs | identity test: root count vs the pair-factorization count must match exactly; reduces to lookup if charged tables exceed literal bytes |
| F3 degree-2 sparse | x² ⊕ εy² ⊕ ax ⊕ by = c (GF) / (mod 256) | quadratic completion structure; square roots in finite fields/rings | identity test: completion to (x+a/2)² must preserve solution sets exactly (GF: a/2 ∈ GF exists; ring: 2a parity — recorded) |
| F4 congruence hierarchy | solution sets of mod-2^k refinements | branching refinement economics | retirement test vs bit-slicing: if descriptor serialization matches bit-split exactly, retired |
| F5 cross-channel shared quantity | s ≡ q(x₁,x₂), q quadratic/bilinear | joint invariant across channels beyond linear xchan (DP2 measured none) | distinctness gate vs DP2 xchan (linear) — must expose a nonlinear observable |
| F6 singular exchange | exchange equations with singular denominators over rings | root-set branching where DP1-C had unique/zero solutions | literature-only unless the gate passes; root-set semantics mandatory |

## III. Naming-identity rule (carried from DP3-R2)

Renaming an existing mechanism as an effective operator/relation does not
constitute a new mathematical mechanism. Every admitted family carries an
identity probe at execution: if its descriptor serialization, charged
costs and reconstruction behavior equal an excluded mechanism's on
declared controls, it is retired with the reduction recorded — before any
population-wide economics are interpreted.

## IV. Audit verdicts at pre-registration

- F1: admitted as CONTROL (reduction expected and desired).
- F2, F3: admitted as CANDIDATES (distinct computable consequence:
  nonunique root sets with ring-structured multiplicity).
- F4: admitted CANDIDATE with mandatory retirement test vs bit-slicing.
- F5: admitted CANDIDATE with the DP2-xchan linear baseline as gate.
- F6: LITERATURE-ONLY pending the distinctness gate.
- Any new family discovered during blind discovery (DP4-08) enters only
  through this same table with a recorded admission row.
