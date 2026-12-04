# MNF17-P2-A/B conditional-deficit audit — verdict record

Protocol (pre-registered before execution): `docs/mnf17-p2ab-entry-protocol.md`
(operator memo 2026-12-04). Research only; production wire, backends, portfolio
HOLD. Verdict up front, evidence below:

**The HP9-style firing surface is EMPTY. Causal net deficit pool peaks at
+373.99 B (0.067% of the mix model-cost anchor) against the pre-registered
1,000 B floor — the tensor probability hypothesis is CLOSED for the measured
production scope. No tensor-factorized candidate arm is authorized; no
mathematical family is expanded.**

## 1. Populations and validation

- Corpus: the 30-file `hp1-native-traces` ledger — 23 mix-selected files
  (backend-7 replay = the production pick), 6 backend-7 statistical-family
  controls (generic zstd/zlib picks; labeled `control`), 1 token-wire file
  excluded (blocks_192x128: no record framing).
- Ledger cross-check (hard gate): Σ(24 − log2 P0(y)) over each file's rows ==
  `a0_ideal_bits` with worst absolute drift **0.000 bits**. Mix P0 anchor
  **561,477.0 B** over 2,653,682 coded bytes; with controls 827,111.1 B over
  3,672,607 rows. (The X1L 583,366.1 B figure is the v1.16-vintage, pre-b7
  shipped-schedule total — different population; context only.)
- Context mirror (exactness gate): the Python port of `mix_ctx_key`/bucket/
  lane-child logic vs the in-crate production walk
  (`mnf17_p2ab::p2ab_ctx_dump`, byte-identity of the rebuilt stream asserted
  by the instrument) over screenshot_640x400 (769,000 rows),
  forest_224x160_s900002 (107,660), solid_256x256 (196,864, zstd pick → b7
  replay control): symbol sequence identity + bctx/ctx agreement **=
  1.000000 exactly**.
- Partition-equivalence cross-check: the oracle census's O_ctx and
  O_bctx_cls rows agree to one decimal on every file — (bctx, class) IS the
  production partition for backend 7, independently confirming the mirror.

## 2. Oracle census (in-sample; promotion-ineligible upper bounds)

Aggregate over the mix population, 23 files:

| oracle partition | bins (max/file) | net B | pos-only B |
| --- | --- | --- | --- |
| O_ctx (production) | 31 | +10,180.2 | +16,848.6 |
| O_bctx_cls (= production) | 31 | +10,180.2 | +16,848.6 |
| O_bctx_cls_lane | 51 | +11,597.0 | +19,973.8 |
| O_bctx_cls_run | 80 | +11,903.2 | +19,528.0 |
| O_bctx_cls_lane_run | 91 | +12,224.0 | +20,696.2 |
| O_ctx_paeq | 69 | +12,590.8 | +22,330.5 |
| O_ctx_flat | 82 | +19,771.4 | +35,716.2 |
| O_ctx_mode (degenerate; see §5) | 31 | +10,180.2 | +16,848.6 |

In-sample fits overstate wildly. The PRODUCTION partition's own oracle is
+10,180.2 B — that is the machinery's noise floor (in-sample overfit of the
exact tables the model already owns), and the richest new partition
(O_ctx_flat) looks like +9,591 B of surplus over that floor. The next
section is what happens to the same families when nothing may look at the
future: **all of it evaporates and reverses.**

## 3. Causal (prequential) census — the wire-honest numbers

Corrector mixtures `(1−λ)·P0 + λ·T_F` with T_F an online Laplace table
built ONLY from the file's own past rows (prequential, 256-way, α=1).
Net = Σ(bits_prod − bits_mixture) — both directions charged, as a wire
would charge them. Positive-only is the selective upper bound, quoted only
to expose the phantom.

Mix population (23 files, 2,653,682 rows), cumulative bytes:

| family | bins | net λ=0.05 | net λ=0.1 | best net (λ) | pos-only λ=0.1 |
| --- | --- | --- | --- | --- | --- |
| A3_cls_run (class-run position) | 8 | **+373.99** | +75.73 | +373.99 (0.05) | +4,983.71 |
| A1_cls_lane (folded shared class tables) | 4 | +306.17 | −68.86 | +306.17 (0.05) | +4,940.20 |
| Z_const (zero-information control) | 1 | −728.56 | −2,395.45 | −728.56 (0.05) | +6,704.72 |
| X_ctx_mode (degenerate) | — | −1,795.99 | −3,783.74 | −1,795.99 (0.05) | +776.60 |
| A3_ctx_run | — | −1,988.96 | −4,186.00 | −1,988.96 (0.05) | +825.42 |
| A2_ctx_lanehi | — | −2,474.79 | −5,176.43 | −2,474.79 (0.05) | +867.81 |
| A3_ctx_dist | — | −2,587.81 | −5,462.25 | −2,587.81 (0.05) | +914.23 |
| X_ctx_flat | — | −2,645.35 | −5,656.93 | −2,645.35 (0.05) | +1,840.12 |
| A2_ctx_paeq | — | −2,824.98 | −5,975.56 | −2,824.98 (0.05) | +1,046.18 |

(CSV: `research/results/p2ab/pools.csv` — full 4-λ grid; oracle:
`oracle-census.csv`; attribution: `attribution-perfile.csv`.)

Instrument sanity: the zero-information control (Z_const — a single global
online unigram corrector, no decoder condition at all) is NET NEGATIVE on
the mix population at every λ, and its positive-only band (up to +19.6 kB
at λ=0.4) grows monotonically while its net collapses. That is the repo's
standing phantom-gain lesson reproduced on this corpus: positive-only
numbers without the net are manufactured by cold/mis-led rows and are not
wire-realizable. The oracle→causal inversion of X_ctx_flat (+9.6 kB oracle
surplus over the floor → −2.6 to −27 kB causal) is the same effect at the
partition scale.

