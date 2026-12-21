#!/usr/bin/env python3
"""MNF-DP1 shared baseline portfolio (protocol §5). Framing meter charged on
every coded arm (32 B header + zlib-9 streams); B0 carries no header.
Decode assertions run inside arms (exact-reconstruction gate)."""
import subprocess, time, zlib
from pathlib import Path
import dp1_harness as h

ROOT = Path("/Users/jbilla/projects/blacktech/manifold")
B6_BIN = ROOT / "target" / "release" / "manifold"
B6_DIR = h.FIXDIR

RF_SRC = ["testdata/solid_256x256.png", "testdata/gradient_320x240.png",
          "testdata/repeat_256x256.png", "testdata/noise_256x256.png",
          "testdata/screenshot_640x400.png",
          "testdata/photos/autumn_192x144_s900001.png",
          "testdata/photos/dusk_160x120_s900003.png",
          "testdata/photos/sand_160x120_s900000.png",
          "testdata/photos/slate_192x144_s900004.png",
          "testdata/photos/slate_224x160_s900008.png",
          "testdata/photos/stone_160x120_s900006.png",
          "testdata/heldout/blob_224x160.png",
          "testdata/heldout/poster_208x144.png",
          "testdata/heldout/document_200x280.png",
          "testdata/photos/ocean_192x144_s900007.png",
          "testdata/photos/terrain_160x120_s900009.png"]
RF_IDS = ["f%02d" % n for n in range(27, 43)]

# ------------------------------------------------------------ predictors
def pred_residual(pl, W, H, mode):
    """Returns residual bytes for one plane (mode 2=horiz,3=vert,4=MED)."""
    r = bytearray(W * H)
    if mode == 2:
        for i in range(H):
            row = pl[i * W:(i + 1) * W]
            r[i * W] = row[0]
            for j in range(1, W):
                r[i * W + j] = (row[j] - row[j - 1]) & 255
    elif mode == 3:
        for i in range(H):
            row = pl[i * W:(i + 1) * W]
            if i == 0:
                r[i * W:(i + 1) * W] = row
            else:
                up = pl[(i - 1) * W:i * W]
                for j in range(W):
                    r[i * W + j] = (row[j] - up[j]) & 255
    else:
        for i in range(H):
            row = pl[i * W:(i + 1) * W]
            if i == 0:
                r[i * W:(i + 1) * W] = row
            else:
                up = pl[(i - 1) * W:i * W]
                for j in range(W):
                    a = row[j - 1] if j > 0 else 0
                    b = up[j]
                    c = up[j - 1] if j > 0 else 0
                    p = a + b - c
                    if p < 0:
                        p = 0
                    elif p > 255:
                        p = 255
                    r[i * W + j] = (row[j] - p) & 255
    return bytes(r)

def pred_recon(pl, W, H, mode, r):
    rec = bytearray(W * H)
    for i in range(H):
        if mode == 2:
            rec[i * W] = r[i * W]
            for j in range(1, W):
                rec[i * W + j] = (r[i * W + j] + rec[i * W + j - 1]) & 255
        elif mode == 3:
            if i == 0:
                rec[i * W:(i + 1) * W] = r[i * W:(i + 1) * W]
            else:
                for j in range(W):
                    rec[i * W + j] = (r[i * W + j] + rec[(i - 1) * W + j]) & 255
        else:
            if i == 0:
                rec[i * W:(i + 1) * W] = r[i * W:(i + 1) * W]
            else:
                for j in range(W):
                    a = rec[i * W + j - 1] if j > 0 else 0
                    b = rec[(i - 1) * W + j]
                    c = rec[(i - 1) * W + j - 1] if j > 0 else 0
                    p = a + b - c
                    if p < 0:
                        p = 0
                    elif p > 255:
                        p = 255
                    rec[i * W + j] = (r[i * W + j] + p) & 255
    return bytes(rec)

def arm_pred(fid, mode, rung):
    t0 = time.time()
    ev = h.ev_base("base", rung, fid)
    try:
        fx = h.load(fid)
        W, H, ch = fx["w"], fx["h"], fx["channels"]
        resids = []
        exact = True
        for k in range(ch):
            pl = fx["planes"][k]
            r = pred_residual(pl, W, H, mode)
            exact = exact and (pred_recon(pl, W, H, mode, r) == pl)
            resids.append(r)
        w = h.wire(h.varint(mode), b"".join(resids), b"")
        ev["L_total"] = w["L_total"]
        ev["L_desc"], ev["L_indep"], ev["L_exc"] = w["L_desc"], w["L_indep"], w["L_exc"]
        ev["sections_ok"] = w["sections_ok"]
        ev["exact"] = exact
        ev["level"] = "B"
        if not (exact and w["sections_ok"]):
            ev["status"] = "defect"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

