# MNF-XM-0 — Alternative Mathematical Representations (designated exploratory experiment)

Status: DESIGNATED by operator memo (2026-12-04, post v1.17.2).
Exploratory Python experiment OUTSIDE the repository — no repo files,
production mechanisms, or wire formats modified; production v1.17.2
untouched; production HOLD, P3's separate promotion gate, existing wire
compatibility, and the frozen research ledger stand. This record
preserves the designated experiment and its measured evidence as
reported; the executor ran the probe (artifacts held by the operator:
Python source, CSV table, JSON evidence) and this record does not
claim independent reproduction.

## 1. Design and scope

Three divergent mathematical directions, tested on 14 fixtures
(8 synthetic, 6 reference images), 128×128 8-bit grayscale; all
experimental arms zlib-9 entropy backend; baseline = smallest
serialized result of raw bytes / horizontal / vertical / MED
prediction. Fully charged serialized representations (representation
metadata + residual streams). Exact reconstruction 98/98 across all
arms and baselines.

This isolates the representation question BEFORE Manifold's native
entropy machinery (an explicit scope choice; native pick/coder costs
are not charged here — see §6 limitations).

## 2. Measured results (serialized bytes, per fixture)

| Fixture | Best baseline | Tropical | Substitution | DEC |
| --- | --- | --- | --- | --- |
| Constant | 45 | 49 | **25** | 58 |
| Plane | **99** | 109 | 375 | 100 |
| Tropical minimum | **157** | 584 | 1,627 | 668 |
| Tropical maximum | 187 | **153** | 2,010 | 744 |
| Periodic | 82 | 91 | **37** | 115 |
| Thue–Morse | 159 | 167 | **39** | 299 |
| Fibonacci | **135** | 325 | 633 | 222 |
| Random noise | **16,400** | 16,414 | 34,226 | 20,151 |
| Camera | **8,886** | 11,963 | 22,263 | 11,820 |
| Coins | **11,337** | 13,804 | 28,012 | 14,488 |
| Text image | **10,764** | 11,881 | 26,832 | 14,077 |
| Moon | **7,276** | 8,700 | 17,433 | 10,427 |
| Page | **10,639** | 11,770 | 25,842 | 13,278 |
| Grass | **13,137** | 13,731 | **31,551→31,551** | 16,690 |

Portfolio-wide best-of selection would save ~0.28% (79,303 → 79,084
bytes) — all from synthetic structures.

| Branch | Synthetic wins | Reference wins | Disposition |
| --- | --- | --- | --- |
| Tropical geometry | 1/8 | 0/6 | Narrow positive |
| Substitution theory | 3/8 | 0/6 | Structured positive |
| DEC spanning-tree | 0/8 | 0/6 | Tested mechanism negative |

## 3. Branch verdicts (as measured)

- **XM-TG (tropical envelopes)**: global min/max affine envelopes
  (4-scale greedy plane fitting, fixed-point coefficients, charged
  correction stream). Witness: tropical-maximum fixture 187 → 153 B
  (−18.18%); the minimum-envelope fixture lost badly (584 vs 157 B).
  Reading: discovering the appropriate tropical polynomial is harder
  than encoding it — greedy fitting does not necessarily recover a
  generating expression that exists. Reference images +15.8%
  aggregate. Open directions: tropical factorization, tropical convex
  hulls, max-plus/min-plus factorization, implicit boundary discovery,
  mixed concave/convex piecewise surfaces.
- **XM-QS (substitution / grammar)**: hierarchical quadtree grammar
  discovered by identical-child-block detection at successive scales;
  every unique rule serialized; decoder expands. Witnesses: Constant
  45 → 25 B (−44.4%), Periodic 82 → 37 B (−54.9%), Thue–Morse
  159 → 39 B (−75.47%). Fibonacci failed (135 → 633 B) — the dyadic
  block grammar aligns with Thue–Morse but not variable-length
  substitution structures: the precise limitation is
  substitution-rule alignment; the prototype is a substitution-
  inspired quadtree grammar, not a general quasicrystal encoder.
  Conceptually adjacent to GSE/shared-template results — distinctness
  from those mechanisms is NOT yet established. Open directions:
  symbolic dynamics, combinatorics on words, inflation/deflation,
  aperiodic tiling theory, automata, grammar inference.
- **XM-DEC (spanning-tree gradient representation)**: MST weighted by
  absolute gradient; wire = root + tree mask + selected gradients;
  decode by tree integration. 32,512 gradient edges → 16,383 tree
  edges (−49.61% of edges) yet no fixture improved: the gradient field
  was already redundant relative to the scalar image, and the tree
  description cost more than the removed redundancy (reference
  aggregate +30.2%). The negative applies to the transmitted MST
  representation ONLY: discrete Hodge decomposition, cellular
  cohomology, boundary operators, integrability, and (most
  interesting) discrete harmonic reconstruction remain untested and
  open.

## 4. Cross-branch reading

Three different difficulty kernels: tropical = discovering the right
expression; substitution = identifying the right grammar and
alignment; DEC = finding an independent representation whose
description costs less than the representation it replaces. The
mechanisms investigate representational structure, not Manifold's
saturated probability-model research — consistent with the frozen
ledger's boundary.

## 5. Follow-up priorities (designated, NOT auto-authorized)

1. Generalized substitution-rule discovery (strongest witness).
2. Tropical polynomial discovery (positive witness, limited fitting).
3. Discrete harmonic reconstruction (mechanism distinct from the
   failed spanning-tree encoding).
4. Substitution alignment across scales (addresses Fibonacci).
5. Implicit tropical segmentation.
6. Discrete Hodge decomposition (theoretically interesting,
   unmeasured).

These are possible mathematical investigations (levels 1–2 of the
governing principle: mathematical possibility and compression
applicability). Any codec experiment remains behind separate
authorization with an explicit account of its distinction from
measured mechanisms (levels: per-pair rows, KT-o1 estimator, context
economics — all measured).

## 6. Qualification limitations (preserved)

Initial exploratory Python test, NOT a formal pre-registered Manifold
qualification: the native v1.17.2 encoder was not executed; reference
fixtures were resized grayscale images, not the frozen production
corpus; baselines used conventional predictors + zlib, not Manifold's
winner matrix; reconstruction verified via decoding functions inside
the same Python program with fixed dimensions; no held-out
qualification or independently frozen candidate selection. The
positive witnesses establish mathematical applicability under the
tested conditions, not production competitiveness. Production v1.17.2
untouched; all closures and the frozen research discipline intact.
