# MNF18-R1 Production Opportunity Census — measured summary

Caps frozen before measurement: frozen before measurement (protocol 2026-12-05)

Budgets: stage A 45 s, B 0.2 s, C 3,965 s (EXCEEDED the frozen 20-min rung budget — reported per protocol), D 531.9 s (exceeded), wall re-measurement pass ~3 min; census total ≈ 89 min < 2 h global.
Wall instrument: stage-A walls re-measured on the child-side clock (`real` + CLI-ms, divergence-gated) after the parent-side clock defect; stage-C profile arms keep their recorded walls with the disclosed run-to-run variance band (6-sample re-check max Δ≈55% on the heaviest arm).

## Wire populations (default MNF5 incumbent + profile variants)

| class | n | wire B | raw stream | compression delta (wire−header−raw) |
| --- | --- | --- | --- | --- |
| heldout | 5 | 132,007 | 551,891 | -420,004 |
| heldout-photos | 10 | 531,671 | 806,972 | -275,541 |
| large | 2 | 15,701,532 | 63,324,152 | -47,622,668 |
| photos | 10 | 548,098 | 806,680 | -258,822 |
| refs | 6 | 925,779 | 3,165,020 | -2,239,385 |
| synth | 5 | 207,249 | 1,594,612 | -1,387,483 |

Total default-wire bytes 18,046,336 over 23,271,872 px (38 fixtures); header bytes 912.

## R1-02 constant field (solid_256x256, plus the gray synthetic)

default wire 875 B = header 24 + payload 851; raw stream 197884; compression delta (wire − header − raw) -197033. The degenerate external witness stays separately recorded (17 B numeration); NOT a production-format target. Sweep: solid_32 57 B; solid_48 70 B; solid_64 87 B; solid_96 137 B; solid_128 207 B; solid_192 407 B; solid_256 687 B

## R1-03 framing floor (synthetic sweep regression)

wire = 111.3 + 0.0114 B/px (solid+gradient gray); solid-only floor 47.1 + 0.0098 B/px.

## R1-07/R1-08 profile economics (36 small fixtures; profile-vs-shipped-default on the same fixtures)

- balanced: n=36, wire Σ 1,422,640 B (-39.3% vs shipped-default 2,344,804 B), wall Σ 122.4 s (shipped-default wall Σ 18.8 s), RSS median-max 115 MB, d6 dominated 0 / completed 0 / mix symbols 0
- maximum: n=36, wire Σ 1,337,519 B (-43.0% vs shipped-default 2,344,804 B), wall Σ 790.9 s (shipped-default wall Σ 18.8 s), RSS median-max 106 MB, d6 dominated 4,253 / completed 355 / mix symbols 576,001,160
- large synthetics: synth_2048_lcg: balanced exceeded-frozen-300s-cap; maximum exceeded-frozen-300s-cap; synth_4096_lcg: balanced exceeded-frozen-580s-cap; maximum skipped-frozen-4096-maximum-timeout

## R1-05 encode-stage decomposition (p1b instrument, 6-file frozen cohort; instrument columns µs, reported s)

912 instrument rows; Σt_full 260.8 s; model loop 259.6 s (99.5% of candidate-eval wall); prep 0.00 s; seal 0.00 s; walk_excl 0.11 s


## R1-10 top framing-dominated fixtures

| fixture | wire B | framing B | share |
| --- | --- | --- | --- |
| synth_4096_lcg | 12,461,560 | 327700 | 2.6% |
| synth_2048_lcg | 3,239,972 | 81940 | 2.5% |
| grass | 331,384 | 1068 | 0.3% |
| camera | 235,709 | 1240 | 0.5% |
| noise_256x256 | 196,929 | 280 | 0.1% |
| coins | 128,404 | 696 | 0.5% |
| plaid_192 | 107,554 | 596 | 0.6% |
| slate_224x160_s900008 | 82,719 | 640 | 0.8% |
| moon | 82,499 | 1808 | 2.2% |
| text | 76,644 | 348 | 0.5% |
| dusk_224x160_s3100002 | 75,316 | 708 | 0.9% |
| page | 71,139 | 452 | 0.6% |

Full ranking: r1_opportunities.csv. Artifacts digests in MANIFEST.md.
