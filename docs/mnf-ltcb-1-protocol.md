# MNF-LTCB-1 universal estimator qualification protocol

Status: PRE-REGISTERED before execution (authorizing memo: 2026-12-04,
LTCB-0 acceptance). Research track, ISOLATED, test-only; production
HOLD. Firing surface (measured, LTCB-0): the divergence between
empirical conditional entropy and causal prequential cost, in
particular order-2 context adaptation under the +1 Laplace prior.
Boundaries honored: exact 24-bit probability arithmetic and the
constriction queue/range idiom only; NO tensor geometry, structural
transformations, dictionaries, or higher-order context expansion; no
production changes, wire changes, or release authorization.

## 1. LTCB-1-0 — census BEFORE any corrective model

For each order (0/1/2) over the development files only:

- **Context occupancy**: number of occupied context slots at symbol
  milestones and at end; occupied-slot fraction of the context space.
- **First-seen economics**: the fraction of symbols that are the
  first occurrence in their context, and their average prequential
  cost vs repeat symbols under the +1 Laplace closed form
  (unseen-symbol cost = the first-occurrence cost).
- **Prior contribution**: per context, the probability mass the prior
  carries (α·K / (Σ + α·K)) against the evidence mass, bucketed by
  Σ (context population), and the same under KT (α = 1/2).
- **Regret reference**: prequential vs the empirical-final
  distribution and vs empirical conditional entropy (as LTCB-0).
  NOT an achievable compression bound (per the memo) — a census
  reference only.

## 2. Arms (closed-form, exact, causal, mirrored decode)

Same order-0/1/2 byte contexts; every arm's probability vector is a
closed-form integer mapping (2^24 grid, remainder booked on the first
argmax cell, ties → lowest index; all cells ≥ 1 grid unit), built from
the adaptive counts of the PAST only:

| arm | definition |
| --- | --- |
| LAP (baseline, LTCB-0 idiom) | Dirichlet(1) posterior predictive, seeded +1 per cell |
| KT | Dirichlet(1/2) predictive: p ∝ 2c+1 over 2Σ+256 (scaled; never zero) |
| SD (sparse Dirichlet) | maximum-likelihood scaling floored at the grid unit (1), remainder on argmax |
| H8 / H32 (hierarchical) | context vector mixed with the lower-order chain's vector: (Σ·p_ctx + β·p_parent)/(Σ+β), β ∈ {8, 32}, parent for o1 = o0 KT, for o2 = the o1 hierarchical vector |
| B4 / B16 (causal backoff) | if the context's Σ < τ ∈ {4, 16} use the parent chain vector (o2→H(o1)→o0), else the context's KT vector |

o0 runs with KT and LAP only (context chain is empty).

## 3. Program and gates

1. Run the census; print/emit its counters.
2. Run every arm on the development population; per file per arm:
   preq b/sym, wire b/sym, decode identity (assert), wall. Winner =
   argmin of TOTAL development preq bits over the arm list (the
   selection rule is frozen here, single pass, no per-file picking).
3. **Held-out**: run the frozen winner AND the LAP baseline exactly
   once on the held-out population — measured after the winner is
   frozen; improvement required (held-out preq bits of the winner
   below LAP's). No per-held-out-file re-selection.
4. **External controls** (reference only, never part of attribution):
   gzip -9, zstd -19, xz -9e over both populations; unavailable tools
   reported honestly as unavailable.
5. **Gates**: G-identity (decode == input, all arms,
   both populations); G-accounting (header + words + tool overheads
   charged; per-arm process resources measured); mutually exclusive
   attribution (each arm is a single named closed-form estimator in
   the order-0/1/2 family; census and arms reported separately);
   held-out improvement (single frozen selection); resources
   (wall + RSS per arm measured at the probe level).

## 4. Frozen corpus (committed fixture bytes)

- Development: LICENSE, README.md, Cargo.toml, CHANGELOG.md,
  docs/mnf-ltcb-0-protocol.md (the four LTCB-0 files plus the frozen
  LTCB-0 protocol document).
- Held-out (not consulted before the winner is frozen; committed
  with SHA-256 recorded in the execution record):
  tests/fixtures-text/heldout-cpython-os-3.14.py,
  heldout-cpython-argparse-3.14.py,
  heldout-cpython-textwrap-3.14.py (CPython 3.14 stdlib sources,
  external to the repo's domain, copied byte-frozen).

## 5. Failure policy

Any gate violation closes LTCB-1 with the violation as the recorded
falsifying case (including "no held-out improvement", which closes the
universal-estimator rung as measured-negative). Closing LTCB-1 precedes
any authorization of higher-order contexts or an enwik8 qualification;
no production promotion, wire-format change, or release authorization.
Artifacts: `research/results/ltcb1/` (gitignored); instrument committed
as a test beside `tests/ltcb_0_probe.rs`.