## 4. Mutually exclusive attribution (λ=0.1, argmax-exclusive)

Each coded row's positive causal gain attributed to exactly ONE family
(argmax); the table sums land exactly:

| pop | family | rows attributed | attributed B | share of pop P0 |
| --- | --- | --- | --- | --- |
| mix | Z_const | 291,003 | +5,277.96 | 0.94% |
| mix | A3_cls_run | 261,502 | +2,108.10 | 0.38% |
| mix | A1_cls_lane | 135,138 | +1,076.40 | 0.19% |
| mix | X_ctx_flat | 162,047 | +709.78 | 0.13% |
| mix | A2_ctx_paeq | 15,699 | +165.97 | 0.03% |
| mix | A3_ctx_dist | 7,909 | +252.04 | 0.04% |
| mix | A2_ctx_lanehi | 15,568 | +22.81 | 0.004% |
| mix | A3_ctx_run | 4,510 | +15.43 | 0.003% |
| mix | X_ctx_mode | 2,449 | +1.73 | 0.0003% |
| mix | **total** | **895,825 / 2,653,682** | **+9,630.22** | |

33.8% of production rows admit SOME positive local gain from some corrector
— and the honest net sum over the same population is ≤ +374 B at the best
(family, λ). The zero-information control family absorbs the largest share
of the gross positive pool, which is the definition of the phantom.

## 5. Findings per audited family (memo priority order)

- **A1 backend-7 class composition**: production's 40-table partition
  (20 base contexts + 20 fresh lane children) is the measured optimum among
  the audited regroupings. The folded shared-class-table alternative nets
  ≤ +306.17 B (λ0.05) — under the floor — and the oracle census confirms
  the partition identity. MNF16-X1-L's L1 finding (fresh children beat
  hierarchical — L2's hierarchy HALVED the gain) re-confirms under a
  different lens: further compaction/sharing of the shipped partition does
  not pay.
- **A2 lane-child interactions**: lane-differentiated children (60-table
  diagnostic) and cross-lane (pa) equality cross-terms are NET NEGATIVE on
  the production population at every λ (−2,475 … −5,976 B at λ0.05–0.1).
  The in-sample oracle surpluses (+4,416.6 / +2,410.6 B over floor) do not
  survive prequential evaluation — no deficit for any factorized arm to
  harvest.
- **A3 within-class transition sharing**: the ONLY positive-net family — a
  SHARED class-run-position corrector (8 bins: class × run-length cap 3),
  +373.99 B net at λ=0.05, +75.73 B at λ0.1, negative at λ≥0.2. Below the
  pre-registered 1,000 B floor by 3.7×. The positive band localizes in
  early-run/cold rows (R9-B's cold-start reading), consistent with a
  warm-up effect — and 374 B cannot clear complete serialized accounting
  (any wire form charges table metadata + coder integration against a
  0.067% model-cost pool).
- **Record-mode dimension degeneracy (disclosure, amended per the
  operator memo of 2026-12-04)**: the trace's recorded per-tile mode
  column is identically 0 across all 29 audited pick streams in the HP1
  emission, so O_ctx_mode/X_ctx_mode degenerate to the production
  partition (they equal O_ctx exactly — used here as an
  instrument-consistency check). This is an INSTRUMENTATION LIMITATION of
  the emission, NOT a negative verdict about meaningful mode
  interactions: the emission does not expose the tile grammar state a
  mode-carrying audit would need, so that family was never measured. A
  mode-carrying audit requires a new emission before any disposition.

## 6. Control population (labeled; NOT production attribution)

On the 6 files whose production winner is generic zstd/zlib (solid,
gradient, repeat, noise, blob, poster — the b7 replay is a statistical
control there), the best family nets +937.5 B (A2_ctx_lanehi, λ=0.2) over
1,018,925 rows — below the floor even in its own population, and these
classes' production pick is generic zstd19 by an already-measured margin
(the mix family lost the pick there). No portfolio implication.

## 7. Consequences

1. **Tensor probability hypothesis CLOSED** for the measured production
   scope: backend 4–7 picks over the frozen 30-file corpus, for the
   audited classes (backend-7 class composition, lane-child interactions,
   within-class transition sharing). Per the protocol's pre-registered
   closure rule and the operator memo: no tensor-factorized candidate arm
   enters, and the mathematical family is not expanded beyond the audited
   forms. TG4/TG5 entry DENIED (protocol Part 1).
2. P2-A/B discovery is closed for this corpus. The conditional-deficit
   pool production actually leaves on the wire is ≤ 374 B (0.067%) as
   measured prequentially — no simpler conventional model at an equivalent
   resource budget reaches the entry floor, so the deficit class does not
   exist at promotion-relevant scale.
3. Next eligible rungs per the v1.17.1 record are unchanged: P2-C
   (strengthened admissible bounds) and P2-D (computational equivalence);
   plus the promotion-authorized-only classes recorded by HP8-I/R. The
   instruments (ctx mirror + prequential audit) are reusable evidence
   infrastructure for any future conditional-census question.
4. MNF-LTCB remains a SEPARATE, DEFERRED track. These image-scope
   negatives do not transfer to text.
5. Production unchanged: wire, backends, portfolio, and all shipped arms.
   Instruments: env-gated `#[ignore]` (`mnf17_p2ab::p2ab_ctx_dump`,
   `research/p2ab/deficit_audit.py`); result artifacts in
   `research/results/p2ab/` (gitignored, regenerable).
