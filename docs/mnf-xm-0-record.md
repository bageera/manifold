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

## 7. Independently generated artifacts (2026-12-04, per the
artifact-preservation authorization)

The original memo artifacts were NOT located on this machine (externally
held). Under the artifact-preservation-only authorization, a NEW,
stdlib-only Python implementation of XM-0 was generated in
`research/xm0/` — it is NOT a re-run of the operator's probe, and no
numbers below are merged with §2's externally reported table.

Artifacts + SHA-256 (see `research/xm0/MANIFEST.md` for the full
manifest, provenance, dependencies and reproduction instructions):

| artifact | sha256 |
| --- | --- |
| xm0_probe.py | 4d8a5d41709ea536738f2ba5a47b6e25a342d9c92f18ba7e9892dc2049c58293 |
| xm0_results.csv | 42cd286f3d05ce055717ecfaae77bada03d5f001342984a9610d777e4f264dc7 |
| xm0_results.json | 91ffee03ab3c9a824a59e07facf43eb95c608b524358718d4ad330611a3a3355 |
| xm0_results MANIFEST.md | 3a3727aff7f579065c78b66856972a6ca7985d89f81a75dcebc946cbdae0f680 |

- Dependencies: Python 3 stdlib ONLY (PNG chunk/inflate/filter decoding,
  ITU-R 601 luma, box-average 128×128 downscale, varints, Kruskal MST
  implemented in-probe). Reference fixtures fetched from
  scikit-image/scikit-image at tag v0.25.0 (per-URL SHA-256 in the
  JSON) and cached under `research/xm0/fixtures/`.
- Verification: exact reconstruction asserted for every arm of every
  fixture (98/98 = 14 fixtures × 7 arms) — this implementation's own
  decode mirrors.
- Fixture generators disclosed with fixed seeds in the JSON
  (`synthetic_generators`); my synthetic fixtures use different seeds/
  constructions than the memo's, so byte equality with §2 is neither
  expected nor claimed — the comparison target is the qualitative
  disposition pattern.

### Independently measured results (`independent_implementation_bytes`)

| fixture | best base | tropical | grammar | dec |
| --- | --- | --- | --- | --- |
| camera | 9,478 | 11,675 | 24,437 | 11,193 |
| coins | 11,734 | 14,996 | 29,932 | 13,582 |
| constant | 44 | 47 | 31 | 85 |
| fibonacci | 198 | 217 | 225 | 555 |
| grass | 13,954 | 15,364 | 30,245 | 15,977 |
| moon | 8,400 | 10,694 | 20,073 | 10,053 |
| page | 10,839 | 12,073 | 27,528 | 12,802 |
| periodic | 74 | 129 | 44 | 134 |
| plane | 194 | 746 | 1,588 | 513 |
| random-noise | 16,399 | 16,444 | 34,439 | 21,682 |
| text | 10,944 | 12,289 | 26,493 | 13,187 |
| thue-morse | 158 | 183 | 67 | 310 |
| tropical-maximum | 344 | 892 | 2,624 | 428 |
| tropical-minimum | 914 | 2,781 | 9,938 | 2,062 |

### Reproduction verdicts (independent implementation, reported separately)

- **Substitution theory: structured positive QUALITATIVELY
  REPRODUCED** — Thue–Morse 158 → 67 B (−57.6%), Periodic 86 → 44 B,
  Constant 44 → 31 B; Fibonacci still negative (198 → 225 B: the
  dyadic-alignment limitation reproduces); reference images 0/6
  (no transfer, as externally reported).
- **Tropical: narrow positive NOT reproduced under this
  implementation's greedy fitting** (0/14; e.g. my tropical-maximum
  fixture 344 → 892 B). This is CONSISTENT with the memo's own
  conclusion — greedy plane fitting does not recover generating
  expressions even when they exist — and it reinforces that the open
  question is tropical polynomial DISCOVERY, not envelope encoding.
  The memo's −18.18% witness remains externally reported only.
- **DEC spanning-tree: negative REPRODUCED** on every fixture
  (reference aggregate ≈ +10–25%); the MST mechanism's cost problem is
  implementation-robust, leaving the broader DEC mathematics (harmonic
  reconstruction, Hodge, cohomology) as the open thread.

### Boundary

`research/` and `docs/` are excluded from the published crate contents
(`Cargo.toml` package exclude; verified: `research` count = 0 in the
repackaged crate) — the artifacts stay outside the production build,
crate contents, and codec surface. This authorization covers artifact
preservation only: no further mathematical experiments, no Rust
migration, no production promotion.

## 8. Acceptance and standing verdicts (2026-12-04, two implementations)

MNF-XM-0 accepted with the preservation authorization. The evidence now
spans two independent implementations; the standing verdicts:

| Branch | Original | Independent | Standing |
| --- | --- | --- | --- |
| Tropical geometry | 1/14 wins | 0/14 wins | Positive witness UNREPLICATED; empirical confidence downgraded; subject of interest = inverse tropical geometry / polynomial discovery |
| Substitution theory | 3/14 wins | 3/14 wins | Structured positive REPRODUCED (strongest reproducible witness) |
| DEC spanning-tree | 0/14 wins | 0/14 wins | CLOSED; broader DEC mathematics open (discrete harmonic reconstruction is the highlighted unexplored mechanism) |
| Reference transfer | 0/6 | 0/6 | None |
| Exact reconstruction | 98/98 | 98/98 | Reproduced |

- Independent implementations strengthen the QUALITATIVE findings
  without implying numerical reproduction; provenance separation
  (§2 external vs §7 independent) is permanent in this record.
- Substitution redirection: symbolic dynamics, combinatorics on
  words (addressing non-dyadic recursive structures), automatic/morphic
  sequences, substitution matrices, formal language theory, aperiodic
  tiling theory — how short recursive descriptions can exist without
  conventional repetition, independently of a spatial partition.
- Revised literature-exploration order (not an experimental backlog):
  1 symbolic dynamics & substitution theory, 2 combinatorics on words,
  3 discrete harmonic analysis, 4 inverse tropical geometry, 5 finite
  group representation theory, 6 algebraic topology.
- Repository disposition: preservation pattern complete (probe +
  manifests + provenance + crate-content exclusion); no further
  repository work designated. Research-only; production HOLD; v1.17.2
  wire compatibility, all previous closures and the
  separate-authorization requirement unchanged.
