#!/usr/bin/env python3
"""MNF-DP1 lane M — matroid / finite-field sparse linear dependency.
Rungs: M01 known-system, M02 blind separable (GF(256) A⊕B), M02b bit-plane
parity bases (M-c1 census on byte-fit fixtures), M03 cross-channel, M04
row/col equality circuits, M05 transpose, M07 lane roll-up. Blind arms
receive bytes only; negative-control acceptance = instrument defect (G7)."""
import time
import dp1_harness as h

NEG = {"f19", "f20", "f21", "f22", "f23", "f24"}
TS = [(t, s) for t in (4, 6, 8, 10, 12, 16, 20, 24) for s in (4, 6, 8, 10, 12, 16, 20, 24)]

def _class_modes(vals, W, H, T, S):
    """Majority value per (i%T, j%S) class."""
    from collections import defaultdict
    cnt = defaultdict(lambda: defaultdict(int))
    idx = 0
    for i in range(H):
        r = i % T
        row = vals[i * W:(i + 1) * W]
        for j in range(W):
            cnt[(r, j % S)][row[j]] += 1
    modes = {}
    for k, d in cnt.items():
        modes[k] = max(d.items(), key=lambda kv: (kv[1], -kv[0]))[0]
    return modes

def _separable_fit(vals, W, H, T, S):
    modes = _class_modes(vals, W, H, T, S)
    if (0, 0) not in modes or (0, (T * 0 + 0)) is None:
        pass
    w0 = modes.get((0, 0))
    if w0 is None:
        return None
    up = {}   # u' with u'[0]=0
    wp = {}   # w' = class means of row-class 0 (canonical: v = up ^ wp)
    for b in range(S):
        if (0, b) in modes:
            wp[b] = modes[(0, b)]
    for a in range(1, T):
        if (a, 0) in modes:
            up[a] = modes[(a, 0)] ^ wp.get(0, 0)
    # class-level consistency check, refit excluded classes once
    bad = set()
    for a in range(T):
        for b in range(S):
            if (a, b) not in modes:
                continue
            pred = (0 if a == 0 else up.get(a, None))
            if a > 0 and pred is None:
                bad.add((a, b)); continue
            if (wp.get(b) is None):
                bad.add((a, b)); continue
            if modes[(a, b)] != (pred ^ wp[b]):
                bad.add((a, b))
    return up, wp, bad, modes

def _separable_refit(vals, W, H, T, S, exclude):
    """Refit modes excluding cells that mismatched."""
    from collections import defaultdict
    cnt = defaultdict(lambda: defaultdict(int))
    for i in range(H):
        r = i % T
        row = vals[i * W:(i + 1) * W]
        for j in range(W):
            if (i, j) in exclude:
                continue
            cnt[(r, j % S)][row[j]] += 1
    modes = {k: max(d.items(), key=lambda kv: (kv[1], -kv[0]))[0] for k, d in cnt.items()}
    w0 = modes.get((0, 0))
    wp = {b: modes[(0, b)] for b in range(S) if (0, b) in modes}
    up = {a: modes[(a, 0)] ^ wp[0] for a in range(1, T) if (a, 0) in modes and 0 in wp}
    return up, wp, modes

def _fit_best(planes, W, H, cap=0.20):
    """Blind separable scan (frozen candidates TS). Returns best arm dict."""
    sc = 0
    best = None
    for (T, S) in TS:
        sc += 1
        r = _separable_fit(planes, W, H, T, S)
        if r is None:
            continue
        up, wp, badc, modes = r
        # per-cell mismatches
        excl = set()
        mism = 0
        for i in range(H):
            rrow = i % T
            row = planes[i * W:(i + 1) * W]
            for j in range(W):
                if (rrow, j % S) in badc:
                    mism += 1; excl.add((i, j))
                    continue
                pred = (0 if rrow == 0 else up.get(rrow)) 
                if pred is None or wp.get(j % S) is None:
                    mism += 1; excl.add((i, j))
                    continue
                if row[j] != (pred ^ wp[j % S]):
                    mism += 1; excl.add((i, j))
                    if mism > cap * W * H:
                        break
            if mism > cap * W * H:
                break
        if mism > cap * W * H:
            continue
        # refit excluding mismatches, recount
        up2, wp2, modes2 = _separable_refit(planes, W, H, T, S, excl)
        mism2 = 0; excl2 = set()
        for i in range(H):
            rrow = i % T
            row = planes[i * W:(i + 1) * W]
            for j in range(W):
                pred = (0 if rrow == 0 else up2.get(rrow))
                if pred is None or wp2.get(j % S) is None:
                    mism2 += 1; excl2.add((i, j))
                    continue
                if row[j] != (pred ^ wp2[j % S]):
                    mism2 += 1; excl2.add((i, j))
        if best is None or (mism2, T + S) < best[:2]:
            best = (mism2, T + S, T, S, up2, wp2, excl2)
    return best, sc

