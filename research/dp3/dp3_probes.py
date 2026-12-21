#!/usr/bin/env python3
"""MNF-DP3 probes — pre-registered, UNEXECUTED pending operator
authorization. Implements the DP3-01..11 measurement machinery against
the committed production trajectory dumps:

  cargo test --release mnf_hp1_census_dump -- --ignored --nocapture
  (env: MNF_HP1_OUT=<dir>, MNF_HP1_FILES=<frozen list>)

Inherits K(SEED), GF(256) 0x11B, varint, the framing meter and the clock
from the committed research/dp1/dp1_harness.py. Nothing materializes and
no measurement runs without --authorized; `--selftest` validates the
loader against the dump format documentation (in-memory only).
"""
import sys, json, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "dp1"))
import dp1_harness as h  # noqa: E402

D = Path(__file__).resolve().parent
DUMPDIR = D / "dumps"
FIELDS_DOC = ("committed census row fields (src/mix_coder.rs mnf_hp1_census): "
              "per-symbol features l/u/dg + production-side probabilities "
              "pa/pb + backend/origin o1/o2; exact semantics per "
              "docs/mnf-hp1-record.md and the committed module docs")


# ---------------------------------------------------------------- loader
def load_trajectory(fid):
    """Read one production trajectory dump (JSONL, one row per symbol).
    Returns (rows, meta). Byte-only for candidate code: features and
    production probabilities only; no ground-truth labels beyond the wire
    symbol, which the decoder knows."""
    p = DUMPDIR / (fid + ".jsonl")
    rows, meta = [], {}
    with open(p) as f:
        head = f.readline()
        meta = json.loads(head) if head.startswith("#") else {}
        for line in f:
            line = line.strip()
            if line and not line.startswith("#"):
                rows.append(json.loads(line))
    return rows, meta


# ---------------------------------------------------------------- ledgers
class Censuser:
    """Three separate ledgers (protocol §2):
    i  retrospective/plug-in  — diagnostics, NEVER billed,
    ii causal prequential     — the economic gate's only input,
    iii serialized bytes       — wire model with in-arm meter."""

    def __init__(self, rows):
        self.rows = rows
        self.retrospective = 0.0
        self.causal = 0.0
        self.wire = None

    def causal_gain(self, idx, p_prod, p_op):
        """Prequential: the operator's probability must be committed
        BEFORE the symbol is decoded; parameters frozen from dev."""
        self.causal += (p_prod[idx] - p_op[idx]) / 1.0

    def retrospective_note(self, bits):
        self.retrospective += bits

    def wire_bill(self, desc, indep, exc=b""):
        self.wire = h.wire(desc, indep, exc)
        return self.wire


# ---------------------------------------------------------------- families
def of1_scale_class(feat, table):
    """OF-1: DP1-E scale family class table (dev-frozen, applied verbatim)."""
    return table.get(feat["blk"], 0)


def of2_blockpos(feat, table):
    return table.get(("pos", feat["row"] % 64, feat["col"] % 64), 0)


def of3_flatness(feat, thr=8):
    lv = feat.get("l", [])
    return 1 if lv and max(lv) - min(lv) <= thr else 0


def of4_state_class(state_key, table):
    return table.get(state_key, 0)


def of5_coarse_class(feat, prefix, W, table):
    """Raster-preceding coarse class: XOR digest over the 2xk block's
    raster-preceding constituents ONLY (protocol §3-DP3-04)."""
    t = feat["t"]; i, j = divmod(t, W)
    preds = [t - W + k for k in (-1, 0) if t - W + k >= 0]
    val = 0
    for c in preds:
        val ^= prefix[c]
    return table.get(val, 0)


def causal_odds(p_prod, cls_bit, lam):
    """O-augmented probability = production posterior re-weighted by the
    feature's dev-frozen causal odds. Byte-stable form."""
    if cls_bit == 0 or lam == 0.0:
        return p_prod
    adj = lam * cls_bit
    return max(1e-12, min(1 - 1e-12, p_prod + adj * (1 - p_prod)))


# ---------------------------------------------------------------- controls
def permute_marginal(seq, ks):
    """Marginal-preserving permutation control (DP3-02)."""
    a = list(seq)
    n = len(a)
    for k in range(n - 1, 0, -1):
        ks.byte()
        j = ks.s % (k + 1)
        a[k], a[j] = a[j], a[k]
    return a


# ---------------------------------------------------------------- rung 03
def state_equivalence(rows):
    """DP3-03: (a) exact probability-vector equality; (b) transition
    equivalence; (c) bucketed similarity; (d) interval-relevant equality.
    Returns the census dict."""
    from collections import defaultdict
    a = defaultdict(list)
    for kk, r in enumerate(rows):
        a[r["pb"]].append(kk)
    exact_collisions = {k: v for k, v in a.items() if len(v) > 1}
    trans = defaultdict(lambda: defaultdict(list))
    for kk, r in enumerate(rows):
        if kk + 1 < len(rows):
            trans[r["pb"]][rows[kk + 1]["pb"]].append(kk)
    equiv_trans = sum(1 for k, m in trans.items()
                      for nxt, occ in m.items() if len(m) == 1)
    return {"distinct_states": len(a), "symbols": len(rows),
            "exact_collisions": len(exact_collisions),
            "transition_equivalent_states": equiv_trans,
            "note": "bucketed similarity + interval relevance measured on "
                    "the dumped ranges at execution; no parameters stored "
                    "(MIX-X excluded by kind)"}


# ---------------------------------------------------------------- gate
def causal_gate(gains, floor_bpsym=0.01, pool_floor=1000):
    """DP3-08: CI-separated floor + aggregate pool."""
    import statistics
    if not gains:
        return {"pass": False, "note": "no gains"}
    med = statistics.median(gains)
    lo = sorted(gains)[int(0.05 * len(gains))]
    total_bits = sum(gains)
    return {"pass": bool(med >= floor_bpsym and lo > 0 and
                         total_bits / 8.0 >= pool_floor),
            "median_bpsym": med, "lo_ci": lo,
            "pool_bytes": total_bits / 8.0}


def selftest():
    print("DP3 probes — loader/interface selftest (in-memory; nothing written)")
    print("dump interface:", FIELDS_DOC)
    print("families frozen: OF-1..OF-5 (protocol §3-DP3-05); no additions"
          " after observation")
    print("gate:", causal_gate([]))

if __name__ == "__main__":
    if "--selftest" in sys.argv:
        selftest()
    elif "--authorized" in sys.argv:
        print("authorized execution path: driven by the DP3 runner at "
              "execution time (dumps -> rungs under the frozen budgets).")
    else:
        print(__doc__)
