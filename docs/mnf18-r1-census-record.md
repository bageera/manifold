# MNF18-R1 Production Opportunity Census — closure record

Status: EXECUTED and CLOSED per `docs/mnf18-r1-protocol.md` (pre-registered
2026-12-05; executed same day). Preparation boundaries held: no production
modifications, no wire-format changes, no mechanism prototyping; every
number below is measured on the shipped `v1.17.2`-tree production binary
with byte-exact `manifold verify` on every census wire.

## Budgets (frozen 20 min/rung, 2 h global; deviations reported)

Stages: A decomposition 45 s; B sweep 0.2 s; C profile economics 3,965 s
(**exceeded** the 20-min rung budget — the `--mnf8` arms' exact-generative
search dominates; reported per protocol, not silently truncated); D encode
stage instrument 531.9 s (exceeded); wall re-measurement pass ~3 min.
Census total ≈ 89 min < 2 h global cap.

## Instrument repair (disclosed)

Stage A's first pass recorded invalid encode walls (parent-side
`perf_counter` around `subprocess.run` + `/usr/bin/time -l + capture_output`).
Caught by cross-check against the CLI's own ms field and direct shell
timing (0.02-0.04 s recorded vs 16-24 s real on `synth_4096_lcg`). Fix:
canonical wall = the child-side clock (`/usr/bin/time` `real` footnote,
CLI-ms cross-checked, divergence-gated medians). Stage A walls fully
re-measured (38 fixtures × 3). Stage C/D walls were recorded AFTER the
rewrite... C profile arms keep their recorded walls with the disclosed
variance band: a 6-sample re-check (camera/coins/plaid × balanced/maximum)
landed median deltas ≈ 0.3%-55% (heaviest arm). Wire bytes, RSS and D6
counters are exact integers and unaffected.

## R1-01/04 — wire-byte decomposition (default = shipped MNF5 path)

| class | n | wire B | raw stream | compression delta (wire−header−raw) |
| --- | --- | --- | --- | --- |
| heldout | 5 | 132,007 | 551,891 | −420,004 |
| heldout-photos | 10 | 531,671 | 806,972 | −275,541 |
| large | 2 | 15,701,532 | 63,324,152 | −47,622,668 |
| photos | 10 | 548,098 | 806,680 | −258,822 |
| refs | 6 | 925,779 | 3,165,020 | −2,239,385 |
| synth | 5 | 207,249 | 1,594,612 | −1,387,483 |

Header bytes (format framing) are 24 B/file: 912 B total, ≤2.6% of any
fixture's wire, ≤1% typical — the format-invariant framing floor is
measured immaterial at this population. Per-record pools (MNF5 records,
parser validated by exact stream sums): mode bytes + ref metadata are the
entire per-tile framing; literal vs residual bodies are both n bytes —
the byte economics live inside the compressed payloads (unclassified
buckets stay unclassified per protocol; no mix-wire parser was built).

## R1-02 — constant-field overhead attribution

`testdata/solid_256x256.png`: default wire 875 B = header 24 + payload 851
for a 197,884 B raw stream (payload holds a nearly zero-entropy stream).
Gray synthetic constant sweep: 57 B @32² → 687 B @256² (fixed floor
47.1 B + 0.0098 B/px; both kinds 111.3 B + 0.0114 B/px). The 17 B
external numeration witness stays separately recorded — NOT assumed
attainable in the production format, not counted toward any pool.

## R1-03 — small-image framing economics

Wire = 111.3 B + 0.0114 B/px on the synthetic sweep (solid-only floor
47.1 B + 0.0098 B/px). Overhead dominates payload only below ~5-10 kpx
on constant/gradient content; real small fixtures (largest framing share
measured: moon 2.2%), all under the 5% entry floor.

## R1-05/06 — stage profiling

