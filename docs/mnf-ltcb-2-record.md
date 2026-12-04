# MNF-LTCB-2 conditional information census verdict record

Protocol pre-registered before execution:
`docs/mnf-ltcb-2-protocol.md` (authorizing memo: 2026-12-04, LTCB-1
acceptance). Discovery-only; research track; isolated and test-only
(`tests/ltcb_2_census.rs`: std + constriction only; the census builds
NO encoder). Research HOLD; production isolation untouched throughout
— all image-track closures and P3's separately gated promotion
decision stand.

**UP FRONT: the pre-registered economic entry threshold is MET on all
three conditions (measured, reproducible), so LTCB-2 CLOSES POSITIVE
and a subsequent selective-context-modeling rung (LTCB-3) is
authorized — gated at its own execution by actual serialized savings.
The matched Laplace-o1 vs KT-o1 contrast on the newly frozen
qualification population confirms the LTCB-1 improvement as the
ESTIMATOR (−3.2%…−7.9% at the same order). The census distributions
below quantify exactly where a selective model could recover cost —
and how much is actually at stake.**

## 1. Census (order-1 walk; KT closed form; mirrored accounting)

| file (dev) | causal b/sym | oracle b/sym | surplus b/sym | young Σ<8 | fresh-8b share | occupied o1 |
| --- | --- | --- | --- | --- | --- | --- |
| LICENSE | 6.512 | 5.203 | 1.309 | 33.8% | 36.5% | 59 |
| Cargo.toml | 6.022 | 4.772 | 1.251 | 25.4% | 29.3% | 62 |
| ltcb0-protocol | 5.637 | 4.608 | 1.028 | 16.0% | 19.8% | 77 |
| README.md | 4.864 | 4.194 | 0.670 | 4.7% | 9.9% | 104 |
| CHANGELOG.md | 4.208 | 3.981 | 0.227 | 0.7% | 4.7% | 128 |

Qualification population (frozen CPython stdlib sources; measured
once for the threshold): qual-ast 0.418, qual-fnmatch 0.736,
qual-site 0.458 b/sym surplus.

Retrospective-oracle vs causal-prequential separation preserved
throughout: the oracle is the SAME estimator's final table — a
diagnostic ceiling, not an achievable bound.

## 2. Zero-information controls (measured)

- Random 64 KiB (fixed-seed): KT-o1 prequential **8.2614 b/sym** —
  the +0.26 b/sym above the true 8.0 is the estimator's own
  adaptation overhead on iid data (a measured control finding: even a
  zero-information source carries KT's learning cost at K=256 cells).
  Constant 64 KiB: **0.0206 b/sym**. Both within the sanctioned
  sanity bands; no spurious refinement signal.

## 3. Matched contrast (held-out attribution repair)

Both arms measured on the NEWLY frozen qualification population
(qual-ast 25,479 B; qual-fnmatch 6,791 B; qual-site 25,768 B, SHA-256
recorded; the LTCB-1 held-out set was not reused and performed no
selection):

| file | KT-o1 b/sym | LAP-o1 b/sym | Δ |
| --- | --- | --- | --- |
| qual-ast | 3.846 | 4.096 | −6.1% |
| qual-fnmatch | 4.319 | 4.690 | −7.9% |
| qual-site | 4.024 | 4.291 | −6.2% |

(Development matched contrast: −3.2%…−7.0%, same-order.) The LTCB-1
improvement is attribution-confirmed as the estimator, not the order.

## 4. The threshold (pre-registered §0) — measured

1. **Size**: qualification surplus mean **0.5374 b/sym** (≥ 0.30 ✓),
   min **0.4178** (≥ 0.15 ✓) — every qualification file positive.
2. **Concentration**: the top-20 surplus contexts cover
   **73.8%…87.0%** of o1+ symbol visits per development file (≥ 20% ✓;
   e.g. qual-ast 87.0%, CHANGELOG 77.7%).
3. **Stability**: top-20 L1 drift **0.074–0.173** (< 0.5 ✓; the top
   contexts are stationary — the drift meter's half-visit snapshot
   measured after the initial-pass bug was fixed and disclosed).

All three conditions hold ⇒ per the protocol, a selective
context-modeling rung (LTCB-3) AUTHORIZED at the design level, gated
at LTCB-3's own execution by actual serialized savings.

## 5. Where the opportunity lives (refinement diagnostics)

- The surplus concentrates in SMALL-file and young-context regimes:
  33.8% of LICENSE's symbols flow through Σ<8 contexts, paying the
  exact-8-bit fresh-context cost; the same regime is where
  fragmentation is highest (mean young-context Σ ≈ 1–7).
- The dense o2 sub-contexts inside rich o1 parents (the within-context
  refinement diagnostic, retrospective): LICENSE's densest o2
  contexts show H(b|ctx2) 0.985–3.822 b vs the file's ~6.5 b/sym
  causal cost — real sub-context information exists where visits
  concentrate; o2 occupancy remains ≤ 4.2% (LTCB-1), so any refinement
  must be selective (the opportunity list's visit-weighted ranking).
- Cost accounting completeness: per-file per-context rows, ranked
  surplus tables, drift columns, and the matched contrasts are in the
  committed CSV; external-tool sizes were not part of this rung's
  attribution.

## 6. Dispositions and consequences

1. **LTCB-2 CLOSED POSITIVE on measured evidence**; LTCB-3
   (selective context modeling) AUTHORIZED as a design rung, with its
   own pre-registration required and promotion judged strictly by
   actual serialized savings.
2. The LTCB-1 incumbent (plain KT-o1) remains the frozen research
   incumbent; nothing from the failed arms is reopened; higher orders,
   dictionaries, structural transforms, tensor models, and enwik8
   remain UNAUTHORIZED.
3. Text-track evidence stays non-transferable in both directions;
   image-track closures and P3's promotion gate untouched; production
   HOLD; no wire or release changes.
4. Artifacts: `research/results/ltcb2/` (gitignored) — `census.log`,
   `ltcb2.csv`. Instrument: `tests/ltcb_2_census.rs` (committed,
   test-only).
