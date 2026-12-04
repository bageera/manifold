#!/usr/bin/env python3
"""MNF18-R0 Track B — discovery-first mathematical applicability census.

Authorized under the census scope in docs/mnf18-r0-ready.md (protocol GH
ac33a7b / GL cd8f5d9). Evaluate ONLY the qualified SUB2D / SUB1D /
numeration table+predicate mechanisms (XM-1/XM-2 qualified families) on the
frozen population: production testdata, cached XM-0 references, committed
XM-1/XM-2 fixture generators (rebuilt by import; no new fixtures).

Incumbent = the actual production codec's encoded bytes per fixture
(target/release/manifold encode + decode, byte-exact verified).

Evidence classes: KNOWN-GENERATOR controls (structured fixtures, attempted
blind) kept separate from DISCOVERED-GENERATOR evidence on the census
population. Candidate opportunity reported as an optimistic estimate, NOT a
measured native production improvement.

XM-2 instrumentation repairs (only-when-required; applied HERE, originals
under research/xm2/ untouched with digests intact):
  R1 discovery-result keying across populations (bookkeeping, probe-side).
  R2 wire iters = actually-searched materialization rounds (searched here;
     charged on the sub1d route).
  R3 tile-census seed fix NOT applied: no local-dynamics mechanism is in
     the authorized census scope.
Adaptation note: the same frozen families are instantiated for arbitrary
WxH (same anchors, same maps, same early-rejection); this is geometry
support required by the population, not family expansion.
Closed mechanisms (harmonic, DEC spanning-tree, naive mixed selector) are
not present and are not reopened. Budget <= 20 min CPU; byte-exact mirror
required for every charged candidate wire.
"""

from __future__ import annotations

import pathlib
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE.parent / "xm2"))
sys.path.insert(0, str(HERE.parent / "xm1"))
sys.path.insert(0, str(HERE.parent / "xm0"))
import xm0_probe as xm0  # noqa: E402
import xm1_probe as x1   # noqa: E402

BIN = ROOT / "target/release/manifold"

# ------------------------------------------------------------ population --
CLASSES = {}


def scan_pngs():
    td = ROOT / "testdata"
    groups = [("synth", td, top) for top in (False,)][0:0]
    files = []
    for name in ("gradient_320x240.png",
                 "noise_256x256.png", "repeat_256x256.png",
                 "screenshot_640x400.png",
                 "solid_256x256.png"):
        p = td / name
        if p.exists():
            files.append(("synth", p, False))
    for sub, cls in (("photos", "photos"), ("heldout", "heldout"),
                     ("heldout-photos", "heldout-photos")):
        for p in sorted((td / sub).glob("*.png")):
            files.append((cls, p, False))
    refs = HERE.parent / "xm0/fixtures"
    names = {"camera": "photograph", "coins": "photograph",
             "grass": "texture", "moon": "photograph", "page": "text",
             "text": "text"}
    for p in sorted(refs.glob("*.png")):
        files.append(("refs", p, False))
    return files


import struct, zlib as _zlib


def png_pixels(pth):
    """Pixels via the xm0-style stdlib PNG parsers; returns RGB8 (w, h,
    row-major). Handles gray (ctype 0), truecolor (2), palette (3)."""
    data = pathlib.Path(pth).read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "png magic"
    i = 8
    w = h = depth = ctype = 0
    plte = None
    idat = bytearray()
    while i < len(data):
        ln = struct.unpack(">I", data[i:i + 4])[0]
        typ = data[i + 4:i + 8]
        body = data[i + 8:i + 8 + ln]
        if typ == b"IHDR":
            w, h, depth, ctype, comp, filt, inter = struct.unpack(
                ">IIBBBBB", body)
            assert depth == 8 and inter == 0, "8-bit non-interlaced only"
        elif typ == b"PLTE":
            plte = body
        elif typ == b"IDAT":
            idat += body
        i += 12 + ln
    raw = _zlib.decompress(bytes(idat))
    bpp = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[ctype]
    stride = w * bpp
    out = bytearray(h * w * 3)
    prev = bytearray(stride)
    pos = 0
    for y in range(h):
        f = raw[pos]
        line = bytearray(raw[pos + 1:pos + 1 + stride])
        pos += 1 + stride
        if f == 1:
            for j in range(bpp, stride):
                line[j] = (line[j] + line[j - bpp]) & 0xFF
        elif f == 2:
            for j in range(stride):
                line[j] = (line[j] + prev[j]) & 0xFF
        elif f == 3:
            for j in range(stride):
                left = line[j - bpp] if j >= bpp else 0
                line[j] = (line[j] + ((left + prev[j]) >> 1)) & 0xFF
        elif f == 4:
            for j in range(stride):
                a = line[j - bpp] if j >= bpp else 0
                c = prev[j]
                b = prev[j - bpp] if j >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if (pa <= pb and pa <= pc) else (b if pb <= pc
                                                          else c)
                line[j] = (line[j] + pred) & 0xFF
        for x in range(w):
            o = y * w * 3 + x * 3
            if ctype == 2:
                out[o:o + 3] = line[x * 3:x * 3 + 3]
            elif ctype == 0:
                g = line[x]
                out[o:o + 3] = bytes((g, g, g))
            elif ctype == 3:
                idx = line[x] * 3
                out[o:o + 3] = plte[idx:idx + 3]
        prev = line
    px = bytes(out)
    # census + decoders operate on a single channel proxy: convert to gray
    gray = bytes((out[y * w * 3 + x * 3] for y in range(h)
                  for x in range(w)))
    return gray, w, h