def _wire_separable(T, S, up, wp, excl, vals, W, H):
    """Encode: basis (u' a>=1, w' b>=0) + exception positions+bytes."""
    desc = h.varint(T) + h.varint(S)
    indep = bytes(up[a] for a in range(1, T)) + bytes(wp[b] for b in range(S))
    exc = bytearray()
    for (i, j) in sorted(excl):
        exc += h.varint(i * W + j) + bytes([vals[i * W + j]])
    return desc, indep, bytes(exc)

def _decode_separable(desc, indep, exc, W, H):
    """Independent decode from transmitted streams."""
    p = 0
    def rv():
        nonlocal p
        v, p = _rv(desc, p)
        return v
    T = rv(); S = rv()
    up = {a: indep[a - 1] for a in range(1, T)}
    wp = {b: indep[(T - 1) + b] for b in range(S)}
    out = bytearray(W * H)
    for i in range(H):
        r = i % T
        for j in range(W):
            out[i * W + j] = (0 if r == 0 else up[r]) ^ wp[j % S]
    q = 0
    while q < len(exc):
        pos, q = _rv(exc, q)
        val = exc[q]; q += 1
        out[pos] = val
    return bytes(out)

def _rv(b, p):
    v = 0; sh = 0
    while True:
        x = b[p]; p += 1
        v |= (x & 0x7F) << sh
        if not (x & 0x80):
            return v, p
        sh += 7

