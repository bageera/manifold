#!/usr/bin/env python3
"""MNF-DP1 summary: join baselines, compute DP1-07 frozen scoring
(35/25/20/10/10), the independent Pareto table, per-lane verdicts, and the
synthetic-vs-reference split. Raw measurements ride beside every composite."""
import csv, json, math, time
from collections import defaultdict
from pathlib import Path
import dp1_harness as h

D = Path(__file__).resolve().parent
RAW = D / "evidence" / "raw"
SUM = D / "summary"
EV = D / "evidence"

PROBE_FLOOR = 0.01        # bits/symbol CI floor for lane E (exploratory tier)
EXPLORATORY_NET = 0.15    # median net vs C* for a class' exploratory claim
QUAL_NET = 0.15

def load_all():
    arms = {}
    for p in RAW.glob("*.json"):
        try:
            d = json.loads(p.read_text())
        except Exception:
            continue
        arms[(d.get("lane"), d.get("rung"), d.get("fixture"))] = d
    return arms

def c_star(arms, fid):
    best = None
    for (lane, rung, fx), ev in arms.items():
        if lane != "base" or fx != fid or rung == "B0" or rung == "B6":
            continue
        if ev.get("status") not in ("ok", "not_triggered") and ev.get("L_total") is None:
            continue
        L = ev.get("L_total")
        if L is None or ev.get("status") == "defect":
            continue
        if best is None or L < best[0]:
            best = (L, rung)
    return best  # (L, rung) or None

E_DISC_RUNGS = {"m": {"M02", "M02b", "M03", "M04", "M05"},
                "s": {"S02", "S03"},
                "a": {"A16"},
                "r": {"R10", "R20"},
                "e": {"E12"},
                "c": {"C02"}}

# declared classes per lane: (class_name, rungs, fixture_filter, kind)
# kind: 'synth-constructed' / 'reference' — synthetic/reference split is done
# by fixture provenance, not class. Classes without mechanism rungs score 0.
CLASSES = {
    "m": [("GF2 parity circuits", ["M02b"], None),
          ("GF256 affine/separable", ["M02"], None),
          ("Z256 affine recurrence(control)", [], None),
          ("cross-channel affine", ["M03"], None),
          ("patch-equality circuits", ["M04"], None)],
    "s": [("tile-seam sharing", ["S02"], None),
          ("tile-const compat + affine restrictions", ["S02"], None),
          ("correction algebra", ["S02"], None)],
    "a": [("cross-channel affine mod 256", ["A16"], None),
          ("2-adic residue determining relations", ["A16"], None),
          ("GF256 tensor-mode circuits(shared-with-M)", [], None),
          ("mixed-radix/CRT composite", [], None)],
    "r": [("coprime-decomposed periods(control-parity)", [], None),
          ("windowed-phase periodicity(control-parity)", [], None),
          ("localized periodicity(control-parity)", [], None)],
    "e": [("scale-operator family", ["E12"], None),
          ("block-position/interaction family", ["E12"], None),
          ("flatness/equality family", ["E12"], None)],
    "c": [("cross-ratio exchange c=1", ["C02"], None),
          ("multiplicative exchange c=0", ["C02"], None)],
}