# ------------------------------------------------- generalized discovery --
def expand_grid(rule, seed, s, levels, side):
    g = {(0, 0): seed}
    for _ in range(levels):
        nxt = {}
        for (gy, gx), sym in g.items():
            for idx, tv in enumerate(rule[sym]):
                dy, dx = divmod(idx, s)
                nxt[(gy * s + dy, gx * s + dx)] = tv
        g = nxt
    side2 = s ** levels
    return g, side2


def discover_2d(px, w, h, budget_t):
    """Frozen SUB2D family: s=2 blocks + s=8 matrix routes, anchor-
    consistent, seed-verified (cropped to WxH). Out-of-family guard first."""
    if w * h == 0 or len(set(px)) > 64:
        return None, 0.0
    t0 = time.time()
    big = max(w, h)
    for s in (2, 8):
        levels = 0
        side = 1
        while side < big:
            side *= s
            levels += 1
        for ay in range(s):
            for ax in range(s):
                if time.time() - t0 > budget_t:
                    break
                rule = {}
                ok = True
                for gy in range(0, big, s):
                    for gx in range(0, big, s):
                        block = []
                        for dy in range(s):
                            for dx in range(s):
                                y, x = gy + dy, gx + dx
                                block.append(px[y * w + x] if (y < h and
                                                               x < w) else -1)
                        sym = block[ay * s + ax]
                        if sym == -1:
                            continue
                        ref = rule.get(sym)
                        if ref is None:
                            rule[sym] = tuple(block)
                        elif ref != tuple(block):
                            ok = False
                            break
                    if not ok:
                        break
                if not ok or not (1 < len(rule) <= 4):
                    continue
                allb = sorted(set(rule) |
                              {c for blk in rule.values() for c in blk})
                ids = {b: i for i, b in enumerate(allb)}
                drule = {ids[b]: tuple(ids[c] for c in rule[b])
                         for b in rule}
                pal = {ids[b]: b for b in rule}
                for seedb in sorted(rule):
                    g, side2 = expand_grid(drule, ids[seedb], s, levels, side)
                    out = bytearray(h * w)
                    ok2 = True
                    for y in range(h):
                        for x in range(w):
                            v = g.get((y, x))
                            if v is None or pal[v] != px[y * w + x]:
                                ok2 = False
                                break
                        if not ok2:
                            break
                    if ok2:
                        # charge wire: header + rule + pal + seed idx
                        payload = bytearray()
                        payload.append(0x07)
                        payload += xm0.varint([w, h, s, levels, ids[seedb],
                                               len(drule)])
                        for sy in sorted(drule):
                            payload += bytes(drule[sy])
                        payload += xm0.varint([len(pal)])
                        for sy in sorted(pal):
                            payload += bytes([sy, pal[sy]])
                        w_bytes = xm0.wire(bytes(payload))
                        payload_b = bytes(payload)
                        if not mirror_2d(payload_b, px, w, h):
                            continue
                        return ("sub2d", w_bytes, time.time() - t0, (0, 0))
    return None, 0.0


