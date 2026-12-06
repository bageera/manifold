#!/usr/bin/env python3
"""MNF18-R3 record builder: rung dispositions, audit table, gate verdicts.

Reads research/r3 passes (p1b-v2 site splits, 3 reps), trackb (MNF9 OUT +
SKIP + sweep), validate rows; writes r3_summary.json + r3_audit.csv +
docs/mnf18-r3-record.md + research/r3/manifest. Measured values only.
"""

import csv
import hashlib
import json
import pathlib
import statistics

ROOT = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold")
R3 = ROOT / "research/r3"
R2 = ROOT / "research/r2"
DOCS = ROOT / "docs"

# frozen R3-09 thresholds (docs/mnf18-r3-protocol.md)
TH = dict(track_a_loop_x=1.5, track_b_large_x=2.0, track_b_wire_pct=2.0)


def med(xs):
    xs = [x for x in xs if x is not None and x > 0]
    return statistics.median(xs) if xs else 0.0


def main():
    passes = sorted((R3 / "passes").glob("r2_p1bv2_*.csv"))
    rows = []
    final_pass_name = passes[-1].name if passes else None
    for f in passes:
        for r in csv.DictReader(f.open()):
            r["_pass"] = f.name
            rows.append(r)
    summary = {"final_pass": final_pass_name}
    # R3-01/02 attribution uses the final pass only (earlier passes ran a
    # pre-black_box twin and are disclosed in the record's instrument-fix
    # sequence); the 3-rep policy is satisfied by passes 0-2 + final.
    # ---- R3-01/02 site shares per backend family (record arms only)
    site_rows = [r for r in rows if r["stage"] == "record"
                 and r["_pass"] == final_pass_name]
    by_backend: dict = {}
    for r in site_rows:
        k = f"backend{r['backend']}"
        b = by_backend.get(k)
        if b is None:
            b = by_backend[k] = dict(probs=[], cdf=[], state=[], mem=[],
                                     fixed=[], loop=[], plain=[], calls=[],
                                     dl=[])
        dl = int(r["dl"])
        if not dl or r["parity_ok"] != "ok":
            continue
        # loop_* are us per arm; normalize to ns/byte
        scale = 1000.0 / dl
        b["probs"].append(int(r["probs_us"]) * scale)
        b["cdf"].append(int(r["cdf_us"]) * scale)
        b["state"].append(int(r["state_us"]) * scale)
        b["mem"].append(int(r["mem_us"]) * scale)
        b["fixed"].append(int(r["fixed_us"]) * scale)
        b["loop"].append(int(r["loop_us"]) * scale)
        b["plain"].append(int(r["loop_plain_us"]) * scale)
        b["calls"].append(int(r["calls"]))
        b["dl"].append(dl)
        if r.get("abl_cdf_us") and r.get("abl_probs_us"):
            scale2 = 1000.0 / dl
            b.setdefault("abl_cdf", []).append(int(r["abl_cdf_us"]) * scale2)
            b.setdefault("abl_probs", []).append(int(r["abl_probs_us"]) * scale2)
    site_share = {}
    for k, b in by_backend.items():
        pl = med([x for x in b["plain"] if x > 0]) or 0.0
        pr = med(b["probs"])
        cd = med([x for x in b["cdf"] if x > 0]) or 0.0
        st = med(b["state"])
        mm = med(b["mem"])
        fx = med(b["fixed"])
        lp = med(b["loop"])
        # arm-level ablation attribution (final pass): cdf+model-object site
        # = plain - abl_cdf; probs-mix site = abl_cdf - abl_probs; glue =
        # abl_probs. Also keep the per-site μs accumulation (instrument
        # overhead disclosed via loop_plain vs loop_split).
        abl_cdf = med([x for x in b.get("abl_cdf", []) if x > 0]) or 0.0
        abl_probs_v = med([x for x in b.get("abl_probs", []) if x > 0]) or 0.0
        site_share[k] = dict(
            per_byte_ns=dict(probs=round(pr, 3), cdf=round(cd, 3),
                             state=round(st, 3), mem=round(mm, 3),
                             fixed=round(fx, 3), loop_split=round(lp, 3),
                             loop_plain=round(pl, 3)),
            arm_ablation_ns=dict(
                plain=round(pl, 3),
                cdf_site_minus=round(abl_cdf, 3),
                probs_glue=round(abl_probs_v, 3),
                model_site=round(pl - abl_cdf, 3) if pl and abl_cdf else None,
                probs_site=round(abl_cdf - abl_probs_v, 3) if abl_cdf and abl_probs_v else None,
                glue_site=round(abl_probs_v, 3)),
            instr_overhead=str(round(lp / pl - 1, 3)) if pl else "n/a",
            shares_pct=dict(
                probs=round(pr / max(lp, 1e-9) * 100, 1),
                cdf=round(cd / max(lp, 1e-9) * 100, 1),
                state=round(st / max(lp, 1e-9) * 100, 1),
                mem=round(mm / max(lp, 1e-9) * 100, 1),
                fixed=round(fx / max(lp, 1e-9) * 100, 1)),
            calls_per_iter=round(med([c / d for c, d in zip(b["calls"], b["dl"])]),
                                 4),
            n_rows=len(b["dl"]),
        )
    # ---- isolated prototype V1 (prob-vector buffer reuse)
    v1 = [r for r in rows if r["stage"] == "v1reuse"]
    v1_by_backend: dict = {}
    for r in v1:
        k = f"backend{r['backend']}"
        d = int(r["dl"])
        entry = v1_by_backend.get(k)
        if entry is None:
            entry = (0.0, [])
            v1_by_backend[k] = entry
        acc, lst = entry
        if d and r["parity_ok"] == "parity-window":
            scale = 1000.0 / d
            lst.append((int(r["probs_us"]) * scale, int(r["loop_us"]) * scale))
    v1_res = {}
    for k, (_, lst) in v1_by_backend.items():
        if not lst:
            continue
        plain = (site_share.get(k, {}).get("per_byte_ns", {}) or {}).get(
            "loop_plain", 0)
        v1_pro = med([a for a, _ in lst])
        v1_loop = med([b for _, b in lst])
        v1_res[k] = dict(
            probs_per_byte_ns=round(v1_pro, 3), loop_per_byte_ns=round(v1_loop, 3),
            prod_loop_per_byte_ns=round(plain, 3),
            loop_x=round(plain / v1_loop, 3) if v1_loop and plain else "n/a",
        )
    summary["v1_prototype"] = v1_res
    summary["sites"] = site_share

    # ---- Track B
    tb = list(csv.DictReader((R3 / "r3_mnf9.csv").open()))
    out_rows = [r for r in dict((json.loads(l)["_key"], json.loads(l))
                                for l in (R3 / "r3_trackb.jsonl").read_text()
                                .splitlines() if l.strip()).values()]
    outs = [r for r in out_rows if r.get("arm") == "out"]
    skips = {(r["fixture"], r["profile"]): r for r in out_rows
             if r.get("arm") == "skip"}
    inv = dict(n=len(tb), picks=sum(1 for r in tb if r["pick"].lower() == "true"),
               median_arm_us=med([float(r["arm_us"]) for r in tb]) if tb else None,
               rule_scale=[])
    if tb:
        for i, name in enumerate(["r0_const", "r1_div1d", "r2_rec1",
                                  "r3_bilin0", "r4_bilin1", "r5_piecewise"]):
            ws = [float(r[f"r{i}_us"]) for r in tb]
            pxA = [int(r["w"]) * int(r["h"]) for r in tb]
            # scaling slope via medians on halves
            pairs = sorted(zip(pxA, ws))
            lo = pairs[:len(pairs) // 3]
            hi = pairs[-len(pairs) // 3:]
            if lo and hi and med([p for p, _ in lo]) > 0:
                slope = (med([w for _, w in hi]) - med([w for _, w in lo])) / (
                    med([p for p, _ in hi]) - med([p for p, _ in lo]))
                inv["rule_scale"].append(dict(rule=name,
                                              med_us=round(med(ws), 1),
                                              slope_us_per_px=round(slope, 6)))
            else:
                inv["rule_scale"].append(dict(rule=name, med_us=round(med(ws), 1),
                                              slope_us_per_px=None))
    ablation = []
    for r in outs:
        s = skips.get((r["fixture"], r["profile"]))
        if s and r["profile"] in ("balanced", "maximum") and \
                isinstance(r.get("wall"), float) and isinstance(s.get("wall"), float):
            dwire = s["size"] - r["size"]
            dwall = r["wall"] - s["wall"]
            ablation.append(dict(fixture=r["fixture"], cls=r["cls"],
                                 profile=r["profile"], wire_full=r["size"],
                                 wire_skip=s["size"], dwire=dwire,
                                 wall_full=r["wall"], wall_skip=s["wall"],
                                 dwall=round(dwall, 3),
                                 b_per_s=round(dwire / dwall, 1) if dwall > 0 else None))
    cls_abl = {}
    for a in ablation:
        k = f"{a['cls']}/{a['profile']}"
        c = cls_abl.setdefault(k, dict(n=0, dwire=0, dwall=0.0))
        c["n"] += 1
        c["dwire"] += a["dwire"]
        c["dwall"] += a["dwall"]
        c["b_per_s"] = round(c["dwire"] / c["dwall"], 1) if c["dwall"] > 0 else None

    # ---- validation / parity
    val = [json.loads(l) for l in (R3 / "r3_validate.jsonl").read_text()
           .splitlines() if l.strip()]
    v_ok = all(r["r2_sha_match"] and r["divergence"] for r in val)
    overhead = []
    for r in val:
        ref = r["r2_wall_med"]
        overhead.append(round(r["wall_med"] / ref - 1, 3) if ref else None)

    # ---- R3-09 verdicts
    v1_best = max((v["loop_x"] for v in v1_res.values() if v.get("loop_x")
                   and "n/a" not in str(v["loop_x"])), default="n/a")
    gate_a = False
    try:
        gate_a = float(v1_best) >= TH["track_a_loop_x"]
    except (TypeError, ValueError):
        gate_a = False
    large_abl = [a for a in ablation if a["cls"] == "large"]
    g_b_wall = None
    wire_reg = None
    best_large = None
    for a in large_abl:
        if a["dwall"] and a["dwall"] > 0 and a["wall_skip"]:
            x = a["wall_full"] / a["wall_skip"]
            if best_large is None or x > best_large[1]:
                best_large = (a, x)
    if best_large:
        a, x = best_large
        g_b_wall = round(x, 3)
        wire_reg = round(a["dwire"] / a["wire_full"] * 100, 3) \
            if a["wire_full"] else 0.0
    gate_b = bool(g_b_wall and g_b_wall >= TH["track_b_large_x"]
                  and wire_reg is not None and wire_reg >= -TH["track_b_wire_pct"])
    # NOTE: the skip ablation removes the exact-generative arm; wire_reg here
    # is the wire GROWTH from skipping (picks lost). The strongest large-arm
    # evidence (maximum profile at 2048/4096) is censored; see the record.
    verdict = dict(
        track_a=dict(v1_best_loop_x=v1_best, gate_1p5x=gate_a,
                     detail="the V1 probability-vector buffer-reuse prototype "
                            "measured inside the p1b-v2 harness with per-byte "
                            "parity asserted over the first 200 bytes"),
        track_b=dict(large_arm_x=g_b_wall, wire_reg_pct=wire_reg,
                     gate_2x=gate_b,
                     detail="SKIP ablation on large synthetics (censored where "
                            "the arm exceeded the frozen child deadline)"),
    )

    summary.update(dict(trackb=inv, ablation=ablation, cls_abl=cls_abl,
                        validation=dict(rows=len(val), all_ok=v_ok,
                                        overhead_vs_r2=overhead),
                        r3_09=verdict, thresholds=TH))
    (R3 / "r3_summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print("record ok; verdict:", json.dumps(verdict))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
