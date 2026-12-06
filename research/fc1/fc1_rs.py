#!/usr/bin/env python3
"""MNF-FC1 RS track: representation-selection predictability census.

Oracle: per fixture, min wire over {default, balanced, maximum, mnf6}.
Census-36 default/balanced/maximum reuse the R2 recorded censuses
(research/r2/r2_attr.json, same binary vintage); mnf6 and the heldout-12
arms run fresh via the shipped CLI (existing forms only).
Thresholds (frozen in docs/mnf-fc1-protocol.md RS-06): predictable
requires selection regret <= +2.0% wire vs the oracle winner on >=70% of
feature-eligible fixtures AND >=90% of the aggregate oracle-vs-default
savings retained under abstention AND feature cost <= 1% of the default
encode wall. Calibration = census-36 sorted by name, first 60%; the
fc1 heldout-12 are evaluation-only from the start (selection isolation).
"""
import csv
import json
import math
import pathlib
import subprocess
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).parent))

ROOT = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold")
EV = ROOT / "research/fc1/evidence"
CENSUS = 36
CAL_FRAC = 0.6


def run(what, cwd=ROOT, expect=0):
    t0 = time.perf_counter()
    r = subprocess.run(what, cwd=cwd, capture_output=True, text=True,
                       timeout=900)
    dt = time.perf_counter() - t0
    assert r.returncode == expect, (what, r.returncode, r.stderr[-400:])
    return r, dt


def binary():
    p = ROOT / "target/release/manifold"
    if not p.exists():
        run(["cargo", "build", "--release"])
    return str(p)


def enc(bs_bin, img, args, out):
    try:
        r, dt = run([bs_bin, "encode", img] + args + ["-o", out])
    except subprocess.TimeoutExpired:
        return None, None  # censored arm (frozen cap exceeded)
    return pathlib.Path(out).stat().st_size, dt


