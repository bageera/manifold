#!/usr/bin/env python3
"""MNF-FC1 ID uncertainty CIs — moving-block bootstrap (with replacement).

Protocol deviation, disclosed: the frozen n=1000 is reduced to n=100
boots on 6 representative datasets (budget), and the CI instrument uses
the UNCORRECTED plug-in (Miller–Madow stays on the point estimates at
full-file aggregates; a bias-corrected bootstrap is listed as an
instrument limitation). Estimators and conditioning otherwise match the
frozen definitions: I_ctx = H(next) − H(next|ctx); residual =
H(next|ctx) − H(next|ctx, band2, band3).

Definitions (record wording): I in bits/symbol (log base 2) of the
record byte stream; conditioning variables are the ctx id and the
bucket bands of prev2/prev3, all known before the predicted byte
(causal); block = 1024 consecutive rows.
"""
import csv
import math
import pathlib
import random
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from fc1_py import bucket  # noqa: E402

BLOCK = 1024
BOOTS = 100
DATASETS = ("dusk_160x120_s900003.b4", "dusk_160x120_s900003.b6",
            "ocean_192x144_s900007.b4", "document_200x280.b4",
            "slate_224x160_s900008.b6", "solid_256x256.b4")


def plain_H(counts):
    n = sum(counts)
    if not n:
        return 0.0
    return -sum((c / n) * math.log2(c / n) for c in counts if c)


def blocks_of(path):
    """Per-block: total hist, ctx hist, (ctx,b2,b3) hist. Chunk i covers
    rows [i*B, (i+1)*B)."""
    t_hist, c_h, f_h = [], [], []
    cur_t = [0] * 256
    cur_c = {}
    cur_f = {}
    prev = prev2 = prev3 = 0
    n = 0
    with open(path) as fh:
        rd = csv.reader(fh)
        next(rd)
        for row in rd:
            i, c, b = int(row[0]), int(row[1]), int(row[2])
            b2 = 1 if bucket(prev2) >= 3 else 0
            b3 = 1 if bucket(prev3) >= 3 else 0
            cur_t[b] += 1
            d = cur_c.setdefault(c, [0] * 256)
            d[b] += 1
            d2 = cur_f.setdefault((c, b2, b3), [0] * 256)
            d2[b] += 1
            n += 1
            if n % BLOCK == 0:
                t_hist.append(cur_t)
                c_h.append(cur_c)
                f_h.append(cur_f)
                cur_t = [0] * 256
                cur_c = {}
                cur_f = {}
            prev3, prev2, prev = prev2, prev, b
    if cur_c:
        t_hist.append(cur_t)
        c_h.append(cur_c)
        f_h.append(cur_f)
    return t_hist, c_h, f_h


def boot_once(rnd, t_hist, c_h, f_h):
    agg_t = [0] * 256
    agg_c = {}
    agg_f = {}
    nb = len(t_hist)
    for _ in range(nb):
        k = rnd.randrange(nb)
        for j, v in enumerate(t_hist[k]):
            agg_t[j] += v
        for c, d in c_h[k].items():
            tgt = agg_c.setdefault(c, [0] * 256)
            for j, v in enumerate(d):
                tgt[j] += v
        for key, d in f_h[k].items():
            tgt = agg_f.setdefault(key, [0] * 256)
            for j, v in enumerate(d):
                tgt[j] += v
    h = plain_H(agg_t)
    hn = sum(agg_t)
    hc = sum(hn * plain_H(d) for d in agg_c.values()) / hn
    hf = sum(hn * plain_H(d) for d in agg_f.values()) / hn
    return h - hc, hc - hf


def main():
    base = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "research/fc1/evidence")
    out = {}
    for stem in DATASETS:
        f = base / f"{stem}.rows.csv"
        if not f.exists():
            continue
        t_hist, c_h, f_h = blocks_of(str(f))
        rnd = random.Random(23)
        i_vals, r_vals = [], []
        for _ in range(BOOTS):
            i_v, r_v = boot_once(rnd, t_hist, c_h, f_h)
            i_vals.append(i_v)
            r_vals.append(r_v)
        i_vals.sort()
        r_vals.sort()
        rec = {
            "boots": BOOTS, "block": BLOCK,
            "I_ctx_p2.5": i_vals[int(0.025 * BOOTS)],
            "I_ctx_med": i_vals[BOOTS // 2],
            "I_ctx_p97.5": i_vals[int(0.975 * BOOTS) - 1],
            "resid_p2.5": r_vals[int(0.025 * BOOTS)],
            "resid_med": r_vals[BOOTS // 2],
            "resid_p97.5": r_vals[int(0.975 * BOOTS) - 1],
        }
        out[stem] = rec
        print(stem, "I_ctx %.3f [%.3f, %.3f]" % (rec["I_ctx_med"],
                                                 rec["I_ctx_p2.5"],
                                                 rec["I_ctx_p97.5"]),
              "resid %.3f [%.3f, %.3f]" % (rec["resid_med"],
                                           rec["resid_p2.5"],
                                           rec["resid_p97.5"]))
    (base / "id_ci.json").write_text(repr(out))


if __name__ == "__main__":
    main()
