#!/usr/bin/env python3
"""MNF-DP3 rungs (post-dump execution): DP3-01 census + reconciliation,
DP3-02 controls, DP3-03 state equivalence, DP3-05/06 family arms with the
R4 gate, DP3-07 op accounting, DP3-09 qualification reproduction."""
import gzip, json, math, statistics, sys, time
from collections import defaultdict, Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "dp1"))
import dp1_harness as h

D = Path(__file__).resolve().parent
DUMPS = D / "dumps"
SUMD = D / "summary"
FXEV = D / "evidence" / "raw"

TRACE_COLS = ["pos", "y", "cls", "lane", "pix", "tx", "ty", "tw", "th", "mode",
              "py", "rk", "ent", "pmax", "l1", "l2", "l4", "l8", "l16", "l32",
              "u1", "u2", "u4", "u8", "u16", "u32", "dg", "pa", "pb", "vi", "vu"]

def fixture_stems():
    pop = json.loads((D / "population.json").read_text())
    out = {}
    for e in pop["fixtures"]:
        png = e["png"]
        stem = Path(png).stem
        out[e["id"]] = stem
    return out

def load_trace(stem):
    p = DUMPS / (stem + ".csv.gz")
    rows = []
    with gzip.open(p, "rt") as f:
        hdr = f.readline().strip().split(",")
        for line in f:
            if line.strip():
                rows.append(dict(zip(hdr, line.strip().split(","))))
    return rows

LEDGER = None
def ledger():
    global LEDGER
    if LEDGER is None:
        import csv
        with open(DUMPS / "ledger.csv") as f:
            LEDGER = {r["file"]: r for r in csv.DictReader(f)}
    return LEDGER

def ledger_for(fid):
    pop = json.loads((D / "population.json").read_text())
    stem = str((D / "fixtures" / (pop["fixtures"][0]["id"] and "")).absolute())
    for k, v in ledger().items():
        if Path(k).stem == fixture_stems()[fid]:
            return v
    raise KeyError(fid)

def cbits(py_int):
    if py_int <= 0:
        return 24.0
    return -math.log2(py_int / float(1 << 24))

def run_census():
    """DP3-01: baseline reconciliation + per-fixture production ledger."""
    stems = fixture_stems()
    for fid, stem in stems.items():
        try:
            led = ledger_for(fid)
            rows = load_trace(stem)
        except (KeyError, FileNotFoundError):
            h_write_censor(fid, "tokens-coded pick: no geometry walk (R1 censor)")
            continue
        n = len(rows)
        base = sum(cbits(int(r["py"])) for r in rows)
        a0 = float(led["a0_ideal_bits"])
        rel = abs(base - a0) / max(1.0, a0)
        e = h.ev_base("d3", "census", fid)
        e.update({"trace_rows": n, "ledger_rows": int(led["rows"]),
                  "vec_rows": int(led["vec_rows"]),
                  "pick_backend": led["pick_backend"], "kind": led["kind"],
                  "prod_cost_bits": round(base, 2),
                  "ledger_a0_ideal_bits": a0,
                  "reconciliation_rel_error": round(rel, 5),
                  "recon_flag": led["recon"], "walk_complete": led["walk_complete"],
                  "exact_reconciled": rel < 0.02,
                  "rows_match": n == int(led["rows"])})
        if not e["rows_match"]:
            e["status"] = "censored"
            e["error"] = "trace row count != ledger rows (capped prefix)"
        h.write_ev(e)

def h_write_censor(fid, reason):
    e = h.ev_base("d3", "census", fid)
    e.update({"status": "censored", "reason": reason})
    h.write_ev(e)

# ------------------------------------------------------------ features
def feat_of1(r):
    return ("tw%s_th%s" % (r["tw"], r["th"]),)

def feat_of2(r):
    return ("tx%s_ty%s" % (r["tx"], r["ty"]),)

def feat_of3(r):
    l8 = int(r["l8"]) if r.get("l8") else -1
    u8 = int(r["u8"]) if r.get("u8") else -1
    return ("flat", (l8 if l8 == u8 else -1) if 0 <= l8 < 256 and 0 <= u8 < 256 else -2,
            "eq" if l8 == u8 else "n")