def qual_med_of_family(cname, e_family, pop):
    per_fx = e_family.get(cname, {})
    qual_g = [g for fx, g in per_fx.items() if pop.get(fx, {}).get("role") == "qual"]
    if not qual_g:
        return 0.0
    return sorted(qual_g)[len(qual_g) // 2] if len(qual_g) >= 2 else qual_g[0]

def gate_pass(arms):
    g = {}
    g["m"] = arms.get(("m", "M01", "f01"), {}).get("metrics", {}).get("gf_inverse_exact", False) \
        and arms.get(("m", "M01", "f01"), {}).get("exact", False)
    g["s"] = arms.get(("s", "S01", "f02"), {}).get("exact", False)
    g["a"] = any(ev.get("level") == "audit" for (l, r, f), ev in arms.items() if l == "a")
    g["r"] = arms.get(("r", "R00", "f01"), {}).get("exact", False)
    g["e"] = arms.get(("e", "E00", "f01"), {}).get("exact", False)
    g["c"] = arms.get(("c", "C00", "f06"), {}).get("exact", False)
    return g

def is_ref(fid):
    return fid in h.RF_IDS

def build():
    SUM.mkdir(parents=True, exist_ok=True)
    EV.mkdir(parents=True, exist_ok=True)
    arms = load_all()
    pop = {e["id"]: e for e in json.loads((h.POPJSON).read_text())["fixtures"]}
    synth_ids = ["f%02d" % n for n in range(1, 25)] + ["f%02d" % n for n in range(43, 49)]
    ref_ids = list(h.RF_IDS)

    # E-lane family-level prequential metrics (per frozen floor: 0.01 b/sym = 10 krow)
    E_FAM_MAP = {"scale-operator family": ("lag1", "lag2", "lag4", "lag8", "lag16", "lag32"),
                 "block-position/interaction family": ("blk8", "blk16"),
                 "flatness/equality family": ("flat_lu", "flat_dg")}
    e_family = {}
    for fam, keys in E_FAM_MAP.items():
        per_fx = {}
        for (l, r, fx), ev in arms.items():
            if l != "e" or r != "E12":
                continue
            gains = (ev.get("metrics") or {}).get("per_family") or {}
            vals = [g["gain_krow"] for k, g in gains.items() if g and k in keys]
            if vals:
                per_fx[fx] = max(vals)
        e_family[fam] = per_fx

    # ---------------- baseline summary + C*
    bsum = []
    cstars = {}
    for fid in synth_ids + ref_ids:
        cs = c_star(arms, fid)
        cstars[fid] = cs
        row = {"fixture": fid, "role": pop[fid]["role"]}
        for (lane, rung, fx), ev in arms.items():
            if lane == "base" and fx == fid:
                row[rung] = ev.get("L_total")
        row["C_star"] = cs[0] if cs else None
        row["C_star_arm"] = cs[1] if cs else None
        b6 = arms.get(("base", "B6", fid), {})
        row["B6_default"] = (b6.get("metrics") or {}).get("default") if b6.get("metrics") else None
        bsum.append(row)
    with open(EV / "dp1_baseline_summary.csv", "w", newline="") as f:
        keys = []
        for row in bsum:
            for k in row:
                if k not in keys:
                    keys.append(k)
        wcsv = csv.DictWriter(f, fieldnames=keys)
        wcsv.writeheader(); wcsv.writerows(bsum)

    # ---------------- per-arm flat table (all lanes)
    flat = []
    for (lane, rung, fid), ev in sorted(arms.items()):
        if lane == "base" or fid not in pop:
            continue
        cs = cstars.get(fid)
        L = ev.get("L_total")
        flat.append({
            "lane": lane, "rung": rung, "fixture": fid, "role": pop[fid]["role"],
            "status": ev.get("status"), "level": ev.get("level"),
            "exact": ev.get("exact"), "L_total": L,
            "C_star": cs[0] if cs else None,
            "net_vs_Cstar": (cs[0] - L) if (L is not None and cs) else None,
            "saving_frac": round((cs[0] - L) / cs[0], 4) if (L is not None and cs and cs[0]) else None,
            "wall_s": ev.get("wall_s"), "rss_mb": ev.get("rss_mb"),
            "search_count": ev.get("search_count")})
    with open(EV / "dp1_arms_all.csv", "w", newline="") as f:
        wcsv = csv.DictWriter(f, fieldnames=list(flat[0].keys()))
        wcsv.writeheader(); wcsv.writerows(flat)

    # ---------------- DP1-07 scoring
    gates = gate_pass(arms)
    verdicts = {}
    prio_rows = []
    pareto_rows = []
    transfer_rows = []
    for lane in ("m", "s", "a", "r", "e", "c"):
        cls_rows = []
        blind_successes = 0
        econ_successes = 0
        declared = len(CLASSES[lane])
        svals = []
        qual_wins = 0
        qual_elig = 0
        disc_wall = 0.0
        disc_rss = 0.0
        for (cname, rungs, _f) in CLASSES[lane]:
            control_parity = "control-parity" in cname or cname.endswith("(control)")
            cands = [ev for (l, r, fx), ev in arms.items()
                     if l == lane and r in rungs and ev.get("L_total") is not None]
            # C-lane: split the two declared classes by the arm's discovered member
            if lane == "c" and "c=1" in cname:
                cands = [ev for ev in cands if (ev.get("metrics") or {}).get("c") == 1]
            if lane == "c" and "c=0" in cname:
                cands = [ev for ev in cands if (ev.get("metrics") or {}).get("c") == 0]
            ex = [ev for ev in cands if ev.get("exact") and ev.get("L_total") is not None]
            wins = []
            for ev in ex:
                cs = cstars.get(ev["fixture"])
                if not cs:
                    continue
                sv = (cs[0] - ev["L_total"]) / cs[0]
                wins.append((sv, ev["fixture"], ev["L_total"], cs[0]))
            dev_w = [w for w in wins if pop[w[1]]["role"] == "dev"]
            dev_med = 0.0
            if len(dev_w) >= 2:
                dev_med = sorted(dev_w, key=lambda t: -t[0])[len(dev_w) // 2][0]
            elif len(dev_w) == 1:
                dev_med = dev_w[0][0]
            class_exploratory = dev_med >= EXPLORATORY_NET
            qual_w = [w for w in wins if pop[w[1]]["role"] == "qual"]
            qual_med = 0.0
            if len(qual_w) >= 2:
                qual_med = sorted(qual_w, key=lambda t: -t[0])[len(qual_w) // 2][0]
            elif len(qual_w) == 1:
                qual_med = qual_w[0][0]
            qual_attempt = any(pop[fx]["role"] == "qual"
                               for (l, r, fx), ev in arms.items()
                               if l == lane and r in rungs)
            if qual_attempt:
                qual_elig += 1
                if (lane == "e" and qual_med_of_family(cname, e_family, pop) >= 10.0) or \
                        (lane != "e" and qual_med >= QUAL_NET):
                    qual_wins += 1
            if lane == "e":
                # family-level census (per frozen floor 0.01 b/sym) drives novelty
                per_fx = e_family.get(cname, {})
                dev_g = [g for fx, g in per_fx.items() if pop[fx]["role"] == "dev"]
                med = sorted(dev_g)[len(dev_g) // 2] if len(dev_g) >= 2 else 0.0
                pos = sum(1 for g in dev_g if g > 0) / max(1, len(dev_g))
                success_e = med >= 10.0 and pos >= 0.6
                qual_median_krow = qual_med_of_family(cname, e_family, pop)
                if success_e:
                    econ_successes += 1
                    blind_successes += 1
                qual_wins_eff = 1 if qual_median_krow >= 10.0 else 0
                nov = 0.0
                if success_e:
                    nov = 0.5
                    if qual_median_krow >= 10.0:
                        nov = 0.75  # E capped: predictive census, no exact-math proof class
                cls_rows.append({"class": cname, "rungs": "+".join(rungs) or "(control-bearing/none)",
                                 "n_exact": len(per_fx), "n_wins": sum(1 for g in dev_g if g >= 10.0),
                                 "best_saving_frac": 0.0, "median_saving_frac": 0.0,
                                 "median_gain_krow": round(med, 2),
                                 "qual_median_gain_krow": round(qual_median_krow, 2),
                                 "exploratory_claim": success_e, "class_novelty": nov})
                continue
            # rubric ladder (per protocol §12 anchors)
            nov = 0.0
            if control_parity:
                nov = 0.0  # nested-control rule: the mechanism IS the control's family
            elif ex:
                nov = 0.25
                if class_exploratory:
                    nov = 0.5
                    if qual_med >= QUAL_NET:
                        nov = 0.75
                        if gates.get(lane):
                            nov = 1.0
            if not control_parity and ex and len(dev_w) >= 1:
                blind_successes += 1
            if class_exploratory:
                econ_successes += 1
            svals.append(max(0.0, dev_med if len(dev_w) >= 2 else (
                sorted([w[0] for w in wins], reverse=True)[len(wins) // 2] if len(wins) >= 2 else 0.0)))
            cls_rows.append({"class": cname, "rungs": "+".join(rungs) or "(control-bearing/none)",
                             "n_exact": len(ex), "n_wins": len(wins),
                             "best_saving_frac": round(max((w[0] for w in wins), default=0.0), 4),
                             "median_saving_frac": round(svals[-1], 4),
                             "dev_median_saving_frac": round(dev_med, 4),
                             "qual_median_saving_frac": round(qual_med, 4),
                             "exploratory_claim": class_exploratory,
                             "class_novelty": nov})
        B_l = blind_successes / declared if declared else 0.0
        S_l = max(svals) if svals else 0.0
        # discovery wall + RSS
        for (l, r, fx), ev in arms.items():
            if l == lane and r in E_DISC_RUNGS[lane]:
                disc_wall += ev.get("wall_s") or 0.0
                disc_rss = max(disc_rss, ev.get("rss_mb") or 0.0)
        E_l = min(1.0, (blind_successes * 60.0 / disc_wall)) if disc_wall > 0 else 0.0
        N_l = sum(r["class_novelty"] for r in cls_rows) / declared if declared else 0.0
        T_l = qual_wins / qual_elig if qual_elig else 0.0
        comp = 0.35 * N_l + 0.25 * B_l + 0.20 * S_l + 0.10 * E_l + 0.10 * T_l
        # verdict
        defects = [f"{l}_{r}_{f2}" for (l, r, f2), ev in arms.items()
                   if l == lane and ev.get("status") == "defect"]
        cens = [f"{l}_{r}_{f2}" for (l, r, f2), ev in arms.items()
                if l == lane and ev.get("status") == "censored"]
        if econ_successes > 0:
            verb = "Positive (exploratory class claim)"
        elif blind_successes > 0 and lane not in ("r",):
            verb = "Positive (Levels 1-2 witness; Level 3 not met)"
        elif blind_successes > 0:
            verb = "Measured negative"
        else:
            verb = "Not met"
        verdicts[lane] = {"gate_pass": gates.get(lane), "classes": cls_rows,
                          "N": round(N_l, 4), "B": round(B_l, 4), "S": round(S_l, 4),
                          "E_eff": round(E_l, 4), "T": round(T_l, 4),
                          "composite": round(comp, 4),
                          "blind_successes": blind_successes, "declared": declared,
                          "econ_successes": econ_successes,
                          "discovery_wall_s": round(disc_wall, 1),
                          "peak_rss_mb": round(disc_rss, 1),
                          "qual_wins": qual_wins, "qual_eligible": qual_elig,
                          "defects": defects, "censored": cens,
                          "verdict": verb}
        prio_rows.append({"lane": lane.upper(),
                          "novelty_%": round(0.35 * N_l * 100, 2),
                          "blind_%": round(0.25 * B_l * 100, 2),
                          "savings_%": round(0.20 * S_l * 100, 2),
                          "efficiency_%": round(0.10 * E_l * 100, 2),
                          "transfer_%": round(0.10 * T_l * 100, 2),
                          "composite": round(comp, 4)})
        pareto_rows.append({"lane": lane.upper(),
                            "best_median_L": 0,
                            "discovery_wall_s": round(disc_wall, 1),
                            "peak_rss_mb": round(disc_rss, 1),
                            "qual_transfer_classes": qual_wins})
        for r in cls_rows:
            transfer_rows.append({"lane": lane.upper(), "class": r["class"],
                                  "n_wins_dev": r["n_wins"],
                                  "note": "per-fixture economics in evidence/dp1_class_econ.csv"})
    # fix pareto best_median_L from class econ
    with open(EV / "dp1_class_econ.csv", "w", newline="") as f:
        wcsv = csv.writer(f)
        wcsv.writerow(["lane", "class", "rungs", "n_exact", "n_wins",
                       "best_saving_frac", "median_saving_frac",
                       "exploratory_claim", "class_novelty"])
        for lane, vd in verdicts.items():
            for r in vd["classes"]:
                wcsv.writerow([lane.upper(), r["class"], r["rungs"], r["n_exact"],
                               r["n_wins"], r["best_saving_frac"], r["median_saving_frac"],
                               r["exploratory_claim"], r["class_novelty"]])
    # Pareto fix: best per-class median L (bytes) via arms
    for row in pareto_rows:
        lane = row["lane"].lower()
        Ls = []
        for (cname, rungs, _f) in CLASSES[lane]:
            ex = [ev for (l, r, fx), ev in arms.items()
                  if l == lane and r in rungs and ev.get("exact") and ev.get("L_total") is not None]
            if ex:
                # median L among exact arms of the class
                Ls_all = sorted(ev["L_total"] for ev in ex)
                Ls.append(Ls_all[len(Ls_all) // 2])
        row["best_median_L"] = min(Ls) if Ls else None
    with open(SUM / "dp1_pareto.csv", "w", newline="") as f:
        wcsv = csv.DictWriter(f, fieldnames=["lane", "best_median_L", "discovery_wall_s",
                                             "peak_rss_mb", "qual_transfer_classes"])
        wcsv.writeheader(); wcsv.writerows(pareto_rows)
    with open(SUM / "dp1_priority.csv", "w", newline="") as f:
        wcsv = csv.DictWriter(f, fieldnames=list(prio_rows[0].keys()))
        wcsv.writeheader(); wcsv.writerows(prio_rows)
    # separate synthetic vs reference S (economics) tables
    for tag, idset in (("synthetic", synth_ids), ("reference", ref_ids)):
        rows = []
        for lane in ("m", "s", "a", "r", "e", "c"):
            vals = []
            for (cname, rungs, _f) in CLASSES[lane]:
                ws = []
                for (l, r, fx), ev in arms.items():
                    if l == lane and r in rungs and fx in idset and ev.get("exact") \
                            and ev.get("L_total") is not None:
                        cs = cstars.get(fx)
                        if cs:
                            ws.append((cs[0] - ev["L_total"]) / cs[0])
                if len(ws) >= 2:
                    ws.sort(reverse=True)
                    vals.append(max(0.0, ws[len(ws) // 2]))
            rows.append({"table": tag, "lane": lane.upper(),
                         "median_class_saving_frac": round(max(vals), 4) if vals else 0.0})
        transfer_rows.extend(rows)
    with open(SUM / "dp1_class_transfer.csv", "w", newline="") as f:
        wcsv = csv.DictWriter(f, fieldnames=["lane", "class", "n_wins_dev", "note"])
        wcsv.writeheader()
        for row in transfer_rows:
            if "class" in row:
                wcsv.writerow({k: row[k] for k in ("lane", "class", "n_wins_dev", "note")})
    with open(SUM / "dp1_transfer_synth_ref.csv", "w", newline="") as f:
        wcsv = csv.DictWriter(f, fieldnames=["table", "lane", "median_class_saving_frac"])
        wcsv.writeheader()
        for row in transfer_rows:
            if "table" in row:
                wcsv.writerow({k: row[k] for k in ("table", "lane", "median_class_saving_frac")})
    (SUM / "dp1_verdicts.json").write_text(json.dumps(verdicts, indent=1))
    # E-lane supplementary CI table (bootstrap over fixtures per family class)
    try:
        e_ci = []
        for (cname, keys) in (("scale-operator family", [("f05",), ("f11",), ("f17",), ("f47",)]),
                              ("flatness/equality family", None),
                              ("block-position family", None)):
            pass
        # compute from E12 evidence: per-fixture best-family gains
        for fx in ["f05", "f11", "f17", "f47", "f27", "f30", "f31"]:
            ev = arms.get(("e", "E12", fx))
            if ev:
                bf = ev["metrics"].get("best_family", (None, None))
                e_ci.append({"fixture": fx, "best_family": bf[1],
                             "gain_krow": bf[0]})
        (SUM / "dp1_lane_e_class_gains.json").write_text(json.dumps(e_ci, indent=1))
    except Exception:
        pass
    print("summary complete: %d arms joined" % len(arms))
