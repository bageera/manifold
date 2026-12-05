# MNF18-R2 Profile Economics and Bounded Search — closure record

Executed per docs/mnf18-r2-protocol.md (frozen 2026-12-05; executed
same day). Census stage times: A 2,210.9 s (EXCEEDED the 20-min rung
budget — in-flight capped runs; disclosed), B 1.2 s, E 281.8 s,
D 532.8 s, F 39.0 s, G 652.5 s; total ≈ 62 min < 2 h global.
All walls child-side (`real` + CLI-ms divergence gate); per-fixture
JSONL with resume; censoring explicit.

## R2-00 population/binary

36/36 real-fixture default wires reproduce R0's recorded digests byte-exact; R1 wire sizes reproduce 38/38. The two LCG synthetic fixtures are self-consistent with the R1-committed generator (R0's deleted /tmp vintage differed — population-implementation note, not drift).

## R2-01 family attribution (per-class wire, default vs profiles)

| class | n | default B | balanced B | maximum B | bal wall Σ | max wall Σ | MNF9 picks |
| --- | --- | --- | --- | --- | --- | --- | --- |
| heldout | 5 | 132,007 | 30,004 | 29,324 | 15.2 s | 68.8 s | 0 |
| heldout-photos | 10 | 531,671 | 291,527 | 261,492 | 22.4 s | 159.3 s | 0 |
| large | 2 | 15,701,532 | 0 | 0 | 0.0 s | 0.0 s | 0 |
| photos | 10 | 548,098 | 313,090 | 279,512 | 19.5 s | 146.5 s | 0 |
| refs | 6 | 925,779 | 589,849 | 569,216 | 61.7 s | 421.7 s | 0 |
| synth | 5 | 207,249 | 198,170 | 197,975 | 8.1 s | 59.7 s | 2 |

Maximum-backend family frequency over the census: {"backend=1 planar=False zstd=False": 5, "backend=1 planar=True zstd=False": 2, "backend=7 planar=False zstd=False": 7, "backend=7 planar=True zstd=False": 22}. MNF9 picks 2 (the unconditional exact-generative arm wins these).

## R2-02 portfolio ablation (existing CLI forms only, 8-fixture cohort)

| arm | n | wire Σ | Δ vs atlas-on | avg wall s |
| --- | --- | --- | --- | --- |
| atlas | 8 | 678,916 | 0.0% | 0.066 |
| noatlas | 8 | 896,379 | 32.03% | 0.015 |
| noatlas_geom | 8 | 896,379 | 32.03% | 0.015 |

MNF9 arm: not-ablable by existing instruments (reported, never hacked). Incremental chain default→balanced→maximum carries the R1/R2 wire and wall deltas per fixture (r2_attr.json).

## R2-03 MNF9 search economics

2 picks; the [mnf9] line reports the exact-rule wire vs the mnf8 arm per fixture (r2_attr.json); MNF9-arm wall cost is attributable only as the balanced-vs-default whole-run delta (controlled comparison, R1-classified limitation) and via the large-image cap behavior below.

## R2-04 model-loop and candidate-evaluation costs

912 instrument rows (1 pass; the ≥3-repetition plan was censored by the 20-min rung budget — disclosed): Σt_full 261.5 s; model loop 261.0 s = 99.8%; prep 0.0 s; seal 0.0 s; walk_excl 0.1 s; model_calls 3,338,466,553,135,704,885,316.

## R2-05 bounded-search retention (byte-equality gate)

PASS 6/8 fixtures (gradient_320x240, noise_256x256, repeat_256x256, screenshot_640x400, solid_256x256, plaid_192); CENSORED 2 (coins, camera — oracle arm exceeded its wall window); mismatches 0. Bounded-vs-exhaustive wall saving measured on the passes: 186.8 s.

## R2-06 large-image scalability (explicit censoring)

- synth_2048_lcg: default 3,239,972 B / 3.7 s; balanced carried-from-R1-cap-censored; maximum carried-from-R1-cap-censored
- synth_4096_lcg: default 12,461,560 B / 14.1 s; balanced carried-from-R1-cap-censored; maximum carried-from-R1-cap-censored

