# MNF-DP4 — Population

## Tiers (separated by construction)

1. **Constructed mathematical controls** — deterministic builders with
   committed digests:
   - Reused DP2 AS-1..6 GF(256) linear systems (the LINEAR baseline the
     nonlinear candidates must improve on, at the same serialized
     accounting standard).
   - New F2/F3 ring instances: declared per-instance tuples
     (a, b, c, ε) over 48×48 grids, with exhaustive solution-set
     enumeration as ground truth (DP4-03 census).
   - New F4 congruence-hierarchy instances: mod-2/mod-4 coarse systems
     with recorded refinement trees.
   - Negative controls: NC-1..6 reused from DP3 (independent shuffles,
     misleading near-fit added as NC-8: a relation fitting ≥ 95% of
     positions then diverging), plus NC-7 random-coefficient relations
     (no structure).
2. **Synthetic natural-like qualification** — the DP2 NQP synthesizers,
   labeled qualification controls for constructed families ONLY and
   never as natural-transfer substitutes.
3. **Natural reference applicability** — the DP3 38-fixture population
   (20 reference photos + solid/gradient/repeat/noise/screenshot/blob/
   document/plaid/poster + NQP + censors) reused for development and
   applicability measurement; production comparison drives each
   fixture's own PNG through the real codec on identical content
   (DP2-R4 rule).
4. **Independent natural-image qualification** — frozen before discovery
   or tuning; the DP2-R1 image-usage audit is INHERITED and re-verified
   at materialization; unless a genuinely unused natural-image
   population exists, natural-image qualification is reported
   UNAVAILABLE (never substituted by synthetic data).

## Perturbation densities (frozen)

0%, 0.5%, 2%, 8%, 20% (DP2-05 precedent) across every admitted family,
with the misleading near-fit control fitted at a recorded 95% position
rate before divergence.

## Materialization procedure (execution-side)

At `research/dp4$ python3 dp4_run.py materialize`:
- import order dp1 → dp2 → dp4 with the h.CLOCK/h.EVDIR/h.RAW repoint
  (one fresh clock at research/dp4/.clock.json; never inherited);
- builders verified against committed digests BEFORE any measurement;
- the DP2-R1 audit re-run with evidence rows;
- fixture PNGs + traces per the population table; NQP unused
  cross-check; every fixture accounted including censors.

## Accounting standard

Complete serialized accounting for every arm: relation descriptors,
coefficients, indices, membership signals, exceptions, fallbacks,
metadata — the L_net discipline with L(·) items named per arm. A
relation descriptor larger than the literal bytes it determines is
reported negative at its full cost.
