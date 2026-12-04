# MNF-LTCB-3 selective context allocation verdict record

Protocol pre-registered before execution:
`docs/mnf-ltcb-3-protocol.md` (authorizing memo: 2026-12-04, LTCB-2
acceptance with the three-principle recalibration; economic
acceptance = actual serialized savings). Research track; isolated;
test-only (`tests/ltcb_3_selective.rs`: std + constriction only; no
encoder beyond the byte-context family at orders 0/1/2; triggers carry
zero side-channel bits). Research HOLD; production isolation, all
image closures, P3's gate, and the failed-arm dispositions preserved.

**UP FRONT: LTCB-3 CLOSES MEASURED-NEGATIVE on actual serialized
savings. The C0 (plain KT-o1) arm WINS the development population;
every causal selective-refinement arm costs MORE wire (+2.79% to
+6.97%). The frozen winner is therefore C0 itself, held-out is
skipped per the protocol §0 rule (the winner did not beat C0), and
the selective-allocation rung records: the concentration opportunity
measured by the LTCB-2 census is REAL as adaptation surplus, but
per-(context, prev2) row allocation does not recover it as serialized
bytes at text-file scale — row dilution (cold o2 sub-models priced
against a modest parent) overwhelms the gain. The KT-o1 incumbent
stands unchanged. No promotion, no production change.**

## 1. Arms measured (development; prequential and wire reported;
side-channel = 0 bits; promotion counts and model bytes reported)

| arm | dev wire (B) | vs C0 | promotions (Σ) | meaning |
| --- | --- | --- | --- | --- |
| **C0 KT-o1** | **83,588** | **baseline (winner)** | 0 | parent model only |
| C2 gain-triggered | 85,916 | +2.79% | 1,000-class (per-file trials) | best selective arm |
| C4 gain + cap | 86,288 | +3.23% | like C2 | budget does not rescue |
| C3 interp (C1 trigger, β=8) | 88,276 | +5.61% | 30-class | interpolation mitigates but cannot beat |
| C1 population (Σ≥64) | 89,412 | +6.97% | 30-class | density alone is insufficient |

Representative per-file detail (wire bytes, C0 → best selective arm):
LICENSE 880 → 892 (C1/C3 tie); Cargo.toml 992 → 1,024 (C3);
README.md 9,500 → 10,532 (C2/C4); CHANGELOG.md 70,084 → 70,972 (C2);
ltcb0-protocol 2,132 → 2,384 (C2/C4). Cold-start symbols priced
> 7.5 bits inside refined contexts: C1/C3 pay from tens (small files)
to 12,506–15,006 (CHANGELOG, fresh rows); C2/C4 pay by continuity
less (11,635/11,477 on CHANGELOG) yet still lose — the loss is
dilution, not cold start alone: even a warm o2 row with 1–5
observations prices most bytes near-uniform, so every refined symbol
pays row adaptation the parent did not. C3 beating C1 (+5.61% vs
+6.97%) isolates the cold-start share; C2/C4 still worse than C0
isolates the unrecovered structural share.

## 2. Zero-information controls (every arm vs C0; measured)

| stream | C0 | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- | --- |
| random 64 KiB | 8.261 | 8.033 | 8.003 | 8.033 | 8.030 b/sym |
| constant 64 KiB | 0.020 | 0.023 | 0.020 | 0.023 | 0.020 b/sym |

No arm regresses beyond C0 by more than the sanctioned tolerance on
either control (asserts in-probe). The finding to record honestly:
on iid noise the selective arms are CHEAPER than C0 — that is the
KT node-overhead structure (finer partition ⇒ smaller per-node
adaptation log terms on a zero-information source), NOT recovered
information; on structured text the same arms cost MORE. Adaptation
noise is not mistaken for structure: the mechanism triggers less
often on noise (91-class vs 1,000-class trials) and the gate holds.

## 3. Gate verdicts

- **G-identity**: PASS — decode == input byte-asserted for every arm ×
  file × population (encode/decode walkers are state-identical;
  trigger sync asserted by equal promotion counts).
- **G-accounting**: PASS — wire = 8 B header + 4·W words per arm;
  preq separate; per-arm model bytes (row counts × 2 KiB) reported.
- **Trigger side-channel**: 0 bits (triggers are deterministic
  functions of shared counts; verified by byte-exact decode).
- **G-attribution**: arms share the identical walk and tables except
  the named trigger/pricing rule.
- **G-controls**: PASS (table above).
- **Actual serialized savings**: FAIL (C0 wins; no arm ≤ −0.5%).
- **Held-out**: skipped per protocol §0 (winner did not beat C0 on
  dev); the three newly frozen fixtures remain committed and
  unused-for-selection.

## 4. Why the census opportunity did not transfer (the diagnostic
content of this rung)

The LTCB-2 census measured a causal-vs-oracle surplus concentrated in
few contexts. LTCB-3 tested the direct mechanism to claim that
surplus causally: allocate o2 sub-models to selected contexts. The
measured transfer failure has a specific shape:

- Within a selected context at text scale, the o2 sub-rows are
  sparsely populated (Σ ≈ 1–7 per pair), so row pricing is dominated
  by the same 8-bit cold geometry the LTCB-1 census quantified —
  now duplicated INSIDE each selected parent.
- The parent KT-o1 vector already concentrates the o1-level
  information; the o2 split adds per-row entropy but pays per-row
  adaptation terms faster than it recovers conditional structure at
  these file sizes.
- The C5 retrospective oracle (e.g., LICENSE 5.3345, CHANGELOG
  3.5310 b/sym) remains far below the causal arms — the surplus is a
  HINDSIGHT quantity; the causal mechanisms tested here measure how
  much of it is NOT causally claimable by row allocation (none of it
  was, in bytes).

## 5. Dispositions and consequences

1. **LTCB-3 CLOSED MEASURED-NEGATIVE for selective per-(context,
   prev2) row allocation at text scale**: the KT-o1 incumbent stands.
   The "refinement opportunity" ledger row returns to diagnostic-only
   evidence: the surplus exists; the tested mechanisms cannot claim
   it in serialized bytes.
2. Selective order-2 refinement beyond these arms (different
   allocation granularity, e.g. shared parameters across
   context combinations instead of per-pair rows) is a NEW mechanism
   requiring a NEW pre-registered protocol; per-pair row allocation is
   now a CLOSED negative.
3. The memo's frontier division stands: tensor geometry / effective
   operators / renormalization / operator algebra remain Frontiers
   B/C, registerable separately, and the C5-vs-causal accounting
   gives them a concrete falsifiable target: demonstrate serialized
   savings the per-pair rows could not.
4. No promotion, no wire change, no release; enwik8 and higher orders
   remain unauthorized; production HOLD.

## 6. Artifacts

`research/results/ltcb3/` (gitignored): `probe.log` (controls, arms,
wire, promotions, cold, oracle), `ltcb3.csv` (per-cell rows).
Instrument: `tests/ltcb_3_selective.rs` (committed, test-only).
Fixtures committed with SHA-256 recorded: ho-dataclasses 71,537 B
(e8439c8b11185664…), ho-inspect 128,180 B (f1555059ddc7e2ab…),
ho-typing 136,036 B (de569368c2c4958b…).