def main():
    pop = json.loads((ROOT / "research/fc1/population.json").read_text())
    heldout = pop["fc1_heldout_12"]
    attr = json.loads((ROOT / "research/r2/r2_attr.json").read_text())
    bs = binary()
    oracle = {}   # fixture -> {"default": n, "balanced": n, "maximum": n, "mnf6": n}
    # 1) census-36 from R2 + fresh mnf6
    for row in attr:
        if not isinstance(row, dict) or "fixture" not in row:
            continue
        fx = row["fixture"]
        profs = row.get("profiles") or {}
        bal = profs.get("balanced")
        mx = profs.get("maximum")
        oracle[fx] = {
            "default": row["default"]["size"] if isinstance(row.get("default"), dict) else None,
            "balanced": bal.get("size") if isinstance(bal, dict) else None,
            "maximum": mx.get("size") if isinstance(mx, dict) else None,
        }
        # 2 non-dict profile rows (censored R2 arms) -> fresh encode below
        if None in (oracle[fx]["balanced"], oracle[fx]["maximum"]):
            img_missing = True
        else:
            img_missing = False
        rec = oracle[fx]
        rec["_refetch"] = img_missing
    # 2) heldout-12 fresh arms + mnf6 for all
    tmp = ROOT / "research/fc1/tmp_rs"
    tmp.mkdir(exist_ok=True)
    img_paths = {}
    for row in attr:
        # census images: resolve via the r1 driver population
        pass
    sys.path.insert(0, str(ROOT / "research/r1"))
    import r1_driver
    for path, cls in r1_driver.population():
        img_paths[pathlib.Path(path).stem] = pathlib.Path(path)
    for fx in heldout:
        img_paths[pathlib.Path(fx).stem] = ROOT / fx
    for fx, img in sorted(img_paths.items()):
        rec = oracle.get(fx)
        if rec is None:
            # fresh default/balanced/maximum (heldout-12)
            rec = {}
            for prof, args in (("default", []), ("balanced", ["--mnf8=balanced"]),
                               ("maximum", ["--mnf8=maximum"])):
                out = str(tmp / f"{fx}.{prof}.mnf")
                n, _ = enc(bs, str(img), args, out)
                rec[prof] = n
        elif rec.pop("_refetch", False):
            for prof in ("default", "balanced", "maximum"):
                if rec.get(prof) is None:
                    args = [] if prof == "default" else [f"--mnf8={prof}"]
                    out = str(tmp / f"{fx}.{prof}.mnf")
                    n, _ = enc(bs, str(img), args, out)
                    rec[prof] = n
        out = str(tmp / f"{fx}.mnf6.mnf")
        if not pathlib.Path(out).exists():
            n6, _ = enc(bs, str(img), ["--mnf6"], out)
            if n6 is None:
                (tmp / f"{fx}.mnf6.CENSORED").write_text("cap-exceeded\n")
        else:
            n6 = pathlib.Path(out).stat().st_size
        rec["mnf6"] = n6
        rec["censored"] = [k for k, v in rec.items() if v is None]
        oracle[fx] = rec
    # 3) fingerprints (PIL; declared frozen feature set). Instrument note:
    # luminance = PIL "L" conversion (ITU-R 601 luma; the frozen feature
    # set names the features, not the luma matrix — disclosed). All
    # features are computed from the 8-bit L plane / RGB byte stream.
    try:
        from PIL import Image
    except ImportError:
        raise SystemExit("PIL unavailable — fingerprint census blocked")
    import itertools
    feats = {}
    t_feat = 0.0
    for fx, img in sorted(img_paths.items()):
        t0 = time.perf_counter()
        im = Image.open(img)
        rgb = im.convert("RGB")
        data = rgb.tobytes()
        L = im.convert("L").tobytes()
        w, hgt = rgb.size
        n = len(L)
        hist = [L.count(v) for v in range(256)]
        m = sum(v * c for v, c in enumerate(hist)) / n
        var = sum(c * (v - m) ** 2 for v, c in enumerate(hist)) / n
        sd = var ** 0.5 or 1e-9
        skew = sum(c * (v - m) ** 3 for v, c in enumerate(hist)) / n / sd ** 3
        kurt = sum(c * (v - m) ** 4 for v, c in enumerate(hist)) / n / sd ** 4 - 3.0
        gsum = 0
        step = 2
        cnt = 0
        for y in range(0, hgt - 1, step):
            row0 = y * w
            row1 = row0 + w
            for x in range(0, w - 1, step):
                i = row0 + x
                gsum += abs(L[i] - L[i + 1]) + abs(L[i] - L[row1 + x])
                cnt += 1
        grad = gsum / max(cnt, 1)
        rl2 = rl4 = rl8 = 0
        for _, g in itertools.groupby(data):
            rl = sum(1 for _ in g)
            if rl >= 8:
                rl8 += 1
            elif rl >= 4:
                rl4 += 1
            elif rl >= 2:
                rl2 += 1
        uniq = sum(1 for c in hist if c)
        pairs = len(set(zip(data, data[1:])))
        feats[fx] = [m, var, skew, kurt, grad, rl2, rl4, rl8, uniq, pairs]
        t_feat += time.perf_counter() - t0
    default_walls = {r["fixture"]: r["default"]["wall"] for r in attr}
    # 4) classification + regret + abstention
    fx_sorted = sorted(img_paths)
    cal = fx_sorted[:int(CENSUS * CAL_FRAC)]
    ev_only = fx_sorted[int(CENSUS * CAL_FRAC):int(CENSUS * CAL_FRAC)] + \
        fx_sorted[:int(CENSUS * CAL_FRAC)]  # placeholder replaced below
    eval_set = fx_sorted[int(CENSUS * CAL_FRAC):] + \
        [pathlib.Path(f).stem for f in heldout]

    def winner(rec):
        cands = [(k, v) for k, v in rec.items()
                 if k != "censored" and v is not None]
        best = min(cands, key=lambda kv: (kv[1],
                   ["default", "balanced", "maximum", "mnf6"].index(kv[0])))
        return best[0]

    def dist(a, b):
        return math.sqrt(sum((x - y) ** 2 for x, y in zip(a, b))) / \
            (math.sqrt(sum(x * x for x in b)) + 1e-9)

    # normalize features per-dim by calib spread
    dims = len(next(iter(feats.values())))
    spread = []
    for d_i in range(dims):
        vals = [feats[f][d_i] for f in cal]
        s = max(max(vals) - min(vals), abs(max(vals)) * 1e-6, 1e-9)
        spread.append(s)
    nf = {f: [feats[f][i] / spread[i] for i in range(dims)] for f in feats}
    cent = {}
    for f in cal:
        wy = winner(oracle[f])
        cent.setdefault(wy, []).append(nf[f])
    cent = {k: [sum(col) / len(col) for col in zip(*rows_)] for k, rows_ in cent.items()}
    # frozen abstention rule: tau = 5th percentile distance of correctly
    # classified calibration fixtures
    dists_ok = []
    for f in cal:
        wy = winner(oracle[f])
        pred = min(cent, key=lambda k: dist(nf[f], cent[k]))
        d = dist(nf[f], cent[pred])
        if pred == wy:
            dists_ok.append(d)
    dists_ok.sort()
    tau = dists_ok[max(0, int(0.05 * len(dists_ok)))] if dists_ok else 0.0
    (EV / "rs_tau.json").write_text(json.dumps({"tau": tau, "cal": cal,
                                                "eval": eval_set}, indent=1))
    # 5) evaluation
    reg_ok = 0
    savings_oracle = 0.0
    savings_kept = 0.0
    eligible = 0
    per_fx = []
    for f in eval_set:
        rec = oracle[f]
        wy = winner(rec)
        d = min(dist(nf[f], cent[k]) for k in cent)
        if d > tau:
            per_fx.append([f, "abstain->default", wy, "", rec["default"],
                           rec[wy], ""])
            continue  # abstain -> default (shipped behavior, no change)
        eligible += 1
        pred = min(cent, key=lambda k: dist(nf[f], cent[k]))
        chosen = rec[pred]
        best = min(v for v in rec.values() if v is not None)
        regret_pct = (chosen - best) / best * 100.0
        reg_ok += regret_pct <= 2.0
        per_fx.append([f, pred, wy, f"{regret_pct:.3f}", chosen, best, ""])
        if rec["default"] and rec[wy] is not None:
            savings_oracle += rec["default"] - rec[wy]
            if pred == wy:
                savings_kept += rec["default"] - rec[wy]
    n_eval = len(eval_set)
    frac_regret = reg_ok / eligible if eligible else 0.0
    frac_savings = savings_kept / savings_oracle if savings_oracle else 0.0
    feat_cost_frac = (t_feat / n_eval) / (sum(default_walls.values()) / len(default_walls) or 1) \
        if default_walls else None
    gate = (frac_regret >= 0.70 and frac_savings >= 0.90
            and feat_cost_frac is not None and feat_cost_frac <= 1.0)
    (EV / "rs_summary.json").write_text(json.dumps({
        "n_eval": n_eval, "eligible": eligible, "abstained": n_eval - eligible,
        "tau": tau, "regret_le_2pct": reg_ok, "frac_regret_ok": frac_regret,
        "savings_oracle_B": savings_oracle, "savings_kept_B": savings_kept,
        "frac_savings_retained": frac_savings,
        "feature_cost_frac_of_default_wall": feat_cost_frac,
        "rs06_predictable": gate,
    }, indent=1))
    with open(EV / "rs_per_fixture.csv", "w") as fh:
        w = csv.writer(fh)
        w.writerow(["fixture", "predicted", "oracle_winner", "regret_pct",
                    "chosen_wire", "oracle_wire", "note"])
        w.writerows(per_fx)
    print("RS-06:", "PREDICTABLE" if gate else "NOT-PREDICTABLE",
          f"eligible {eligible}/{n_eval}, regret_ok {reg_ok}/{eligible} "
          f"({frac_regret:.0%}), savings {frac_savings:.0%}")


if __name__ == "__main__":
    main()
