# MNF17-P3 search-composition qualification verdict record

Protocol pre-registered before execution: `docs/mnf17-p3-protocol.md`
(opened per the P2 acceptance memo; composition only — no probability
models, arithmetic, wire formats, or winner-selection semantics
changed). Research only; production HOLD. Instruments:
`mnf8::mnf17_p3::p3_composition` (env-gated `#[ignore]`; the committed
P2-C census instrument reused for P3-1a). Production paths untouched.

**UP FRONT: all pre-registered gates PASS (winner + wire identity, zero
false eliminations, determinism, native wall improvement, RSS matched).
The measured composition opportunity at corpus scale is +4.72pp of
certified would-be mix symbol work (30.04% → 34.76%) and −6.8%
mix-phase wall — materially smaller than the cross-population
41.5%↔65.3% headline implied. The 65.348% P2-C number bit-reproduced
(same build, 239,260,400 mix symbols) but is a census-cohort
population artifact: it does not translate to corpus scale. No
production promotion; census certification rates alone do not
authorize promotion. MNF17-P3 CLOSED.**

## 1. P3-1 reproduction (matched native conditions, one build)

- P2-C census re-run: D0@256 cohort share = **65.348%**, cohort mix
  symbols = **239,260,400** — both bit-identical to the frozen record
  (`research/results/p3/p2c-census.csv` vs the recorded p2c artifacts).
- The shipped production pick order measured over the SAME cohort
  (matched Regime A): certified share **63.90%**, D3 research order
  (matched Regime B): **65.53%** (within 0.2% of the census method's
  65.348%). On this population the composition gap is **+1.6pp**.
- Corpus-scale (22 corpus.lock traces; the same `p3_composition`
  instrument):
  would-be mix symbols **326,484,096**; shipped order **30.04%**
  certified; D3 order **34.76%**. The cross-population 41.5%↔65.3%
  pair does NOT reproduce as a matched gap at any level:
  the corpus population's regime pair is 30.0↔34.8, and the 65.3%
  belongs to the fixture-cohort population (the D6-era 41.5% corpus
  figure reflects an earlier corpus.lock population).

## 2. Native gates (per protocol §Gates)

| gate | result |
| --- | --- |
| G1 identity | winner (size, rank) and winner file bytes identical across pass-1 truth / Regime A / Regime B on every file (both cohorts) |
| G2 accounting | stream builds + cheap arms charged once as shared setup; per-regime walls cover the full mix-arm mix phase (certificate checks + budget encodes + incumbent maintenance) |
| G3 false eliminations | zero: every domination satisfies strict `size > incumbent`, all files, both cohorts; `tie_ok` column 1 throughout |
| G4 native improvement | mix-phase wall: census cohort −4.5% (74.34M → 70.99M µs); D5 fixture set −14.9%; corpus −6.8% (224.35 s → 209.17 s). Peak RSS 31.7–31.8 MB across runs (process level, matched to the D5 baseline) |
| G5 determinism | static data-independent orders; outputs bit-identical across reruns (no adaptive or memoized state) |
| G6 attribution | winner set unchanged; only work counters moved |

## 3. Where the opportunity actually lives

1. The D0-certified composition lever is real but SMALL at corpus
   scale: reorder cheap-arms-first + rank order lifts the certified
   share 30.04% → 34.76% (+4.72pp = 15.4M would-be mix symbols saved
   once) and cuts mix-phase wall 6.8%, with every identity gate green.
2. The composition opportunity concentrates in the natural-photo
   traces (per-file shares rise from ~6–8% to ~14–18% under the D3
   order); on the fixture cohort the gap is +1.6pp; on synthetic
   incompressible data (noise) both regimes realize ~1.1% (control
   held).
3. The big cross-population headline (41.5%↔65.3%) is a population
   comparison, not a composition effect: matched-population evidence
   now exists for both scales, and the corpus-scale gap is the
   production-relevant one. No claim of a 1.6× composition lever
   survives this record.

## 4. Dispositions and consequences

1. **P3 CLOSED with all gates green and no production promotion.** The
   qualified composition (cheap-first + deterministic rank order with
   live-incumbent certified termination, exactly what is already
   committed as the D3 research order) is promotion-eligible
   infrastructure whose corpus-scale benefit is measured at
   +4.72pp share / −6.8% wall — a production pick-loop change would
   remain a FUTURE separately-authorized decision (wire and winner
   semantics unchanged, so the change is an ordering change inside the
   pick loop only).
2. The certificate itself is unchanged (D0); P2-C's saturated
   certificate verdict stands. The composition frontier after this
   record is the measured +4.72pp; further composition research
   (anything beyond static ordering + incumbent discovery) requires a
   genuinely new firing surface.
3. **MNF-LTCB-0 is authorized for consideration** per the acceptance
   memo: pre-registered in `docs/mnf-ltcb-0-protocol.md`, fully
   isolated from the production image codec, non-transferability of
   image verdicts preserved. Its execution is a separately scheduled
   step.
4. Structural/generative mathematical research beyond the closed
   families: deferred until a genuinely new firing surface is
   identified (per the memo).
5. Production HOLD unchanged: wire, backends, portfolio, pick loop,
   release. No new mathematical families.
6. Artifacts: `research/results/p3/` (gitignored) — `p2c-census.{csv,log}`
   (P3-1a reproduction; share + symbol count verified above),
   `p3-composition.csv` (D5 fixture set), `p3-composition-census-cohort.csv`
   (the P2-C census cohort), `p3-composition-corpus.csv` +
   `p3-corpus.log` (corpus scale; peak RSS 31,703,616 bytes),
   `p2c-census.log` with per-file flush evidence. Instruments committed
   as env-gated `#[ignore]` tests; production paths untouched.
