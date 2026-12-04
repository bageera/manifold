# MNF-LTCB-3 selective context allocation protocol

Status: PRE-REGISTERED before execution (authorizing memo: 2026-12-04,
LTCB-2 acceptance with the three-principle recalibration; item 9 of the
memo's execution order: design and pre-register first, then establish
the matched KT-o1 wire baseline, then test causal selective allocation,
then measure actual serialized savings and overhead, then held-out
generalization). Research track; isolated; test-only
(`tests/ltcb_3_selective.rs`: std + constriction only). Exact 24-bit
probability arithmetic and the constriction queue/range idiom
preserved. NO dictionaries, structural transformations, tensor models;
NO contexts beyond the byte-context family at orders 0/1/2 — this
protocol EXPLICITLY PERMITS SELECTIVE ORDER-2 refinement (the existing
o2 byte context family, selectively materialized); anything beyond o2
remains unauthorized. Production HOLD; all prior closures preserved
(including the LTCB-1 static H8/H32/backoff closures — see C3's scope
note below).

## 0. Question and economics acceptance

Question (per the memo): "How can Manifold identify which contexts
deserve greater statistical resolution?" — a CAUSAL mechanism, decided
at both encoder and decoder from shared adaptive state, with ZERO
side-channel bits for triggers (synchronization is by-construction;
asserted by exact decode identity).

**Actual serialized savings is THE acceptance criterion** (MDL; the
memo's governing principle):

- On the development population, at least one C1–C4 arm's total wire
  must beat C0's by ≥ **0.5%**.
- The frozen winner must hold on the held-out population: wire < C0's
  on ≥ 2 of 3 held-out files and positive mean saving.
- Zero-information controls: the winner's random-stream preq must be
  ≤ C0's + **0.02 b/sym** (no mistaking adaptation noise for
  structure); constant ≤ C0's + 0.01.
- Resources: probe peak RSS ≤ 2× the C0-alone run; promotion counts
  and theoretical model bytes (promoted contexts × materialized sub
  rows × 2 KiB) reported per arm.

Failing all of 1/2 closes LTCB-3 as "causal selective allocation does
not yet produce serialized savings" (recorded negative; the KT-o1
incumbent stands). C5 never participates in selection.

## 1. Arms (C5 diagnostic only; all closed-form, exact, causal pricing)

Common skeleton: one walker; per o1 context c (previous byte): an o1
KT table; when "refined", lazily materialized o2 sub-rows keyed by
prev2 within c (row = 256 cells, created on first (c, prev2) visit with
+1 seeding — cold start measured; NOT preallocated). Refinement adds NO
wire bits (triggers are functions of shared counts). Selection of the
trigger constants happens HERE, before execution: τ = 64, gain window
≥ 4 symbols, budget cap = 1024 promoted contexts, C3 β = 8.

| Arm | Mechanism | Purpose |
| --- | --- | --- |
| C0 | KT-o1, no refinement | Primary baseline + the matched wire baseline |
| C1 | refine c when Σ1(c) ≥ 64 (population-triggered) | Does sample density alone suffice? |
| C2 | refine c when, after 4 symbols in c, the cumulated o2-row bits beat the parent's cumulated bits (predictive-gain-triggered) | Allocate by observed coding benefit |
| C3 | C1's trigger; pricing = exact chain mix (Σ2·KT(sub) + 8·parent-KT)/(Σ2+8) per refined context | Selective interpolation; cold-start mitigation (distinct from LTCB-1's static universal mixtures, which remain CLOSED) |
| C4 | C2's trigger + hard cap (first-come determinism; no promotion beyond 1024) | Budget-constrained allocation; churn = capped promotions |
| C5 | Retro oracle: price every symbol from FINAL sub-tables | Diagnostic ceiling; NOT an eligible encoder |

No demotions in C1–C4 (churn = promotion events; demotion deferred to
a future registered protocol). Cold-start = symbols priced > 7.5 bits
inside refined contexts.

## 2. Gates

- **G-identity**: decode == input asserted for every arm × file
  (mirrored walk, byte-verified).
- **G-accounting**: wire = 4 B header + 4·W words; prequential bits
  reported separately from wire; trigger side-channel = 0 (asserted by
  construction, verified by decode).
- **G-attribution**: arms share the identical walk/tables except the
  named trigger/pricing rule (mutually exclusive).
- **G-controls**: as §0 (zero-information regressions).
- **G-resources**: peak RSS, promotion/demotion counts, model bytes,
  cold-start counts — all reported per arm per file.
- **Held-out**: three NEWLY frozen files (distinct from the LTCB-1
  held-out and the LTCB-2 qualification sets; SHAs recorded in the
  execution record); winner + C0 measured once after freezing.

## 3. Frozen populations

- Development: the five LTCB-1/2 development files.
- Held-out (LTCB-3): tests/fixtures-text/ltcb3-ho-dataclasses-3.14.py,
  ltcb3-ho-inspect-3.14.py, ltcb3-ho-typing-3.14.py (CPython 3.14
  stdlib, frozen with SHA-256 in the record).
- Zero-information controls: the fixed-seed random + constant 64 KiB
  streams from LTCB-2.

## 4. Failure policy

Any identity, accounting, control, or sync violation closes LTCB-3
with the violation as the falsifying case. A savings miss closes the
rung as measured-negative under §0. SUCCESS does NOT authorize
production changes — an actual promotion decision remains
separately gated (production HOLD unchanged). Higher-order contexts,
dictionaries, structural transformations, tensor models, and enwik8
remain unauthorized; external mathematics (effective operators, tensor
geometry, RG, operator algebra, topology, tropical) stays on
Frontiers B/C under independent protocols, never inside this lineage.

## 5. Artifacts

`research/results/ltcb3/` (gitignored): run log + CSV. Instrument
committed beside the LTCB-0/1/2 probes; record =
`docs/mnf-ltcb-3-record.md`.
