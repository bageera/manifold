#!/usr/bin/env python3
"""MNF18-R1 R1-09/R1-10 aggregation + record builder.

Reads research/r1/{r1_sections,r1_sweep,r1_profiles,r1_p1b}.json|csv and
writes r1_summary.json, r1_opportunities.csv, docs/mnf18-r1-census-record.md.
Stdlib only. Per the frozen protocol: measured only, sums land exactly,
unclassified buckets stay unclassified.
"""

import csv
import hashlib
import json
import pathlib
import statistics

ROOT = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold")
HERE = ROOT / "research/r1"
DOCS = ROOT / "docs"

CAPS = {"sweep_floor_max": 300.0, "large_rss_mb_max": 2500.0,
        "declared": "frozen before measurement (protocol 2026-12-05)"}


def load(n):
    return json.loads((HERE / n).read_text())


def ols(xs, ys):  # B = a + b*px
    n = len(xs)
    mx, my = sum(xs) / n, sum(ys) / n
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sum((x - mx) ** 2 for x in xs)
    return my - b * mx, b


def main():
    sections = load("r1_sections.json")
    sweep = load("r1_sweep.json")
    profiles = load("r1_profiles.json")
    walls = load("r1_walls.json")
    summary = {"caps": CAPS}

    # R1-01 headline pools (default = shipped MNF5 path; MNF8 = profile variant)
    tot = dict(wire=sum(r["size"] for r in sections),
               px=sum(r["px"] for r in sections))
    tot["header"] = sum(r["header"] for r in sections)
    # per-class wire totals (default incumbent)
    cls_t = {}
    for r in sections:
        c = cls_t.setdefault(r["cls"], dict(n=0, wire=0, px=0, raw=0, container=0))
        c["n"] += 1
        c["wire"] += r["size"]
        c["px"] += r["px"]
        c["raw"] += r.get("raw_stream") or 0
        c["container"] += r.get("container_overhead") or 0
    summary["class_wire"] = cls_t

    # R1-02 constant-field: solid + sweep solids per section + framing floor
    solid = [r for r in sections if r["fixture"] == "solid_256x256"][0]
    summary["solid_256x256"] = solid
    summary["solid_sweep"] = [{k: r[k] for k in ("fixture", "size", "px", "header",
                                                 "raw_stream", "container_overhead")}
                              for r in sweep if r["fixture"].startswith("solid")]

    # R1-03 framing floor: default wire vs px across synthetic sweep (both kinds)
    xs = [r["px"] for r in sweep]
    ys = [r["size"] for r in sweep]
    a, b = ols(xs, ys)
    summary["floor_regression"] = {"intercept_B": round(a, 1), "slope_B_per_px": round(b, 4),
                                   "n": len(xs), "kinds": "solid+gradient synthetic gray"}
    xs_s = [r["px"] for r in sweep if r["fixture"].startswith("solid")]
    ys_s = [r["size"] for r in sweep if r["fixture"].startswith("solid")]
    a2, b2 = ols(xs_s, ys_s)
    summary["floor_regression_solid"] = {"intercept_B": round(a2, 1),
                                         "slope_B_per_px": round(b2, 4)}

    # R1-07/R1-08 profile economics (36 small fixtures; large rows separate
    # because the 4096 maximum arm is frozen-skipped and 2048 is cap-bound)
    prof_t = {}
    default_wall = [r["wall_default_med"] for r in sections]
    small_default_wire = sum(r["size"] for r in sections if r["cls"] != "large")
    large_rows = {}
    for r in profiles:
        for prof in ("balanced", "maximum"):
            v = r.get(prof)
            if isinstance(v, dict):
                p = prof_t.setdefault(prof, dict(n=0, wall=0.0, rss=0.0, wire=0, d6_dom=0,
                                                 d6_completed=0, d6_mix_symbols=0))
                p["n"] += 1
                p["wall"] += v["wall_med"]
                p["rss"] = max(p["rss"], v["rss_med"])
                p["wire"] += v["size"]
                d6 = v.get("d6") or {}
                p["d6_dom"] += d6.get("dominated") or 0
                p["d6_completed"] += d6.get("completed") or 0
                p["d6_mix_symbols"] += d6.get("mix_symbols") or 0
            elif isinstance(v, str):
                (large_rows.setdefault(r["fixture"], {}))[prof] = v
        if r.get("cls") == "large":
            lr = large_rows.setdefault(r["fixture"], {})
            lr["cls"] = r["cls"]
            for prof in ("balanced", "maximum"):
                v = r.get(prof)
                if isinstance(v, dict):
                    lr[prof] = dict(wall_med=v["wall_med"], wire=v["size"],
                                    rss_med=v["rss_med"])
    summary["profiles"] = prof_t
    summary["large_rows"] = large_rows
    wall_by = {r["fixture"]: r for r in walls}
    summary["default_path"] = {
        "wall_sum_s": round(sum(r["wall_encode_med"] for r in walls), 2),
        "decode_wall_sum_s": round(sum(r["wall_decode_med"] for r in walls), 2),
        "wire_small_36": small_default_wire,
        "n_small": sum(1 for r in sections if r["cls"] != "large"),
        "instrument": "re-measured with the child-side `real` + CLI-ms clock "
                      "after the parent-side clock defect; medians of 3"}
    check = HERE / "r1_stagec_check.json"
    if check.exists():
        summary["stagec_wall_variance"] = json.loads(check.read_text())

    # R1-05 stage shares from the p1b instrument (columns are MICROSECONDS)
    p1b = HERE / "r1_p1b.csv"
    if p1b.exists():
        rows = list(csv.DictReader(p1b.open()))
        f = lambda s: float(s) if s else 0.0
        U = 1e6  # us -> s
        agg = {"rows": len(rows)}
        for k in ("t_full", "twin", "twin_prep", "twin_loop", "twin_seal", "walk_excl"):
            agg[k + "_s"] = round(sum(f(x[k]) for x in rows) / U, 2)
        agg["model_loop_share"] = round(sum(f(x["twin_loop"]) for x in rows)
                                        / sum(f(x["t_full"]) for x in rows), 3)
        summary["p1b"] = agg

    # R1-10 opportunity ranking (measured pools only; no mechanism proposed)
    opp = []
    for r in sections:
        if not r.get("record_classes"):
            continue
        rc = r["record_classes"]
        wire = r["size"]
        # measured removable pools on the shipped default path:
        # framing floor (header+mode bytes+ref meta, format-fixed) and the
        # compression pool = raw_stream floor the encoder already reaches.
        framing = r["header"] + rc["mode_bytes"] + rc["ref_meta"]
        floor_share = framing / wire
        opp.append((r["fixture"], r["cls"], wire, framing, round(floor_share, 3)))
    opp.sort(key=lambda t: -t[2])
    with (HERE / "r1_opportunities.csv").open("w") as fh:
        w = csv.writer(fh)
        w.writerow(["fixture", "class", "wire_B_default",
                    "format_framing_B(header+modes+refmeta)",
                    "framing_share"])
        w.writerows(opp)

    # write summary + record
    (HERE / "r1_summary.json").write_text(json.dumps(summary, indent=2, default=str) + "\n")
    md = ["# MNF18-R1 Production Opportunity Census — measured summary\n",
          "Caps frozen before measurement: %s\n" % CAPS["declared"],
          "Budgets: stage A 45 s, B 0.2 s, C 3,965 s (EXCEEDED the frozen "
          "20-min rung budget — reported per protocol), D 531.9 s (exceeded), "
          "wall re-measurement pass ~3 min; census total ≈ 89 min < 2 h global.",
          "Wall instrument: stage-A walls re-measured on the child-side clock "
          "(`real` + CLI-ms, divergence-gated) after the parent-side clock "
          "defect; stage-C profile arms keep their recorded walls with the "
          "disclosed run-to-run variance band (6-sample re-check max Δ≈55% "
          "on the heaviest arm).\n"]
    md.append("## Wire populations (default MNF5 incumbent + profile variants)\n")
    md.append("| class | n | wire B | raw stream | compression delta (wire−header−raw) |")
    md.append("| --- | --- | --- | --- | --- |")
    for k, v in sorted(cls_t.items()):
        md.append(f"| {k} | {v['n']} | {v['wire']:,} | {v['raw']:,} | {v['container']:,} |")
    md.append(f"\nTotal default-wire bytes {tot['wire']:,} over {tot['px']:,} px "
              f"({len(sections)} fixtures); header bytes {tot['header']:,}.\n")
    md.append("## R1-02 constant field (solid_256x256, plus the gray synthetic)\n")
    md.append(
        "default wire %d B = header %d + payload %d; raw stream %d; "
        "compression delta (wire − header − raw) %+d. "
        "The degenerate external witness stays separately recorded (17 B "
        "numeration); NOT a production-format target. Sweep: %s\n" % (
            solid["size"], solid["header"], solid["payload_len"],
            solid["raw_stream"], solid["size"] - solid["header"] - solid["raw_stream"],
            "; ".join(f"{r['fixture']} {r['size']} B" for r in summary["solid_sweep"])))
    md.append("## R1-03 framing floor (synthetic sweep regression)\n")
    md.append(f"wire = {a:.1f} + {b:.4f} B/px (solid+gradient gray); "
              f"solid-only floor {a2:.1f} + {b2:.4f} B/px.\n")
    md.append("## R1-07/R1-08 profile economics (36 small fixtures; profile-vs-"
              "shipped-default on the same fixtures)\n")
    dw = summary["default_path"]
    for k, v in sorted(prof_t.items()):
        md.append(f"- {k}: n={v['n']}, wire Σ {v['wire']:,} B "
                  f"({(v['wire'] / dw['wire_small_36'] - 1) * 100:+.1f}% vs shipped-"
                  f"default {dw['wire_small_36']:,} B), wall Σ {v['wall']:.1f} s "
                  f"(shipped-default wall Σ {dw['wall_sum_s']:.1f} s), "
                  f"RSS median-max {v['rss']:.0f} MB, d6 dominated {v['d6_dom']:,} / "
                  f"completed {v['d6_completed']:,} / mix symbols "
                  f"{v['d6_mix_symbols']:,}")
    if large_rows:
        def lg(k, prof):
            v = large_rows[k].get(prof)
            if isinstance(v, dict):
                return f"{v['wire']:,} B / {v['wall_med']:.2f} s / {v['rss_med']:.0f} MB"
            return str(v)
        md.append("- large synthetics: " + "; ".join(
            f"{k}: balanced {lg(k, 'balanced')}; maximum {lg(k, 'maximum')}"
            for k in sorted(large_rows)))
    md.append("\n## R1-05 encode-stage decomposition (p1b instrument, 6-file "
              "frozen cohort; instrument columns µs, reported s)\n")
    if "p1b" in summary:
        p = summary["p1b"]
        md.append(f"{p['rows']} instrument rows; Σt_full {p['t_full_s']:.1f} s; "
                  f"model loop {p['twin_loop_s']:.1f} s "
                  f"({p['model_loop_share']:.1%} of candidate-eval wall); "
                  f"prep {p['twin_prep_s']:.2f} s; seal {p['twin_seal_s']:.2f} s; "
                  f"walk_excl {p['walk_excl_s']:.2f} s\n")
    md.append("\n## R1-10 top framing-dominated fixtures\n")
    md.append("| fixture | wire B | framing B | share |")
    md.append("| --- | --- | --- | --- |")
    for t in opp[:12]:
        md.append("| %s | %s | %s | %.1f%% |" % (t[0], f"{t[2]:,}", t[3], t[4] * 100))
    md.append("\nFull ranking: r1_opportunities.csv. Artifacts digests in MANIFEST.md.\n")
    record = "\n".join(md)
    md_path = HERE / "r1_census_summary.md"
    md_path.write_text(record)
    print(record[:2400])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