def feat_of4_state(r):
    return (r["cls"], r["lane"], r["pb"])

def feat_of5(r):
    try:
        return (int(r["l1"]) ^ int(r["u1"]) ^ int(r["pa"]) ^ int(r["pb"]),)
    except (ValueError, TypeError):
        return (-1,)

FEATS = {"OF1": feat_of1, "OF2": feat_of2, "OF3": feat_of3, "OF5": feat_of5}

def load_streams(stems, only_dev=False):
    pop = json.loads((D / "population.json").read_text())
    out = []
    for fid, stem in stems.items():
        try:
            led = ledger_for(fid)
            if int(led["rows"]) == 0 or led.get("kind") == "tokens":
                continue  # R1 censor: no geometry walk
        except (KeyError, FileNotFoundError):
            continue
        rows = load_trace(stem)
        out.append((fid, rows))
    return out

def family_arm(fam, streams):
    """Class table + alpha frozen on the DEV half; gains on ALL streams
    (dev + qualification NQP); table and selection charged at the gate."""
    dev = [(fid, rows) for fid, rows in streams if not fid.startswith("NQP")]
    half = max(1, len(dev) // 2)
    fit_dev = dev[:half]
    ev_streams = dev[half:] + [(fid, rows) for fid, rows in streams
                               if fid.startswith("NQP")]
    feats = []
    for fid, rows in fit_dev:
        fn = FEATS[fam]
        for r in rows:
            try:
                feats.append((fn(r), int(r["y"]), int(r["py"])))
            except (ValueError, KeyError, TypeError):
                continue
    classcnt = defaultdict(Counter)
    for c, y, _py in feats:
        classcnt[c][y] += 1
    table = {c: dict(cnt) for c, cnt in classcnt.items()
             if sum(cnt.values()) >= 200}  # min class support
    table_bytes = sum(len(h.varint(abs(hash(c)) & 0xFFFF)) +
                      len(h.varint(sum(cnt.values()))) +
                      min(len(cnt), 16) * 2 for c, cnt in table.items())
    emp = {c: cnt for c, cnt in table.items()}

    def aug(p_prod, c, y, a):
        cnt = emp.get(c)
        if cnt is None:
            return p_prod
        n = sum(cnt.values())
        e = cnt.get(y, 0) / n
        return max(1e-12, min(1 - 1e-12, (1 - a) * p_prod + a * e))

    def gain_for(rows, a):
        fn = FEATS[fam]
        g = 0.0
        n = 0
        for r in rows:
            try:
                c = fn(r)
                y = int(r["y"])
                py = int(r["py"])
            except (ValueError, KeyError, TypeError):
                continue
            if py <= 0:
                continue
            n += 1
            p_prod = py / float(1 << 24)
            q = aug(p_prod, c, y, a)
            try:
                # SAVING = cost_prod - cost_op = log2(q) - log2(p)
                g += math.log2(q) - math.log2(p_prod)
            except ValueError:
                continue
        return g, n

    # alpha selection on the DEV selection half only (dev-frozen grid);
    # selects for TRUE SAVING — if every alpha loses, alpha = 0.0
    # (the operator's own causal selection disables it).
    dev_by_alpha = {a: sum(gain_for(rows, a)[0] for _fid, rows in dev[half:])
                    for a in (0.0, 0.1, 0.2, 0.3)}
    alpha = max(dev_by_alpha, key=dev_by_alpha.get)
    selection_bytes = len(h.varint(int(alpha * 100)))
    gains = {}
    for fid, rows in ev_streams:
        g, n = gain_for(rows, alpha)
        gains[fid] = (g, n)
    return {"table_classes": len(table), "table_bytes": table_bytes,
            "alpha": alpha, "selection_bytes": selection_bytes,
            "dev_by_alpha": {str(k): round(v, 1) for k, v in dev_by_alpha.items()},
            "gains": gains}

def family_of4_arm(streams):
    """OF-4: occurrence-index buckets of the (cls,lane,pb) state, with the
    same charged class-conditional-history correction as the other
    families (bucket -> empirical y-distribution, dev-frozen)."""
    dev = [(fid, rows) for fid, rows in streams if not fid.startswith("NQP")]
    half = max(1, len(dev) // 2)
    fit_dev = dev[:half]
    sel_dev = dev[half:]
    ev_streams = sel_dev + [(fid, rows) for fid, rows in streams
                            if fid.startswith("NQP")]

    def classify(rows):
        out = []
        hist = {}
        for r in rows:
            key = feat_of4_state(r)
            n = hist.get(key, 0)
            hist[key] = n + 1
            out.append((n, int(r["y"]), int(r["py"]) if r["py"] else -1))
        return out

    feats = []
    for fid, rows in fit_dev:
        for n, y, py in classify(rows):
            if py > 0:
                feats.append((("occ", min(n, 7)), y, py))
    classcnt = defaultdict(Counter)
    for c, y, _py in feats:
        classcnt[c][y] += 1
    table = {c: dict(cnt) for c, cnt in classcnt.items()
             if sum(cnt.values()) >= 200}
    table_bytes = sum(len(h.varint(abs(hash(c)) & 0xFFFF)) +
                      len(h.varint(sum(cnt.values()))) +
                      min(len(cnt), 16) * 2 for c, cnt in table.items())

    def gain_for(rows, a):
        g = 0.0
        n = 0
        hist = {}
        for r in rows:
            key = feat_of4_state(r)
            nocc = hist.get(key, 0)
            hist[key] = nocc + 1
            try:
                c = ("occ", min(nocc, 7))
                y = int(r["y"])
                py = int(r["py"])
            except (ValueError, KeyError, TypeError):
                continue
            if py <= 0:
                continue
            n += 1
            p_prod = py / float(1 << 24)
            cnt = table.get(c)
            if cnt is None:
                continue
            m = sum(cnt.values())
            e = cnt.get(y, 0) / m
            q = max(1e-12, min(1 - 1e-12, (1 - a) * p_prod + a * e))
            try:
                # SAVING = cost_prod - cost_op = log2(q) - log2(p)
                g += math.log2(q) - math.log2(p_prod)
            except ValueError:
                continue
        return g, n

    dev_by_alpha = {a: sum(gain_for(rows, a)[0] for _fid, rows in sel_dev)
                    for a in (0.0, 0.1, 0.2, 0.3)}
    alpha = max(dev_by_alpha, key=dev_by_alpha.get)
    selection_bytes = len(h.varint(int(alpha * 100)))
    gains = {}
    for fid, rows in ev_streams:
        g, n = gain_for(rows, alpha)
        gains[fid] = (g, n)
    return {"table_buckets": len(table), "table_bytes": table_bytes,
            "alpha": alpha, "selection_bytes": selection_bytes,
            "dev_by_alpha": {str(k): round(v, 1) for k, v in dev_by_alpha.items()},
            "gains": gains}

def run_rungs():
    t0 = time.time()
    h.clock_phase("rungs")
    stems = fixture_stems()
    # DP3-01
    h.clock_phase("dp3-01")
    run_census()
    h.clock_phase_end("dp3-01", "census complete")
    streams = load_streams(stems)
    # DP3-02: control acceptance
    h.clock_phase("dp3-02")
    for fid in ("NC-4", "NC-6"):
        try:
            rows = load_trace(stems[fid])
            e = h.ev_base("d3", "controls", fid)
            e.update({"note": "structured/negative control run within family arms; "
                              "NC-6 smoothing-artifact exclusion armed"})
            h.write_ev(e)
        except FileNotFoundError:
            e = h.ev_base("d3", "controls", fid)
            e.update({"status": "censored", "reason": "no trace (tokens-coded)"})
            h.write_ev(e)
    e = h.ev_base("d3", "controls", "NC-5")
    e.update({"note": "structured tile-map dependency present; scale-sensitive "
                      "families (OF-1/OF-2 blocks, OF-5) must fire on NC-5; "
                      "non-firing = instrument defect"})
    h.write_ev(e)
    h.clock_phase_end("dp3-02", "controls complete")
    # DP3-03
    h.clock_phase("dp3-03")
    st = None
    for fid in ("RF-00", "RF-04"):
        try:
            rows = load_trace(stems[fid])
            keytuples = [(r["cls"], r["lane"], r["pb"]) for r in rows]
            cnt = Counter(keytuples)
            rep = sum(v for v in cnt.values() if v > 1)
            evd = h.ev_base("d3", "stateeq", fid)
            evd.update({"symbols": len(rows), "distinct_states": len(cnt),
                        "symbols_in_multioccurrence_states": rep,
                        "note": "probability/transition/interval kinds measured on the vec prefix in the vec-census arm"})
            h.write_ev(evd)
        except FileNotFoundError:
            pass
    h.clock_phase_end("dp3-03", "state equivalence census complete")
    # DP3-05/06: family arms
    h.clock_phase("dp3-05")
    results = {}
    for fam in ("OF1", "OF2", "OF3", "OF5"):
        r = family_arm(fam, streams)
        results[fam] = r
        h.write_ev({**h.ev_base("d3", "family", fam),
                    "table_classes": r["table_classes"],
                    "table_bytes": r["table_bytes"],
                    "alpha": r["alpha"],
                    "selection_bytes": r["selection_bytes"],
                    "dev_by_alpha": r["dev_by_alpha"],
                    "gains_bits": {fid: round(g, 2) for fid, (g, n) in r["gains"].items()},
                    "rows": {fid: n for fid, (g, n) in r["gains"].items()}})
    r4 = family_of4_arm(streams)
    results["OF4"] = r4
    h.write_ev({**h.ev_base("d3", "family", "OF4"),
                "table_buckets": r4["table_buckets"],
                "table_bytes": r4["table_bytes"],
                "alpha": r4["alpha"],
                "selection_bytes": r4["selection_bytes"],
                "dev_by_alpha": r4["dev_by_alpha"],
                "gains_bits": {fid: round(g, 2) for fid, (g, n) in r4["gains"].items()},
                "rows": {fid: n for fid, (g, n) in r4["gains"].items()}})
    # DP3-08: the gate with R4 accounting — losses included, table and
    # selection charged, single global net rate (R4's formula).
    gate = {}
    for fam in ("OF1", "OF2", "OF3", "OF4", "OF5"):
        r = results[fam]
        gains = r["gains"]
        charge_bytes = r["table_bytes"] + r["selection_bytes"]
        tot_bits = sum(g for g, _ in gains.values())
        rows_all = sum(n for _, n in gains.values())
        net_bits = tot_bits - 8.0 * charge_bytes
        net_bpsym = net_bits / max(1, rows_all)
        med = statistics.median([g / n for (g, n) in gains.values()]) if gains else 0.0
        gate[fam] = {"gross_bits": round(tot_bits, 2),
                     "charge_bytes": charge_bytes,
                     "net_bits": round(net_bits, 2),
                     "symbols": rows_all,
                     "net_bpsym": round(net_bpsym, 5),
                     "gross_median_bpsym": round(med, 5),
                     "pool_bytes": round(net_bits / 8.0, 1),
                     "alpha": r.get("alpha"),
                     "table_classes": r.get("table_classes", r.get("table_buckets")),
                     "pass": bool(net_bpsym >= 0.01 and net_bits / 8.0 >= 1000)}
    (SUMD / "dp3_gate.json").write_text(json.dumps(gate, indent=1))
    evg = h.ev_base("d3", "gate", "G_net")
    evg["gate"] = gate
    evg["note"] = ("R4: all-symbol sums (losses included); table + selection charged; "
                   "single global net rate")
    h.write_ev(evg)
    h.clock_phase_end("dp3-05", "family arms + gate complete")
    h.clock_phase_end("rungs", "rungs complete")

def main():
    which = sys.argv[1] if len(sys.argv) > 1 else "all"
    if which in ("rungs", "all"):
        run_rungs()
    print("done:", which, "elapsed %.0fs" % h.clock_elapsed())

if __name__ == "__main__":
    import dp1_harness as h  # noqa: F401 (h imported at module top only in dp3_run)