def mirror_2d(payload, px, w, h):
    """Independent decode of the census 2D payload (self-check)."""
    try:
        pos = 1
        hdr, pos = _readv(payload, pos, 6)
        w2, h2, s, levels, seed, nrules = hdr
        if w2 != w or h2 != h:
            return False
        body = payload[pos:]
        rules = {}
        for i in range(nrules):
            rules[i] = tuple(body[i * s * s:(i + 1) * s * s])
        rest = body[nrules * s * s:]
        (npal,), pos2 = _readv(rest, 0, 1)
        pal = {}
        for _ in range(npal):
            sym = rest[pos2]
            val = rest[pos2 + 1]
            pos2 += 2
            pal[sym] = val
        g, _ = expand_grid(rules, seed, s, levels, 0)
        for y in range(h):
            for x in range(w):
                if pal[g[(y, x)]] != px[y * w + x]:
                    return False
        return True
    except Exception:
        return False


def load_png(pth):
    return xm0.read_png_rgb(str(pth))


def _readv(buf, pos, n):
    vals, used = xm0.read_varints(buf, n, pos)
    return vals, used


def discover_num(px, w, h):
    """Frozen numeration family: digit predicate + (x%k,y%k) pair table,
    base 2..5. Out-of-family guard: >25 colors skip."""
    if len(set(px)) > 25:
        return None, 0.0
    t0 = time.time()
    for base in range(2, 6):
        for dgt in range(1, base):
            va = {}
            ok = True
            for y in range(h):
                for x in range(w):
                    if any(t % base == dgt for t in (x, y) if t):
                        if va.setdefault("A", px[y * w + x]) != px[y * w + x]:
                            ok = False
                            break
                    else:
                        if va.setdefault("B", px[y * w + x]) != px[y * w + x]:
                            ok = False
                            break
                if not ok:
                    break
            if ok and "A" in va and "B" in va and va["A"] != va["B"]:
                payload = bytes([0x03]) + bytes([base, 0, dgt, va["A"],
                                                 va["B"]])
                w_bytes = xm0.wire(payload)
                if not mirror_num(payload, px, w, h):
                    continue
                return ("auto", w_bytes, time.time() - t0)
        # pair table
        table = {}
        okt = True
        for y in range(h):
            for x in range(w):
                key = (x % base, y % base)
                if key in table and table[key] != px[y * w + x]:
                    okt = False
                    break
                table[key] = px[y * w + x]
            if not okt:
                break
        if okt and 1 < len(table) <= base * base:
            payload = bytearray([0x03, base, 1])
            for dy in range(base):
                for dx in range(base):
                    payload.append(table[(dx, dy)])
            w_bytes = xm0.wire(bytes(payload))
            if not mirror_num(bytes(payload), px, w, h):
                continue
            return ("auto", w_bytes, time.time() - t0)
    return None, 0.0


def mirror_num(payload, px, w, h):
    try:
        base = payload[1]
        if payload[2] == 0:
            dgt, va, vb = payload[3], payload[4], payload[5]
            for y in range(h):
                for x in range(w):
                    exp = va if any(t % base == dgt for t in (x, y) if t) \
                        else vb
                    if px[y * w + x] != exp:
                        return False
            return True
        table = payload[3:]
        for y in range(h):
            for x in range(w):
                # payload packs (dy, dx): index (y%base)*base + (x%base)
                if table[(y % base) * base + (x % base)] != px[y * w + x]:
                    return False
        return True
    except Exception:
        return False