p1b instrument (912 rows, 6-file cohort): Σt_full 260.8 s; **model loop
259.6 s = 99.5%** of candidate-evaluation wall; prep/seal/walk ≤ 0.2 s
combined. Decode walls (re-measured, 38 fixtures): dominated by the
largest fixture (13.8 s encode / decode medians in `r1_walls.json`).
Measured consequence: encode-stage CPU opportunity = the mix model loop.

## R1-07/08 — profile economics (the census headline)

On the same 36 census fixtures, the shipped-default MNF5 wire is
2,344,804 B; the SAME binary's opt-in profiles emit:

| profile | wire B | Δ vs default | wall Σ | RSS |
| --- | --- | --- | --- | --- |
| `--mnf8=balanced` | 1,422,640 | **−39.3%** | 122.4 s (6.5×) | 115 MB |
| `--mnf8=maximum` | 1,337,519 | **−43.0%** | 790.9 s (42×) | 106 MB |

D6 counters on maximum arms: 4,253 dominated / 355 completed /
576,001,160 mix symbols — the search the wire savings purchase. Large
synthetics: default handles 2048²/4096² (3.5 s / 13.8 s, wires
3,239,972 / 12,461,560 B) while every `--mnf8` arm **exceeds the frozen
300/580 s caps** on 2048² and 4096² (4096² maximum frozen-skipped,
disclosed pre-existing) — the profiles carry an unconditional
exact-generative (MNF9) search arm whose cost explodes with size.

## R1-09 — resources

Peak RSS ≤ 115 MB across all small-fixture arms (both profiles, decode
inclusive); large-image caps 2.5 GB untested on profile arms (cap-bound
above); decode RSS medians in `r1_walls.json`. No transient-memory
anomaly measurable with the frozen instrumentation.

## R1-10 — measured opportunity ranking (frozen entry floor: ≥5% aggregate
on a frozen class AND ≥1,000 B net pool)

1. **Opt-in profile wire pool (PASSES the floor):** 922,164 B (39.3%) on
   the 36-fixture population; 43.0% under `maximum`. Measured cost:
   6.5×-42× encode wall (99.5% model-loop), large-image cap failures,
   and this is an EXISTING opt-in feature — the scope question is
   whether the shipped default should select MNF8 profiles, i.e. a
   production-content decision this census does not authorize.
2. **Model-loop CPU (candidate for any profile-default scope):** the
   99.5%-of-wall mix model loop is the measured target if profile
   defaulting is ever proposed; no mechanism prototyped.
3. **Format framing / small-image floor:** measured immaterial (≤2.6%
   worst case) — below the entry floor on every class → no entry.
4. **Constant-field:** degenerate exception, separately recorded; no
   production-format pathway measured → no entry.

## R1-11 — dispositions

- No framing/format-representation opportunity above the frozen floor:
  the "format overhead" bucket is measured immaterial on this population.
- The census's dominant measured fact is that Manifold's better encoder
  already ships opt-in (`--mnf8`): the opportunity is a DEFAULT-SELECTION
  question with a measured CPU price, returned for the separate
  v1.18.x scope authorization. This record authorizes nothing.
- Maximum-profile >300/580 s on large images: disclosed pre-existing
  profile behavior (matches the R0 P3 disclosure), never a P3 regression.
- Instrument failures were caught and reported (wall clock), the affected
  columns re-measured; abort conditions never fired (all wire digests
  stable, verify PASS 100%, zero false-elimination signals, no source
  edits during the census).

## Artifacts

`research/r1/`: r1_driver.py (stages/prep/selfcheck), r1_walls.py (wall
re-measurement + stage-C sample check), r1_record.py (R1-09/10
aggregation), r1_sections.json, r1_sweep.json, r1_profiles.json(+jsonl),
r1_walls.json, r1_stagec_check.json, r1_p1b.csv, r1_summary.json,
r1_opportunities.csv, r1_census_summary.md, MANIFEST.md (SHA-256 each).
Production HOLD; wire parity; XM-0..2, LTCB, P3 and all closures intact.