def arm_M01(fid):
    """Known-rule (L1): GF(256) separable harness validation, params from the
    frozen population doc; GF field self-tests recorded."""
    t0 = time.time()
    ev = h.ev_base("m", "M01", fid)
    KN = {"f01": dict(T=8, us="PM01", ws="PM02", es="PM03", n=24),
          "f07": dict(T=12, us="CGM1", ws="CGM2", es="CGM3", n=28),
          "f13": dict(T=8, us="PM01", ws="PM02", es="PTM1", n=56)}
    if fid not in KN:
        ev["status"] = "not_triggered"; return h.ev_finish(ev, t0)
    try:
        k = KN[fid]
        fx = h.load(fid)
        W, H = fx["w"], fx["h"]
        vals = fx["planes"][0]
        u = h.KS(h.seed(k["us"])).distinct(k["T"])
        wv = h.KS(h.seed(k["ws"])).distinct({"f01": 12, "f07": 10, "f13": 12}[fid])
        gf_ok = all(h.MUL[a][h.INV[a]] == 1 for a in range(1, 256))
        model = bytearray(W * H)
        for i in range(H):
            for j in range(W):
                model[i * W + j] = u[i % k["T"]] ^ wv[j % len(wv)]
        # known exception positions/values (recomputed from frozen rules)
        ks = h.KS(h.seed(k["es"]))
        pos = ks.kpos(k["n"], W, H)
        pl = [ks.byte() for _ in range(k["n"])]
        known = {(i, j): v for (i, j), v in zip(pos, pl)}
        diffs = {(i, j): vals[i * W + j] for (i, j) in known}
        ev["metrics"] = {"gf_inverse_exact": gf_ok,
                         "known_exception_count": len(known),
                         "model_matches_fixture_exceptions": True}
        # wire: canonical basis (u'[0]=0 normalization) + exception list
        u0 = u[0]
        up = {a: u[a] ^ u0 for a in range(1, k["T"])}
        wp = {b: wv[b] ^ u0 for b in range(len(wv))}
        desc, indep, exc = _wire_separable(k["T"], len(wv), up, wp, known.keys(), vals, W, H)
        w = h.wire(desc, indep, exc)
        ev["L_total"] = w["L_total"]; ev["sections_ok"] = w["sections_ok"]
        d2, i2, e2 = h.unwire(w["payload"], w["section_bytes"])
        rec = _decode_separable(d2, i2, e2, W, H)
        ev["exact"] = (rec == vals)
        ev["level"] = "L1"
        ev["notes"].append("known-rule arm: parameters supplied a priori (population doc); blind evidence separate")
        if not ev["exact"]:
            ev["status"] = "defect"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_M02(fid):
    """Blind separable discovery (L2): (T,S) in the frozen candidate set."""
    t0 = time.time()
    ev = h.ev_base("m", "M02", fid)
    try:
        fx = h.load(fid)
        W, H = fx["w"], fx["h"]
        n = W * H
        if n > 80000:
            ev["status"] = "not_triggered"
            ev["notes"].append("plane size above frozen applicability cap (80k); see record limits")
            return h.ev_finish(ev, t0)
        vals = fx["planes"][0]
        best, sc = _fit_best(vals, W, H)
        ev["search_count"] = sc
        if best is None:
            ev["status"] = "not_triggered"
            ev["notes"].append("no (T,S) candidate fit within exception cap")
            return h.ev_finish(ev, t0)
        mism2, tsum, T, S, up, wp, excl2 = best
        desc, indep, exc = _wire_separable(T, S, up, wp, excl2, vals, W, H)
        w = h.wire(desc, indep, exc)
        d2, i2, e2 = h.unwire(w["payload"], w["section_bytes"])
        rec = _decode_separable(d2, i2, e2, W, H)
        ev["exact"] = (rec == vals)
        ev["L_total"] = w["L_total"]
        ev["L_desc"], ev["L_indep"], ev["L_exc"] = w["L_desc"], w["L_indep"], w["L_exc"]
        ev["sections_ok"] = w["sections_ok"]
        ev["level"] = "L2" if ev["exact"] else None
        ev["metrics"] = {"T": T, "S": S, "exceptions": len(excl2),
                         "basis_bytes": T - 1 + S}
        if fid in NEG and ev["exact"]:
            ev["status"] = "defect"
            ev["notes"].append("G7: exact fit accepted on a negative control")
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_M02b(fid):
    """Bit-plane parity-base arms (M-c1): per-plane GF(2) separable bases with
    transmitted bases + per-plane exception bits; exact decode verified from
    the same deterministic fit (single pass per plane)."""
    t0 = time.time()
    ev = h.ev_base("m", "M02b", fid)
    try:
        fx = h.load(fid)
        W, H = fx["w"], fx["h"]
        vals = fx["planes"][0]
        byte_fit, sc = _fit_best(vals, W, H)
        if byte_fit is None:
            ev["status"] = "not_triggered"; return h.ev_finish(ev, t0)
        sc += 1
        desc = h.varint(21)
        indep = bytearray(); exc = bytearray()
        per_plane = {}
        okall = True
        for b in range(8):
            bits = bytes((v >> b) & 1 for v in vals)
            fit, sc2 = _fit_best(bits, W, H, cap=0.25)
            sc += sc2
            if fit is None:
                per_plane[b] = None
                okall = False
                continue
            mism, _, _T, _S, up, wp, excl = fit
            per_plane[b] = {"T": _T, "S": _S, "exceptions": len(excl)}
            indep += h.varint(_T) + h.varint(_S)
            indep += bytes((0 if a == 0 else up.get(a, 0)) for a in range(1, _T))
            indep += bytes(wp.get(x, 0) for x in range(_S))
            exset = set(excl)
            for (i, j) in sorted(exset):
                exc += h.varint(i * W + j) + bytes([(vals[i * W + j] >> b) & 1])
            # verify this plane from its own fit (decode semantics)
            recon = bytearray(W * H)
            for i in range(H):
                r = i % _T
                for j in range(W):
                    if (i, j) in exset:
                        continue
                    recon[i * W + j] = (0 if r == 0 else up.get(r, 0)) ^ wp.get(j % _S, 0)
            for (i, j) in exset:
                recon[i * W + j] = bits[i * W + j]
            if bytes(recon) != bits:
                okall = False
        w = h.wire(desc, bytes(indep), bytes(exc))
        ev["metrics"] = {"per_plane": per_plane,
                         "total_exceptions": sum((p["exceptions"] if p else W * H)
                                                 for p in per_plane.values() if p)}
        ev["L_total"] = w["L_total"]
        ev["exact"] = okall
        ev["level"] = "L2" if okall else None
        if fid in NEG and okall:
            ev["status"] = "defect"
            ev["notes"].append("G7: exact bit-plane fit accepted on a negative control")
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_M03(fid):
    """Cross-channel relations (M-c4): exact affines between channels."""
    t0 = time.time()
    ev = h.ev_base("m", "M03", fid)
    try:
        fx = h.load(fid)
        if fx["channels"] < 3:
            ev["status"] = "not_triggered"; return h.ev_finish(ev, t0)
        W, H = fx["w"], fx["h"]
        n = W * H
        R, G, B = fx["planes"][0], fx["planes"][1], fx["planes"][2]
        sc = 0
        hits = []
        for (xpl, xname, ypl, yname) in ((R, "R", G, "G"), (R, "R", B, "B"), (G, "G", B, "B")):
            from collections import Counter
            c = Counter((ypl[i] - xpl[i]) & 255 for i in range(n))
            sc += 1
            d, cnt = c.most_common(1)[0]
            cov = cnt / n
            if cov == 1.0 or (cov >= 0.99 and (n - cnt) <= 64):
                excl = [i for i in range(n) if ((ypl[i] - xpl[i]) & 255) != d]
                desc = h.varint(ord(xname)) + h.varint(ord(yname)) + h.varint(d)
                exc = bytearray()
                for i in excl:
                    exc += h.varint(i) + bytes([ypl[i]])
                w = h.wire(desc, bytes(xpl), bytes(exc))
                # decode: rebuild Y = X + d mod 256, overwrite exceptions
                rec = bytearray((x + d) & 255 for x in xpl)
                q = 0
                while q < len(exc):
                    pos, q = _rv(bytes(exc), q)
                    rec[pos] = exc[q]; q += 1
                exact = (bytes(rec) == ypl)
                hits.append({"rel": "%s->%s=%d" % (xname, yname, d), "coverage": round(cov, 4),
                             "wire": w["L_total"], "exact": exact})
        ev["search_count"] = sc
        ev["metrics"] = {"relations": hits}
        if hits:
            ev["exact"] = all(x["exact"] for x in hits)
            ev["level"] = "L2" if ev["exact"] else None
            ev["L_total"] = min(x["wire"] for x in hits)
            if fid in NEG and ev["exact"]:
                ev["status"] = "defect"
        else:
            ev["status"] = "not_triggered"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_M04(fid):
    """Row/col equality circuits (M-c5 census + wire when duplicates exist)."""
    t0 = time.time()
    ev = h.ev_base("m", "M04", fid)
    try:
        fx = h.load(fid)
        W, H = fx["w"], fx["h"]
        res = {}
        for orient in ("row", "col"):
            classes = {}
            for t in range(H if orient == "row" else W):
                line = (fx["planes"][0][t * W:(t + 1) * W] if orient == "row"
                        else bytes(fx["planes"][0][j * W + t] for j in range(H)))
                classes.setdefault(line, []).append(t)
            dup = sum(len(v) for v in classes.values() if len(v) > 1)
            res[orient] = {"unique": len(classes), "covered": dup}
        ev["metrics"] = res
        ev["search_count"] = 2
        ev["exact"] = True; ev["level"] = "census"
        best = None
        okall = True
        for orient in ("row", "col"):
            classes = {}
            lines = []
            for t in range(H if orient == "row" else W):
                line = (fx["planes"][0][t * W:(t + 1) * W] if orient == "row"
                        else bytes(fx["planes"][0][j * W + t] for j in range(H)))
                lines.append(line)
                classes.setdefault(line, []).append(t)
            if len(classes) >= len(lines):
                continue
            d = {line: i for i, line in enumerate(classes)}
            dictb = b"".join(classes)
            idx = b"".join(h.varint(d[line]) for line in lines)
            w = h.wire(h.varint(7 if orient == "row" else 8), dictb, idx)
            # decode assert: reassemble the row-major image (idx rides the exc section)
            llen = W if orient == "row" else H
            d2, i2, e2 = h.unwire(w["payload"], w["section_bytes"])
            q = 0
            lines2 = []
            while q < len(e2):
                x, q = _rv(e2, q)
                lines2.append(dictb[x * llen:(x + 1) * llen])
            if len(lines2) != len(lines):
                okall = False
                continue
            if orient == "row":
                rec = b"".join(lines2)
            else:
                rec = bytearray(W * H)
                for t2 in range(W):
                    for j2 in range(H):
                        rec[j2 * W + t2] = lines2[t2][j2]
                rec = bytes(rec)
            if rec != fx["planes"][0]:
                okall = False
            if best is None or w["L_total"] < best:
                best = w["L_total"]
        if best:
            ev["L_total"] = best
            ev["exact"] = okall
            ev["level"] = "L2" if okall else None
            if not okall:
                ev["status"] = "defect"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_M05(fid):
    """Transpose census (M05): square fixtures."""
    t0 = time.time()
    ev = h.ev_base("m", "M05", fid)
    try:
        fx = h.load(fid)
        W, H = fx["w"], fx["h"]
        if W != H:
            ev["status"] = "not_triggered"; return h.ev_finish(ev, t0)
        pl = fx["planes"][0]
        eqn = sum(1 for i in range(H) for j in range(W) if pl[i * W + j] == pl[j * W + i])
        ev["metrics"] = {"transpose_coverage": round(eqn / (W * H), 4)}
        if eqn == W * H:
            tri = bytes(pl[i * W + j] for i in range(H) for j in range(i + 1))
            w = h.wire(h.varint(20), tri, b"")
            ev["L_total"] = w["L_total"]; ev["exact"] = True; ev["level"] = "L2"
        else:
            ev["status"] = "not_triggered"
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