## R2-07 Pareto frontier and dominance

Per-fixture frontier points live in r2_frontier.csv. Aggregate frontier on the 36 small fixtures: default (wire 2,344,804 B, wall 18.8 s), balanced (wire −39.3%, wall 6.5×), maximum (wire −43.0%, wall 42×) — balanced dominates maximum for any wall-weighted cost function at its wire price; maximum is the wire-optimality edge. Large images: default dominates everything (profiles cap-exceed).

## R2-08 feasibility verdict (five pre-registered gates)

- (a) retention: PASS — 6/8 byte-identical winners vs the exhaustive oracle; 2 heavy fixtures censored at the rung budget (camera, coins); zero mismatches → PASS
- (b) wall reduction ≥2× vs maximum: measured 6.74× → PASS
- (c) wire within +2.0% of maximum: balanced 6.36% above on the 36 small fixtures → FAIL
- (d) marginal ≥50 B/s per class (balanced→maximum): {"synth": -3.8, "photos": -264.6, "heldout": -12.7, "heldout-photos": -219.5, "refs": -57.3, "all": -116.8} → FAIL; per-class optimum {'synth': 'balanced', 'photos': 'balanced', 'heldout': 'balanced', 'heldout-photos': 'balanced', 'refs': 'balanced', 'all': 'balanced'}
- (e) large-image caps: FAIL for every mnf8 arm as shipped: both balanced and maximum cap-exceed on 2048^2/4096^2 (unconditional MNF9 exact-generative arm); only the shipped default stays inside the caps at scale → FAIL

VERDICT: adaptive_justified = False. Feasibility against maximum is DISTINCT from eligibility for shipped-default promotion: nothing here promotes any default.

## R2-09/R2-10 resources + wall validation

RSS ≤ 115 MB across measured arms; wall validation: 3/3 sample triples pass the divergence gate (camera:ok, coins:ok, plaid_192:ok).

## R2-11 dispositions and ranked recommendations


Measured closure: **no candidate earns implementation entry under the
frozen gates** (the anticipated possibility realized). Gate-by-gate:
(a) retention PASS (6/8 byte-identity, 2 censored, 0 mismatches); (b)
balanced cuts maximum's wall 6.74x (PASS); (c) balanced's wire sits
6.36% above maximum — above the frozen +2.0% allowance (FAIL); (d)
maximum's marginal bytes earn NEGATIVE B/s in every class (−3.8 to
−264.6; the extra 42x→6.7x wall never pays) → every class optimum is
balanced (FAIL for maximum-leaning adaptivity); (e) large-image caps
FAIL for every mnf8 arm as shipped (unconditional MNF9 exact-generative
arm). adaptive_justified = False.

Ranked recommendations (returned for separate implementation
authorization; nothing authorized here):

1. NO adaptive-profile implementation — the frozen gates measure no
   economically practical adaptive profile (c+d+e fail together).
2. The remaining measured wire opportunity is unchanged from R1: the
   shipped-default MNF5 path leaves 39.3% on the table vs the SAME
   binary's balanced profile — but balanced's wall is 6.5x the default
   and its model loop is 99.5% of candidate-eval wall (R2-04, 1 p1b
   pass, 3,338,466,553,135,704,885,316 model_calls). Any economically practical default-profile
   story runs THROUGH a model-loop cost reduction first; that is a
   native optimization requiring separate implementation authorization
   with this R2 evidence attached.
3. NO search-ordering work (P3 ordering stays closed); MNF9 arm gating
   per size would likewise be a search-policy change for the separate
   authorization (measured large-image blocker here).
4. NO container-framing, constant-field or small-image work (measured
   immaterial, excluded by memo).
5. Intended v1.18.0 objective stands open: computational practicality
   of existing compression — the measured prerequisites (model-loop
   share, bounded-search retention, marginal economics) are now on
   record for the scope decision.

Production HOLD; wire parity; verify PASS 100% on every R2 wire; all
closures intact. Feasibility against maximum is distinct from
eligibility for shipped-default promotion: nothing here promotes any
default.