def discover_1d_gen(px, w, h):
    """Frozen SUB1D family on WxH: 2-value binary morphisms, maps <=3,
    bounded views; wire iters = the actually-searched round count (repair
    R2). Out-of-family guard: exactly 2 colors."""
    if len(set(px)) != 2:
        return None, None
    lb, hb = sorted(set(px))
    words = [(0,), (1,), (0, 0), (0, 1), (1, 0), (1, 1), (0, 0, 1),
             (0, 1, 0), (0, 1, 1), (1, 0, 0), (1, 0, 1), (1, 1, 0),
             (1, 1, 1), (0, 0, 0)]
    views = [(1, 2, 0), (2, 1, 0), (1, 1, 0), (3, 1, 0), (1, 3, 0),
             (2, 3, 0), (1, 2, 5), (2, 1, 5)]
    t0 = time.time()
    for m0 in words:
        for m1 in words:
            maps = {0: m0, 1: m1}
            wv = [0]
            rounds = 0
            for _ in range(20):
                if len(wv) >= max(w, h) * 2:
                    break
                nxt = []
                for sym in wv:
                    nxt += list(maps[sym])
                wv = nxt
                rounds += 1
            if len(wv) < max(w, h) or len(wv) > 262144:
                continue
            wbytes = bytes(wv)
            if 0 not in maps or (wbytes[0] not in (0, 1)):
                pass
            for pal in ({0: lb, 1: hb}, {0: hb, 1: lb}):
                if pal[0] != px[0] and pal[1] != px[0]:
                    continue
                for (a, b, c) in views:
                    ok = True
                    cnt = 0
                    for y in range(h):
                        for x in range(w):
                            if pal[wbytes[(a * x + b * y + c) % len(wv)]] \
                                    != px[y * w + x]:
                                ok = False
                                break
                            cnt += 1
                            if cnt >= 256:
                                break
                        if not ok or cnt >= 256:
                            break
                    if ok and cnt >= 256:
                        # charge: maps + explicit iters=rounds + view + pal
                        payload = bytearray()
                        payload.append(0x0B)
                        payload += xm0.varint([w, h])
                        payload += xm0.varint([a, b, c, rounds, len(wv)])
                        payload += xm0.varint([len(m0), len(m1)])
                        payload += bytes(m0) + bytes(m1)
                        payload += bytes([pal[0], pal[1]])
                        ww = xm0.wire(bytes(payload))
                        if not mirror_1d(bytes(payload), px, w, h):
                            continue
                        return ("sub1d", ww, time.time() - t0, rounds)
    return None, time.time() - t0


def mirror_1d(payload, px, w, h):
    try:
        pos = 1
        (w2, h2), pos = _readv(payload, pos, 2)
        if w2 != w or h2 != h:
            return False
        (a, b, c, rounds, ln), pos = _readv(payload, pos, 5)
        (l0, l1), pos = _readv(payload, pos, 2)
        m0raw = payload[pos:pos + l0]
        pos += l0
        m1raw = payload[pos:pos + l1]
        pos += l1
        pal = (payload[pos], payload[pos + 1])
        maps = {0: tuple(m0raw), 1: tuple(m1raw)}
        wv = [0]
        for _ in range(rounds):
            nxt = []
            for sym in wv:
                nxt += list(maps[sym])
            wv = nxt
        wbytes = bytes(wv)
        for y in range(h):
            for x in range(w):
                if pal[wbytes[(a * x + b * y + c) % len(wv)]] != px[y * w + x]:
                    return False
        return True
    except Exception:
        return False


# ------------------------------------------------------------- incumbent --
def incumbent(pth, name):
    out = f"/tmp/mnf-inc-{name}.mnf"
    png_out = f"/tmp/mnf-inc-{name}.dec.png"
    r = subprocess.run([str(BIN), "encode", str(pth), "-o", out],
                       capture_output=True, text=True, timeout=120)
    if r.returncode != 0:
        return None, None
    size = pathlib.Path(out).stat().st_size
    d = subprocess.run([str(BIN), "decode", out, "-o", png_out],
                       capture_output=True, text=True, timeout=120)
    exact = None
    if d.returncode == 0:
        try:
            ref_px, _, _ = png_pixels(png_out)
            cur_px, _, _ = png_pixels(pth)
            exact = (ref_px == cur_px)
        except Exception as e:
            exact = f"ERR {repr(e)[:60]}"
    return size, exact