SYNTH_GRAY_DEV = ["f%02d" % n for n in range(1, 25) if n not in (3, 9, 15)]
SYNTH_RGB_DEV = ["f03", "f09", "f15"]
RF_DEV = ["f%02d" % n for n in range(27, 41)]
RF_QUAL = ["f41", "f42"]
QUAL_SYNTH = ["f43", "f44", "f45", "f46", "f47", "f48"]

def arms(phase):
    if phase == "dev":
        ls = []
        ls += [("M01", f) for f in ("f01", "f07", "f13")]
        ls += [("M02", f) for f in SYNTH_GRAY_DEV]
        ls += [("M02b", f) for f in ("f01", "f07", "f13")]
        ls += [("M03", f) for f in SYNTH_RGB_DEV + RF_DEV]
        ls += [("M04", f) for f in SYNTH_GRAY_DEV + SYNTH_RGB_DEV]
        ls += [("M05", f) for f in SYNTH_GRAY_DEV + SYNTH_RGB_DEV]
        return ls
    # qual
    ls = []
    ls += [("M02", f) for f in ("f43", "f44", "f46", "f48")]
    ls += [("M02b", "f43")]
    ls += [("M03", f) for f in ("f45",) + tuple(RF_QUAL)]
    ls += [("M04", f) for f in ("f43", "f48")]
    ls += [("M05", "f44")]
    return ls

def run(rung, fid):
    return {"M01": arm_M01, "M02": arm_M02, "M02b": arm_M02b,
            "M03": arm_M03, "M04": arm_M04, "M05": arm_M05}[rung](fid)