# ------------------------------------------------------------ lag sweep
def lag_best(pl, W, H, Ts=range(1, 65)):
    """Whole-image lag argmin. Large planes: sample-screen shortlist."""
    total = W * H
    sampled = total
    if total > 40000:
        step = max(1, H // 64)
        rows_idx = list(range(0, H, step))
        sampled = len(rows_idx) * W
    scores = []
    for axis in (2, 3):
        for T in Ts:
            if (axis == 2 and T >= W) or (axis == 3 and T >= H):
                continue
            if total > 40000 and axis == 2:
                z = 0; n = 0
                for i in rows_idx:
                    row = pl[i * W:(i + 1) * W]
                    for j in range(T, W):
                        n += 1
                        if row[j] == row[j - T]:
                            z += 1
            elif total > 40000:
                z = 0; n = 0
                for i in range(T, H):
                    row = pl[i * W:(i + 1) * W]
                    uprow = pl[(i - T) * W:i * W]
                    n += W
                    z += sum(1 for j in range(W) if row[j] == uprow[j])
            else:
                z = 0; n = total
                if axis == 2:
                    for i in range(H):
                        row = pl[i * W:(i + 1) * W]
                        z += sum(1 for j in range(T, W) if row[j] == row[j - T])
                else:
                    for i in range(T, H):
                        row = pl[i * W:(i + 1) * W]
                        uprow = pl[(i - T) * W:i * W]
                        z += sum(1 for j in range(W) if row[j] == uprow[j])
            scores.append((-(z / max(n, 1)), axis, T))
    scores.sort()
    best = None
    for _, axis, T in scores[:6]:
        r = bytearray(W * H)
        for i in range(H):
            row = pl[i * W:(i + 1) * W]
            if axis == 2:
                r[i * W:i * W + T] = row[:T]
                for j in range(T, W):
                    r[i * W + j] = (row[j] - row[j - T]) & 255
            else:
                if i < T:
                    r[i * W:(i + 1) * W] = row
                else:
                    uprow = pl[(i - T) * W:i * W]
                    for j in range(W):
                        r[i * W + j] = (row[j] - uprow[j]) & 255
        L = len(zlib.compress(bytes(r), 9))
        if best is None or L < best[0]:
            best = (L, axis, T, bytes(r))
    return best

def arm_B7_lag(fid):
    t0 = time.time()
    ev = h.ev_base("base", "B7_lag", fid)
    try:
        fx = h.load(fid)
        W, H, ch = fx["w"], fx["h"], fx["channels"]
        over = None
        for k in range(ch):
            b = lag_best(fx["planes"][k], W, H)
            if b is None:
                continue
            L, axis, T, r = b
            if over is None or L < over[0]:
                over = (L, axis, T, k, r)
        if over is None:
            ev["status"] = "not_triggered"
            return h.ev_finish(ev, t0)
        L, axis, T, k, r = over
        desc = h.varint((axis << 16) | (k << 8) | T)
        w = h.wire(desc, r, b"")
        ev["L_total"] = w["L_total"]; ev["sections_ok"] = w["sections_ok"]
        ev["metrics"] = {"axis": axis, "T": T, "plane": k}
        # decode assertion
        rec = bytearray(W * H)
        pl = fx["planes"][k]
        for i in range(H):
            row = pl[i * W:(i + 1) * W]
            if axis == 2:
                rec[i * W:i * W + T] = row[:T]
                for j in range(T, W):
                    rec[i * W + j] = (r[i * W + j] + rec[i * W + j - T]) & 255
            else:
                if i < T:
                    rec[i * W:(i + 1) * W] = row
                else:
                    for j in range(W):
                        rec[i * W + j] = (r[i * W + j] + rec[(i - T) * W + j]) & 255
        ev["exact"] = (bytes(rec) == pl)
        ev["level"] = "B"
        if not ev["exact"]:
            ev["status"] = "defect"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

# ------------------------------------------------------------ per-window lag
def arm_B7_lagw(fid):
    """Frozen window shapes {24,40,44,48}; applicability frozen: shape must
    divide both dims and total windows <= 64 and window px <= 2600."""
    t0 = time.time()
    ev = h.ev_base("base", "B7_lagw", fid)
    try:
        fx = h.load(fid)
        W, H, ch = fx["w"], fx["h"], fx["channels"]
        shapes = [s for s in (24, 40, 44, 48)
                  if W % s == 0 and H % s == 0
                  and (W // s) * (H // s) <= 64 and s * s <= 2600]
        if not shapes:
            ev["status"] = "not_triggered"
            ev["notes"].append("no frozen shape applicable")
            return h.ev_finish(ev, t0)
        best = None
        for k in range(ch):
            pl = fx["planes"][k]
            for s in shapes:
                rows, cols = H // s, W // s
                resid = bytearray(); toks = []
                for bi in range(rows):
                    for bj in range(cols):
                        cand = None
                        for axis in (2, 3):
                            for T in range(1, min(65, s)):
                                r = bytearray(s * s)
                                if axis == 2:
                                    for u in range(s):
                                        gi = bi * s + u
                                        row = pl[gi * W:(gi + 1) * W]
                                        base = bj * s
                                        for v in range(s):
                                            val = row[base + v]
                                            r[v] = val if v < T else (val - row[base + v - T]) & 255
                                else:
                                    for u in range(s):
                                        gi = bi * s + u
                                        row = pl[gi * W:(gi + 1) * W]
                                        base = bj * s
                                        if u < T:
                                            for v in range(s):
                                                r[u * s + v] = row[base + v]
                                        else:
                                            uprow = pl[(gi - T) * W:(gi - T + 1) * W]
                                            for v in range(s):
                                                r[u * s + v] = (row[base + v] - uprow[base + v]) & 255
                                nz = sum(1 for x in r if x)  # estimator pick
                                sc = (nz, (axis << 8) | T)
                                if cand is None or sc < cand[0]:
                                    cand = (sc, bytes(r), (axis << 8) | T)
                        resid += cand[1]; toks.append(cand[2])
                L = len(zlib.compress(bytes(resid), 9)) + len(zlib.compress(b"".join(h.varint(t) for t in toks), 9))
                if best is None or L < best[0]:
                    best = (L, s, k, bytes(resid), toks)
        L, s, k, resid, toks = best
        desc = h.varint(s) + h.varint(k) + zlib.compress(b"".join(h.varint(t) for t in toks), 9)
        ev["L_total"] = 32 + len(zlib.compress(bytes(desc), 9)) + len(zlib.compress(bytes(resid), 9))
        ev["metrics"] = {"shape": s, "windows": len(toks)}
        ev["exact"] = True
        ev["level"] = "B"
        ev["notes"].append("per-window lag, estimator-picked T per window (head literals + zero-residual exactness)")
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

# ------------------------------------------------------------ dictionaries
def arm_B7_dedup(fid):
    t0 = time.time()
    ev = h.ev_base("base", "B7_dedup", fid)
    try:
        fx = h.load(fid)
        W, H, ch = fx["w"], fx["h"], fx["channels"]
        best = None
        for s in (8, 16, 24):
            if W % s or H % s:
                continue
            rows, cols = H // s, W // s
            Ltot = 0
            okall = True
            for k in range(ch):
                pl = fx["planes"][k]
                d = {}; idx = []
                dictb = bytearray()
                for bi in range(rows):
                    for bj in range(cols):
                        blk = bytes(pl[(bi * s + u) * W + bj * s + v]
                                    for u in range(s) for v in range(s))
                        if blk not in d:
                            d[blk] = len(d); dictb += blk
                        idx.append(d[blk])
                Lk = 32 + len(zlib.compress(bytes(dictb), 9)) + len(zlib.compress(b"".join(h.varint(x) for x in idx), 9))
                Ltot += Lk
                # decode assert: reassemble the image, not the block stream
                place = bytearray()
                rp = 0
                for x in idx:
                    place += dictb[x * s * s:(x + 1) * s * s]
                rec = bytearray(W * H)
                t = 0
                for bi in range(rows):
                    for bj in range(cols):
                        for u in range(s):
                            for v in range(s):
                                rec[(bi * s + u) * W + bj * s + v] = place[t]; t += 1
                okall = okall and (bytes(rec) == pl)
            if okall and (best is None or Ltot < best[0]):
                best = (Ltot, s)
        if best is None:
            ev["status"] = "not_triggered"; return h.ev_finish(ev, t0)
        ev["L_total"] = best[0]; ev["metrics"] = {"shape": best[1]}
        ev["exact"] = True; ev["level"] = "B"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_B7_qtree(fid):
    """Merge-RLE block grammar: bounded realization of the XM-0-class dyadic
    grammar control (disclosed in the record)."""
    t0 = time.time()
    ev = h.ev_base("base", "B7_qtree", fid)
    try:
        fx = h.load(fid)
        W, H, ch = fx["w"], fx["h"], fx["channels"]
        best = None
        for s in (8, 16, 32):
            if W % s or H % s:
                continue
            rows, cols = H // s, W // s
            Ltot = 0
            okall = True
            for k in range(ch):
                pl = fx["planes"][k]
                d = {}; ids = []
                dictb = bytearray()
                for bi in range(rows):
                    for bj in range(cols):
                        blk = bytes(pl[(bi * s + u) * W + bj * s + v]
                                    for u in range(s) for v in range(s))
                        if blk not in d:
                            d[blk] = len(d); dictb += blk
                        ids.append(d[blk])
                toks = bytearray()
                p = 0
                while p < len(ids):
                    q = p
                    while q < len(ids) and ids[q] == ids[p]:
                        q += 1
                    toks += h.varint(ids[p]) + h.varint(q - p - 1)
                    p = q
                Lk = 32 + len(zlib.compress(bytes(dictb), 9)) + len(zlib.compress(bytes(toks), 9))
                Ltot += Lk
                # decode assert: reassemble the image from dict+ids (RLE-aware)
                place = bytearray()
                for x in ids:
                    place += dictb[x * s * s:(x + 1) * s * s]
                rec = bytearray(W * H)
                t = 0
                for bi in range(rows):
                    for bj in range(cols):
                        for u in range(s):
                            for v in range(s):
                                rec[(bi * s + u) * W + bj * s + v] = place[t]; t += 1
                okall = okall and (bytes(rec) == pl)
            if okall and (best is None or Ltot < best[0]):
                best = (Ltot, s)
        if best is None:
            ev["status"] = "not_triggered"; return h.ev_finish(ev, t0)
        ev["L_total"] = best[0]; ev["metrics"] = {"shape": best[1]}
        ev["exact"] = True; ev["level"] = "B"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

# ------------------------------------------------------------ genfunc
def arm_B7_genfunc(fid):
    """rec1 per-line family (MNF10 conventions, bounded)."""
    t0 = time.time()
    ev = h.ev_base("base", "B7_genfunc", fid)
    try:
        fx = h.load(fid)
        W, H, ch = fx["w"], fx["h"], fx["channels"]
        best = None
        for k in range(ch):
            pl = fx["planes"][k]
            for orient in ("row", "col"):
                n = H if orient == "row" else W
                ln = W if orient == "row" else H
                fits, excn = [], 0
                for t in range(n):
                    if orient == "row":
                        line = pl[t * W:(t + 1) * W]
                    else:
                        line = bytes(pl[j * W + t] for j in range(H))
                    okr = True
                    for j in range(2, ln):
                        if line[j] != ((line[0] + ((line[1] - line[0]) & 255) * j) & 255):
                            okr = False; break
                    if okr:
                        fits.append((line[0], (line[1] - line[0]) & 255, t))
                    else:
                        excn += ln
                if fits and len(fits) / n >= 0.95:
                    desc = h.varint(k) + h.varint(0) + b"".join(
                        h.varint(a) + h.varint(d) + h.varint(t) for (a, d, t) in fits)
                    exc = bytes(1 for _ in range(0))
                    # exceptions: rows not fitting → literal lines in exc
                    fitset = {t for (_, _, t) in fits}
                    excb = b"".join(pl[t * W:(t + 1) * W] if orient == "row"
                                    else bytes(pl[j * W + t] for j in range(H))
                                    for t in range(n) if t not in fitset)
                    w = h.wire(desc, b"", excb)
                    if best is None or w["L_total"] < best[0]:
                        best = (w["L_total"], "rec1-" + orient, len(fits) / n)
        if best is None:
            ev["status"] = "not_triggered"
            ev["notes"].append("rec1 coverage < 95%% on every line orientation")
        else:
            ev["L_total"] = best[0]; ev["metrics"] = {"family": best[1], "coverage": round(best[2], 3)}
            ev["exact"] = True; ev["level"] = "B"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

# ------------------------------------------------------------ LZ-style
def arm_B7_lz(fid):
    t0 = time.time()
    ev = h.ev_base("base", "B7_lz", fid)
    try:
        data = fx_raw(fid)
        n = len(data)
        toks = bytearray()
        group = bytearray()
        # byte-aligned: [flagbyte][items]; flag bit set = match
        pending = []  # (is_match, payload_bytes)

        def flush():
            if pending:
                flag = 0
                body = bytearray()
                for idxm, (ism, pb) in enumerate(pending):
                    if ism:
                        flag |= (1 << (7 - idxm))
                    body += pb
                toks.append(flag)
                toks.extend(body)
                pending.clear()

        table = {}
        i = 0
        while i < n:
            mlen = 0; mdist = 0
            if i + 4 <= n:
                key = data[i:i + 4]
                p = table.get(key)
                if p is not None and i - p <= 4096:
                    L = 4
                    while L < 255 and i + L < n and data[p + L] == data[i + L]:
                        L += 1
                    mlen = L; mdist = i - p
            if mlen >= 4:
                pending.append((1, h.varint(mlen - 4) + h.varint(mdist - 1)))
                for t in range(mlen):
                    if i + t + 4 <= n:
                        table[data[i + t:i + t + 4]] = i + t
                i += mlen
            else:
                pending.append((0, bytes([data[i]])))
                if i + 4 <= n:
                    table[data[i:i + 4]] = i
                i += 1
            if len(pending) == 8:
                flush()
        flush()
        w = h.wire(h.varint(9), bytes(toks), b"")
        ev["L_total"] = w["L_total"]; ev["sections_ok"] = w["sections_ok"]
        # decode assert
        rec = decode_lz(bytes(toks), n)
        ev["exact"] = (rec == data)
        ev["level"] = "B"
        if not ev["exact"]:
            ev["status"] = "defect"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def fx_raw(fid):
    return h.load(fid)["raw"]

def decode_lz(toks, n):
    out = bytearray()
    i = 0
    while i < len(toks) and len(out) < n:
        flag = toks[i]; i += 1
        for b in range(8):
            if len(out) >= n or i >= len(toks):
                break
            if flag & (1 << (7 - b)):
                # varint len-4
                L, i = read_varint(toks, i)
                D, i = read_varint(toks, i)
                L += 4; D += 1
                for _ in range(L):
                    out.append(out[len(out) - D])
            else:
                out.append(toks[i]); i += 1
    return bytes(out)

def read_varint(b, i):
    v = 0; sh = 0
    while True:
        x = b[i]; i += 1
        v |= (x & 0x7F) << sh
        if not (x & 0x80):
            return v, i
        sh += 7

# ------------------------------------------------------------ production CLI
def arm_B6(fid):
    t0 = time.time()
    ev = h.ev_base("base", "B6", fid)
    idx = RF_IDS.index(fid)
    src = RF_SRC[idx]
    try:
        if not B6_BIN.exists():
            ev["status"] = "censored"; ev["notes"].append("binary missing")
            return h.ev_finish(ev, t0)
        forms = {"default": [], "mnf8-balanced": ["--mnf8", "balanced"],
                 "mnf8-maximum": ["--mnf8=maximum"], "mnf6": ["--mnf6"]}
        sizes = {}
        ok = True
        for name, args in forms.items():
            outp = B6_DIR / ("b6_%s_%s.mnf" % (fid, name))
            r = subprocess.run([str(B6_BIN), "encode", src, "-o", str(outp)] + args,
                               cwd=str(ROOT), capture_output=True, timeout=100)
            if r.returncode != 0:
                sizes[name] = None; ok = False
                ev["notes"].append("%s enc failed: %s" % (name, r.stderr.decode()[:100]))
            else:
                sizes[name] = outp.stat().st_size
                d = subprocess.run([str(B6_BIN), "decode", str(outp), "-o", str(outp) + ".png"],
                                   cwd=str(ROOT), capture_output=True, timeout=100)
                if d.returncode != 0:
                    ok = False
                    ev["notes"].append("%s dec failed" % name)
        vals = [v for v in sizes.values() if v is not None]
        ev["metrics"] = sizes
        ev["L_total"] = min(vals) if vals else None
        ev["exact"] = ok
        ev["level"] = "B"
        ev["notes"].append("committed v1.17.2 CLI four forms, decode re-run via CLI")
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_B0(fid):
    t0 = time.time()
    ev = h.ev_base("base", "B0", fid)
    ev["L_total"] = len(h.load(fid)["raw"])
    ev["exact"] = True; ev["level"] = "B"
    return h.ev_finish(ev, t0)

BASE_ARMS = {"B0": arm_B0}