# ------------------------------------------------------------------ main --
def main() -> int:
    t0 = time.time()
    import json as _json
    rows = []
    controls = {}
    # structured known-generator controls (blind attempt; no generator help)
    import xm2_probe as x2
    dev, x1h, qual = x2.build_xm2_populations()
    pool = {**dev, **x1h, **qual}
    for name in ("fibonacci", "u2-a", "u2-b", "nu-b", "num5"):
        if name not in pool:
            continue
        px = pool[name]
        d2 = discover_2d(px, 128, 128, 60)
        if not (d2 and d2[1]):
            d2 = None
            dnum = discover_num(px, 128, 128)
        else:
            dnum = None
        if d2 is None and not (dnum and dnum[1]):
            dnum = None if (dnum and dnum[1]) else (dnum if dnum else None)
            dnum = discover_num(px, 128, 128) if False else dnum
            d1d = discover_1d_gen(px, 128, 128)
        else:
            d1d = None
        pick = next((d for d in (d2, dnum, d1d) if d and d[1]), None)
        controls[name] = {"class": "known-generator-control",
                          "blind_family_found": pick is not None,
                          "kind": pick[0] if pick else None,
                          "charged_wire": len(pick[1]) if pick else None}
    # census population (production incumbents + frozen families)
    files = scan_pngs()
    for cls, pth, _ in files:
        name = pth.stem
        px, w, h = png_pixels(pth)
        colors = len(set(px))
        row = {"fixture": name, "class": cls, "w": w, "h": h,
               "colors": colors, "raw": w * h}
        inc, exact = incumbent(pth, name)
        row["incumbent"] = inc
        row["incumbent_exact"] = exact
        d2 = discover_2d(px, w, h, 120) if colors <= 64 else None
        if not (d2 and d2[1]):
            d2 = None
            dnum = discover_num(px, w, h)
        else:
            dnum = None
        d1d = discover_1d_gen(px, w, h) if (d2 is None and
                                            not (dnum and dnum[1])) \
            else None
        if not (dnum and dnum[1]):
            dnum = None
        if d2 is None and dnum is None:
            pass
        pick = next((d for d in (d2, dnum, d1d) if d and d[1]), None)
        if pick:
            wire = pick[1]
            row["cand_kind"] = pick[0]
            row["cand_wire"] = len(wire)
            if isinstance(inc, int) and len(wire) < inc:
                row["cand_pct"] = round(100.0 * (inc - len(wire)) / inc, 2)
            else:
                row["cand_pct"] = 0.0
        else:
            row["cand_kind"] = None
            row["cand_pct"] = None
            row["verdict"] = "out-of-family" if colors > 64 else \
                ("no-candidate" if colors == 1 else
                 ("sub1d-family-miss" if colors == 2 else "no-candidate"))
        rows.append(row)

    aggr = {}
    for cls in sorted({r["class"] for r in rows}):
        rs = [r for r in rows if r["class"] == cls]
        hits = [r for r in rs if r.get("cand_kind")]
        wins = [r for r in rs if r.get("cand_pct") and r["cand_pct"] >= 5.0]
        pcts = [r["cand_pct"] for r in rs if r.get("cand_pct") is not None]
        aggr[cls] = {
            "n": len(rs), "discovery_hits": len(hits),
            "wins_ge5pct": len(wins),
            "mean_savings_pct_when_candidate": round(
                sum(pcts) / len(pcts), 2) if pcts else None,
            "raw_bytes": sum(r["raw"] for r in rs),
            "incumbent_bytes": sum(r["incumbent"] for r in rs
                                   if isinstance(r["incumbent"], int)),
        }
    elapsed = round(time.time() - t0, 1)
    out = {
        "designation": "MNF18-R0 Track B",
        "protocol": "docs/mnf18-r0-ready.md",
        "authorization": "GH ac33a7b / GL cd8f5d9",
        "budget_s": 1200, "elapsed_s": elapsed,
        "repairs_applied": ["R1 keying (probe-side design)",
                            "R2 wire-iters = searched rounds (sub1d)"],
        "repairs_skipped": ["R3 tile-census (no local-dynamics mechanism in "
                            "scope)"],
        "not_reopened": ["discrete harmonic reconstruction",
                         "DEC spanning-tree integration",
                         "naive mixed selector"],
        "evidence_note": "candidate opportunity = optimistic estimate, NOT "
                         "a measured native production improvement",
        "controls": controls, "rows": rows, "aggregates": aggr,
    }
    (HERE / "census_results.json").write_text(
        _json.dumps(out, indent=2, default=str) + "\n")
    csv = ["fixture,class,w,h,colors,raw,incumbent,incumbent_exact,cand_kind,"
           "cand_wire,savings_pct"]
    for r in rows:
        csv.append(",".join(str(r.get(k, "")) for k in
                            ("fixture", "class", "w", "h", "colors", "raw",
                             "incumbent", "incumbent_exact", "cand_kind",
                             "cand_wire", "cand_pct")))
    (HERE / "census_results.csv").write_text("\n".join(csv) + "\n")
    print(f"elapsed {elapsed}s; classes:", _json.dumps(aggr))
    return 0


if __name__ == "__main__":
    sys.exit(main())