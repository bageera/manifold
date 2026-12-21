#!/usr/bin/env python3
"""MNF-DP1 lane A — exact arithmetic tensor geometry.
A05 static audit rows; A16 per-fixture scan (spatial affine + coordinate-
product classes + cross-channel determining relations + 2-adic census);
value claims restricted to DETERMINING relations with full accounting."""
import time
from collections import Counter
import dp1_harness as h

NEG = {"f19", "f20", "f21", "f22", "f23", "f24"}

def rv_at(b, q):
    v = 0; sh = 0
    while True:
        x = b[q]; q += 1
        v |= (x & 0x7F) << sh
        if not (x & 0x80):
            return v, q
        sh += 7

def _affine_diffmode(vals, W, H):
    """Estimate a·i + b·j + c mod 256 by difference-mode; verify exact."""
    if H < 2 or W < 2:
        return None
    a = Counter((vals[(i + 1) * W + j] - vals[i * W + j]) & 255
                for i in range(H - 1) for j in range(W)).most_common(1)
    b = Counter((vals[i * W + j + 1] - vals[i * W + j]) & 255
                for i in range(H) for j in range(W - 1)).most_common(1)
    a, b = a[0][0], b[0][0]
    c = Counter((vals[i * W + j] - a * i - b * j) % 256 for i in range(H)
                for j in range(W)).most_common(1)[0][0]
    bad = sum(1 for i in range(H) for j in range(W)
              if vals[i * W + j] != (a * i + b * j + c) % 256)
    return (a, b, c, bad)

def _scan_plane(vals, W, H):
    """Returns (kind, params, bad) — 'affine' or ('product', m, k, a, b, c)."""
    r = _affine_diffmode(vals, W, H)
    if r and r[3] == 0:
        return ("affine", r[0], r[1], r[2])
    for m in (2, 4, 8):
        for k in (1, 2, 4):
            if m == 2 and k == 4:
                continue
            res = bytes((v - k * ((i * j) % m)) % 256
                        for i in range(H) for j in range(W)
                        for v in (vals[i * W + j],))
            a = Counter((res[(i + 1) * W + j] - res[i * W + j]) & 255
                        for i in range(H - 1) for j in range(W)).most_common(1)[0][0]
            bb = Counter((res[i * W + j + 1] - res[i * W + j]) & 255
                         for i in range(H) for j in range(W - 1)).most_common(1)[0][0]
            c = Counter((res[i * W + j] - a * i - bb * j) % 256 for i in range(H)
                        for j in range(W)).most_common(1)[0][0]
            bad = sum(1 for i in range(H) for j in range(W)
                      if vals[i * W + j] != (a * i + bb * j + c + k * ((i * j) % m)) % 256)
            if bad == 0:
                return ("product", m, k, a, bb, c)
            if r is None or bad < r[3]:
                r = ("product", m, k, a, bb, c, bad)
    if r and len(r) == 7:
        return r
    return None

def arm_A16(fid):
    t0 = time.time()
    ev = h.ev_base("a", "A16", fid)
    try:
        fx = h.load(fid)
        W, H, ch = fx["w"], fx["h"], fx["channels"]
        sc = 0
        planes_res = []
        wire_total = 0
        exact_all = True
        exc_all = bytearray()
        per_plane = []
        # channel relations first (all planes pairwise)
        chans = fx["planes"]
        chan_hits = {}
        if ch == 3:
            for (xi, yi) in ((0, 1), (0, 2)):
                c = Counter((chans[yi][i] - chans[xi][i]) & 255 for i in range(W * H))
                d, cnt = c.most_common(1)[0]
                sc += 1
                if cnt == W * H or (cnt >= 0.99 * W * H and W * H - cnt <= 64):
                    chan_hits[(xi, yi)] = d
        for k in range(ch):
            vals = fx["planes"][k]
            r = _scan_plane(vals, W, H)
            sc += 10
            if r is None:
                per_plane.append({"plane": k, "kind": "none"})
                exact_all = False
                continue
            if r[0] == "affine":
                a, b2, cc = r[1], r[2], r[3]
                kw = 3
            else:
                m, kk, a, b2, cc = r[1], r[2], r[3], r[4], r[5]
                kw = 5
            # full verify + mismatch set
            def model(i, j):
                base = (a * i + b2 * j + cc) % 256
                if r[0] == "product":
                    base = (base + kk * ((i * j) % m)) % 256
                return base
            base = bytes(model(i, j) for i in range(H) for j in range(W))
            diff = [t for t in range(W * H) if base[t] != vals[t]]
            # vacuousness cap: exception-carrying storage is not a determining
            # relation (same discipline as lanes M/S/C)
            if len(diff) > 0.25 * W * H:
                per_plane.append({"plane": k, "kind": "none",
                                  "exceptions": len(diff),
                                  "note": "exception share above the 25% cap; model rejected"})
                exact_all = False
                continue
            desc = h.varint(30 + (1 if r[0] == "affine" else 2)) + h.varint(a) + \
                h.varint(b2) + h.varint(cc)
            if r[0] == "product":
                desc += h.varint(m) + h.varint(kk)
            excb = bytearray()
            for t in diff:
                excb += h.varint(t) + bytes([vals[t]])
            w = h.wire(desc, b"", bytes(excb))
            d2, i2, e2 = h.unwire(w["payload"], w["section_bytes"])
            rec = bytearray(base)
            q = 0
            while q < len(e2):
                pos, q = rv_at(e2, q)
                rec[pos] = e2[q]; q += 1
            exact = (bytes(rec) == vals)
            exact_all = exact_all and exact
            wire_total += w["L_total"]
            per_plane.append({"plane": k, "kind": r[0],
                              "params": list(r[1:]), "exceptions": len(diff),
                              "wire": w["L_total"], "exact": exact})
            exc_all += excb
        ev["search_count"] = sc
        ev["metrics"] = {"per_plane": per_plane, "channel_relations":
                         {"%d->%d=%d" % (xi, yi, d): len(chan_hits) for (xi, yi), d in chan_hits.items()}}
        ev["L_total"] = wire_total
        ev["exact"] = exact_all
        ev["level"] = "L2" if exact_all and per_plane else None
        if not exact_all and not any(p["kind"] != "none" for p in per_plane):
            ev["status"] = "not_triggered"
        if fid in NEG and ev["exact"]:
            ev["status"] = "defect"
            ev["notes"].append("G7: determining relation accepted on a negative control")
        # 2-adic alignment census (instrument row, always recorded)
        v0 = fx["planes"][0]
        al = {kk: round(sum(1 for x in v0 if x % (2 ** kk) == 0) / (W * H), 3)
              for kk in range(1, 9)}
        ev["metrics"]["two_adic_alignment_plane0"] = al
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_A05(fid):
    t0 = time.time()
    ev = h.ev_base("a", "A05", fid)
    ev["exact"] = True
    ev["level"] = "audit"
    ev["metrics"] = {
        "p2ab_ban": "probability-side factorized arms blocked (binding, P2-A/B closure)",
        "hp8r_ban": "no dense materialization",
        "subspace_fold_ban": "no low-rank decomposition, no dimensional reordering",
        "bz16_ban": "no backend-mixture mechanism"}
    return h.ev_finish(ev, t0)

DEV = (["f%02d" % n for n in range(1, 25)] + ["f%02d" % n for n in range(27, 41)])

def arms(phase):
    if phase == "dev":
        return [("A05", "all")] + [("A16", f) for f in DEV]
    return [("A16", f) for f in ("f45", "f41", "f42")]

def run(rung, fid):
    return {"A05": arm_A05, "A16": arm_A16}[rung](fid)
