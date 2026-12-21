#!/usr/bin/env python3
"""MNF-DP1 lane S — cellular sheaf compatibility.
S01 known-rule (f02), S02 blind partition/restriction/corrections
(mechanism S-c2/S-c3), S03 global-section census on the shared population.
Blind arms receive bytes only; acceptance requires exact reconstruction."""
import time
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

def apply_exc(rec, e2):
    q = 0
    while q < len(e2):
        pos, q = rv_at(e2, q)
        rec[pos] = e2[q]; q += 1
    return rec

def _tile_regen(W, H, T, cmap, sv, sh):
    """Regenerate the tile model (interior constants + seam affines, h-wins)."""
    tiles_r, tiles_c = H // T, W // T
    out = bytearray(W * H)
    for i in range(H):
        r = i // T
        for j in range(W):
            s = j // T
            if i % T == T - 1 and r < tiles_r - 1:
                out[i * W + j] = (sh[0] + sh[1] * s + sh[2] * r) % 256
            elif j % T == T - 1 and s < tiles_c - 1:
                out[i * W + j] = (sv[0] + sv[1] * s + sv[2] * r) % 256
            else:
                out[i * W + j] = cmap[min(r, tiles_r - 1)][min(s, tiles_c - 1)]
    return out

def _scan_partition(vals, W, H, T):
    """Blind partition scan: interior constancy + tile-affine + seam affines.
    Returns dict with model params + mismatch cells, or None."""
    if W % T or H % T:
        return None
    tiles_r, tiles_c = H // T, W // T
    # per-tile mode on non-seam cells
    from collections import Counter, defaultdict
    tcnt = defaultdict(Counter)
    for i in range(H):
        for j in range(W):
            if i % T == T - 1 and i // T < tiles_r - 1:
                continue  # h-seam row cells
            if j % T == T - 1 and j // T < tiles_c - 1:
                continue  # v-seam col cells
            tcnt[(i // T, j // T)][vals[i * W + j]] += 1
    tconst = {}
    for k, d in tcnt.items():
        tconst[k] = max(d.items(), key=lambda kv: kv[1])[0]
    interior_cells = sum(sum(d.values()) for d in tcnt.values())
    mism_interior = sum(sum(d.values()) - max(d.values()) for d in tcnt.values())
    if mism_interior > 0.02 * interior_cells:
        return None
    # tile constants via affine in (r,s): diff-mode per direction
    dE = Counter(); dS = Counter()
    for r in range(tiles_r):
        for s in range(tiles_c):
            if s + 1 < tiles_c and (r, s) in tconst and (r, s + 1) in tconst:
                dE[(tconst[(r, s + 1)] - tconst[(r, s)]) % 256] += 1
            if r + 1 < tiles_r and (r, s) in tconst and (r + 1, s) in tconst:
                dS[(tconst[(r + 1, s)] - tconst[(r, s)]) % 256] += 1
    if not dE or not dS:
        return None
    gE = dE.most_common(1)[0][0]; gS = dS.most_common(1)[0][0]
    ok_map = all((tconst[(r, s)] - (tconst[(0, 0)] + gE * s + gS * r)) % 256 == 0
                 for r in range(tiles_r) for s in range(tiles_c))
    if not ok_map:
        return None
    # seam columns: per (r,s) constant?  (only internal seams)
    def seam_scan(col=True):
        lines = defaultdict(Counter)
        for i in range(H):
            for j in range(W):
                if col and j % T == T - 1 and j // T < tiles_c - 1:
                    if not (i % T == T - 1 and i // T < tiles_r - 1):
                        lines[(i // T, j // T)][vals[i * W + j]] += 1
                if (not col) and i % T == T - 1 and i // T < tiles_r - 1:
                    lines[(i // T, j // T)][vals[i * W + j]] += 1
        vals_l = {}
        for k, d in lines.items():
            vals_l[k] = max(d.items(), key=lambda kv: kv[1])[0]
        return vals_l
    vvals = seam_scan(True)
    hvals = seam_scan(False)
    # affine fits on seam value tables
    def affine_of(tbl):
        if not tbl:
            return None
        xs = sorted({k[1] for k in tbl}); ys = sorted({k[0] for k in tbl})
        d1 = Counter(); d2 = Counter()
        for (yy, xx), v in tbl.items():
            if (yy, xx + 1) in tbl:
                d1[(tbl[(yy, xx + 1)] - v) % 256] += 1
            if (yy + 1, xx) in tbl:
                d2[(tbl[(yy + 1, xx)] - v) % 256] += 1
        if not d1 or not d2:
            return None
        g1 = d1.most_common(1)[0][0]; g2v = d2.most_common(1)[0][0]
        root = tbl[(ys[0], xs[0])]
        ok = all((v - (root + g1 * xx + g2v * yy)) % 256 == 0 for (yy, xx), v in tbl.items())
        return (root, g1, g2v) if ok else None
    sv = affine_of(vvals)
    sh = affine_of(hvals)
    if sv is None or sh is None:
        return None
    cmap = [[(tconst[(0, 0)] + gE * s + gS * r) % 256 for s in range(tiles_c)] for r in range(tiles_r)]
    regen = _tile_regen(W, H, T, cmap, sv, sh)
    exc = [(i, j) for i in range(H) for j in range(W) if regen[i * W + j] != vals[i * W + j]]
    if len(exc) > 0.05 * W * H:
        return None
    return {"T": T, "cmap": (tconst[(0, 0)], gE, gS), "sv": sv, "sh": sh,
            "exceptions": exc, "dof": {"tiles_1_free": 1, "maps": 6}}

def _arm_S_common(fid, census_only):
    t0 = time.time()
    ev = h.ev_base("s", "S03" if census_only else "S02", fid)
    try:
        fx = h.load(fid)
        W, H = fx["w"], fx["h"]
        vals = fx["planes"][0]
        sc = 0
        best = None
        for T in (20, 24, 32):
            sc += 1
            r = _scan_partition(vals, W, H, T)
            if r is not None and (best is None or len(r["exceptions"]) < len(best["exceptions"])):
                best = r
        ev["search_count"] = sc
        if best is None:
            ev["status"] = "not_triggered"
            ev["notes"].append("no frozen partition yields a consistent model within caps")
            return h.ev_finish(ev, t0)
        c0, gE, gS = best["cmap"]; v0, gvs, gvr = best["sv"]; h0, ghs, ghr = best["sh"]
        exc = best["exceptions"]
        if census_only:
            ev["metrics"] = {"T": best["T"], "cmap": list(best["cmap"]),
                             "sv": list(best["sv"]), "sh": list(best["sh"]),
                             "exceptions": len(exc),
                             "h0_dof_note": "transmitted: 1 root + 6 map bytes + T id"}
            ev["exact"] = True; ev["level"] = "census"
            return h.ev_finish(ev, t0)
        desc = h.varint(best["T"]) + h.varint(1)
        indep = bytes([c0, gE, gS, v0, gvs, gvr, h0, ghs, ghr])
        excb = bytearray()
        for (i, j) in sorted(exc):
            excb += h.varint(i * W + j) + bytes([vals[i * W + j]])
        w = h.wire(desc, indep, bytes(excb))
        d2, i2, e2 = h.unwire(w["payload"], w["section_bytes"])
        # desc = varint(T) + varint(flag); indep = 9 param bytes
        Tc, _q = rv_at(d2, 0)
        cmap0 = (i2[0], i2[1], i2[2])
        cmap = [[(cmap0[0] + cmap0[1] * s2 + cmap0[2] * r2) % 256
                 for s2 in range(W // Tc)] for r2 in range(H // Tc)]
        sv2 = (i2[3], i2[4], i2[5]); sh2b = (i2[6], i2[7], i2[8])
        rec = _tile_regen(W, H, Tc, cmap, sv2, sh2b)
        apply_exc(rec, e2)
        rec = bytes(rec)
        ev["exact"] = (rec == vals)
        ev["L_total"] = w["L_total"]
        ev["L_desc"], ev["L_indep"], ev["L_exc"] = w["L_desc"], w["L_indep"], w["L_exc"]
        ev["sections_ok"] = w["sections_ok"]
        ev["level"] = "L2" if ev["exact"] else None
        ev["metrics"] = {"T": best["T"], "exceptions": len(exc),
                         "correction_note": "corrections = mismatch set; each listed cell "
                         "necessary for exactness; global-section minimality NOT certified "
                         "(bounded alternative search not executed) — disclosed"}
        if fid in NEG and ev["exact"]:
            ev["status"] = "defect"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_S01(fid):
    """Known-rule on f02 (L1 gate): parameters from the population doc."""
    if fid != "f02":
        ev = h.ev_base("s", "S01", fid); ev["status"] = "not_triggered"
        return h.ev_finish(ev, time.time())
    t0 = time.time()
    ev = h.ev_base("s", "S01", fid)
    try:
        fx = h.load(fid)
        W, H = fx["w"], fx["h"]
        vals = fx["planes"][0]
        cmap = [[(0x3C + 7 * s + 13 * r) % 256 for s in range(8)] for r in range(8)]
        sv = (61, 17, 3); sh = (97, 5, 9)
        regen = _tile_regen(W, H, 24, cmap, sv, sh)
        exc = [(i, j) for i in range(H) for j in range(W) if regen[i * W + j] != vals[i * W + j]]
        desc = h.varint(24) + h.varint(1)
        indep = bytes([0x3C, 7, 13, 61, 17, 3, 97, 5, 9])
        excb = bytearray()
        for (i, j) in sorted(exc):
            excb += h.varint(i * W + j) + bytes([vals[i * W + j]])
        w = h.wire(desc, indep, bytes(excb))
        d2, i2, e2 = h.unwire(w["payload"], w["section_bytes"])
        Tc, _q = rv_at(d2, 0)
        cmap0 = (i2[0], i2[1], i2[2])
        cmap2 = [[(cmap0[0] + cmap0[1] * s2 + cmap0[2] * r2) % 256
                  for s2 in range(W // Tc)] for r2 in range(H // Tc)]
        rec = _tile_regen(W, H, Tc, cmap2, (i2[3], i2[4], i2[5]), (i2[6], i2[7], i2[8]))
        apply_exc(rec, e2)
        ev["exact"] = (bytes(rec) == vals)
        ev["L_total"] = w["L_total"]; ev["sections_ok"] = w["sections_ok"]
        ev["level"] = "L1"
        ev["metrics"] = {"corruption_cells": len(exc)}
        if not ev["exact"]:
            ev["status"] = "defect"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_S02(fid):
    return _arm_S_common(fid, False)

def arm_S03(fid):
    return _arm_S_common(fid, True)

DEV = ["f%02d" % n for n in range(1, 25)] + ["f%02d" % n for n in range(27, 41)]
QUAL = ["f44", "f41", "f42"]

def arms(phase):
    if phase == "dev":
        return ([("S01", "f02")] + [("S02", f) for f in ("f02", "f08", "f14")]
                + [("S03", f) for f in DEV])
    return [("S02", "f44")] + [("S03", f) for f in ("f41", "f42")]

def run(rung, fid):
    return {"S01": arm_S01, "S02": arm_S02, "S03": arm_S03}[rung](fid)
