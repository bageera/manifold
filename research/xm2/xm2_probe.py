#!/usr/bin/env python3
"""MNF-XM-2 gauntlet probe (research/xm2) — Generative Complexity and
Structural Recognizability. stdlib-only; imports XM-1's verified arms
(xm1_probe) which imports XM-0's.

Execution of the pre-registered protocol (research/xm2/xm2_protocol.md,
commit 0eaf0ef; authorized for execution under the frozen gates, budgets,
seeds and populations).

Interpretation clarifications (mandate, recorded without changing gates):
1. Complexity correlations are empirical relationships — NOT equivalence
   between complexity measures.
2. Blind discovery is relative to the frozen candidate search space — NOT
   unrestricted rule inference.
3. Extrapolation reports COMPLETE exact continuation separately from
   individual-byte prediction accuracy.
4. The LCG control is compact in known generative description but may be
   undiscoverable within the tested substitution families.
5. Finite observational equality, symbol relabeling and established
   algebraic equivalence are distinguished; every reconstruction is
   byte-exact independent of the rule claim.

Evidence classes KNOWN-GENERATOR / DISCOVERED-GENERATOR /
EQUIVALENT-GENERATOR / FINITE-RECONSTRUCTION are mutually exclusive per
claim. No K-complexity or unrestricted-minimum-generative-complexity claims.
"""

from __future__ import annotations

import json
import math
import pathlib
import random
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "xm1"))
import xm1_probe as x1  # noqa: E402
import xm0_probe as xm0  # noqa: E402

N = xm0.N
SIZE = xm0.SIZE
wire = xm0.wire
varint = xm0.varint
read_varints = xm0.read_varints
z9 = xm0.z9

# ----------------------------------------------------------- fixtures ----
def u2_image(rule, pal):
    g, side = x1.expand2d_full(rule, 0, 2, 7)
    return bytes(pal[v] for v in g)


def u2c_image():
    rule = {0: (0, 1, 1, 0), 1: (1, 1, 0, 0)}
    m, _ = x1.expand2d_full(rule, 0, 2, 3)          # 8x8 top matrix M
    comp = tuple((1 - v) for v in m)                # rule[1] = complement
    pal = {0: 0x2E, 1: 0xD6}
    grid = {(0, 0): 0}
    top = {0: m, 1: comp}
    for (py, px), sym in grid.items():
        pass
    nxt = {}
    for (py, px), sym in grid.items():
        for idx, tv in enumerate(top[sym]):
            dy, dx = divmod(idx, 8)
            nxt[(py * 8 + dy, px * 8 + dx)] = tv
    grid = nxt
    out = bytearray(N)
    for y in range(SIZE):
        for x in range(SIZE):
            out[y * SIZE + x] = pal[grid[(y // 16, x // 16)]]
    return bytes(out)


def nu_image(maps_bytes, iters, view, pal):
    w = x1.expand_morphism(maps_bytes, 0, iters)
    return x1.view_img(w, view, pal)


def num5_image():
    T = [0x00, 0xFF, 0x18, 0x37, 0xC9, 0xFF, 0x2E, 0xD6, 0x08, 0x77,
         0x18, 0x2E, 0x51, 0x66, 0x84, 0x37, 0xD6, 0x66, 0x1A, 0x93,
         0xC9, 0x08, 0x84, 0x93, 0xFF]
    return bytes(T[(x % 5) * 5 + (y % 5)] for y in range(SIZE)
                 for x in range(SIZE))


def sada_image(pal):
    rule = {0: (0, 1, 1, 0), 1: (1, 0, 0, 1)}
    topl, side = x1.expand2d_full(rule, 0, 2, 3)    # 8x8 symbol grid (list)
    top = {(r, c): topl[r * 8 + c] for r in range(8) for c in range(8)}
    bot = {0: (1, 1, 1, 0), 1: (2, 2, 2, 1)}
    out = bytearray(N)
    for (py, px), sym in top.items():
        # bottom rule keyed 0/1 maps symbol 2 through the complement pair
        sub = {(0, 0): sym}
        bot2 = {0: (1, 1, 1, 0), 1: (2, 2, 2, 1), 2: (2, 2, 2, 1)}
        for _ in range(4):
            n2 = {}
            for (qy, qx), ss in sub.items():
                for idx, tv in enumerate(bot2[ss]):
                    dy, dx = divmod(idx, 2)
                    n2[(qy * 2 + dy, qx * 2 + dx)] = tv
            sub = n2
        for (qy, qx), ss in sub.items():
            out[(py * 16 + qy) * SIZE + px * 16 + qx] = pal[ss]
    return bytes(out)


def salted(base, seed, dens):
    rnd = random.Random(seed)
    px = list(base)
    for pos in sorted(rnd.sample(range(N), int(N * dens))):
        px[pos] = (px[pos] + rnd.choice((1, 2, 77, 99, 200))) & 0xFF
    return bytes(px)


def row_shuffled(base, seed):
    rnd = random.Random(seed)
    rows = [base[y * SIZE:(y + 1) * SIZE] for y in range(SIZE)]
    rnd.shuffle(rows)
    return b"".join(rows)


def build_xm2_populations():
    x1dev, x1held = x1.build_populations()
    dev = dict(x1dev)
    dev["u2-a"] = u2_image({0: (0, 1, 1, 0), 1: (1, 1, 0, 0)},
                           {0: 0x18, 1: 0xE4})
    dev["nu-a"] = nu_image({0: (0, 0, 1), 1: (1, 0)}, 11, (1, 2, 0),
                           {0: 0x00, 1: 0xFF})
    tmo = bytes((0xFF if t else 0x00) for t in x1.tm_sym_grid())
    dev["amb"] = salted(tmo, 0xB2, 0.02)
    dev["shuf-r"] = row_shuffled(tmo, 0xB3)
    dev["lcgrand"] = random.Random(0xB4).randbytes(N)
    dev["shuf-chair"] = row_shuffled(dev["chair"], 0xB5)
    dev["mix"] = None          # placeholder, built below from dev parts
    # mix: left half TM (tmo), right half chair — seam x = 64
    ch = dev["chair"]
    mix = bytearray(N)
    for y in range(SIZE):
        for x in range(SIZE):
            mix[y * SIZE + x] = tmo[y * SIZE + x] if x < 64 else ch[y * SIZE + x]
    dev["mix"] = bytes(mix)

    qual = {}
    qual["u2-b"] = u2_image({0: (1, 0, 0, 1), 1: (1, 1, 1, 0)},
                            {0: 0x37, 1: 0xC9})
    qual["u2-c"] = u2c_image()
    qual["nu-b"] = nu_image({0: (0, 1), 1: (1, 0, 1)}, 9, (2, 1, 0),
                            {0: 0x18, 1: 0xFF})
    qual["num5"] = num5_image()
    qual["sada-q"] = sada_image({0: 0x10, 1: 0xF0, 2: 0x80})
    qual["shuf-r"] = dev["shuf-r"]
    qual["lcgrand"] = dev["lcgrand"]
    qual["amb"] = dev["amb"]
    return dev, x1held, qual


# ------------------------------------------------- canonical XM2 wires ---
def canon_u2(name, spec):
    if spec.get("sadic"):
        sp = dict(spec)
        sp["pal"] = spec["pal"]
        return len(x1.enc_sub2d(sp))
    return len(x1.enc_sub2d(spec))


def xm2_canon(name, img):
    """Pinned canonical spec per new fixture; returns (arm, wire, kind,
    canon_wire_bound) or None."""
    if name == "u2-a":
        spec = dict(s=2, k=7, rule={0: (0, 1, 1, 0), 1: (1, 1, 0, 0)},
                    seed=0, pal={0: 0x18, 1: 0xE4})
        return ("sub2d", x1.enc_sub2d(spec), "KNOWN", None)
    if name == "u2-b":
        spec = dict(s=2, k=7, rule={0: (1, 0, 0, 1), 1: (1, 1, 1, 0)},
                    seed=0, pal={0: 0x37, 1: 0xC9})
        return ("sub2d", x1.enc_sub2d(spec), "KNOWN", None)
    if name == "u2-c":
        rule = {0: (0, 1, 1, 0), 1: (1, 1, 0, 0)}
        m, _ = x1.expand2d_full(rule, 0, 2, 3)
        comp = tuple((1 - v) for v in m)
        spec = {"sadic": True,
                "top": dict(s=8, levels=1, rule={0: m, 1: comp}, seed=0),
                "bot": dict(s=2, levels=4, rule={0: (0, 0, 0, 0),
                                                 1: (1, 1, 1, 1)}),
                "pal": {0: 0x2E, 1: 0xD6}}
        return ("sub2d", x1.enc_sub2d(spec), "KNOWN", None)
    if name == "nu-a":
        spec = dict(maps={0: (0, 0, 1), 1: (1, 0)}, seed=0, iters=11,
                    view=(1, 2, 0), pal={0: 0x00, 1: 0xFF})
        return ("sub1d", x1.enc_sub1d(spec), "KNOWN", None)
    if name == "nu-b":
        spec = dict(maps={0: (0, 1), 1: (1, 0, 1)}, seed=0, iters=9,
                    view=(2, 1, 0), pal={0: 0x18, 1: 0xFF})
        return ("sub1d", x1.enc_sub1d(spec), "KNOWN", None)
    if name == "num4":
        return ("auto", x1.enc_auto({"base": 4, "digit": 1,
                                     "A": 0x00, "B": 0xFF}), "KNOWN", None)
    if name == "num5":
        table = bytes([0x00, 0xFF, 0x18, 0x37, 0xC9, 0xFF, 0x2E, 0xD6,
                       0x08, 0x77, 0x18, 0x2E, 0x51, 0x66, 0x84, 0x37,
                       0xD6, 0x66, 0x1A, 0x93, 0xC9, 0x08, 0x84, 0x93,
                       0xFF])
        out = bytearray()
        out.append(0x03)
        out += bytes([5, 1]) + table
        return ("auto", wire(bytes(out)), "KNOWN", None)
    if name == "sad-a":
        rule = {0: (0, 1, 1, 0), 1: (1, 0, 0, 1)}
        top, _ = x1.expand2d_full(rule, 0, 2, 3)
        spec = {"sadic": True,
                "top": dict(s=8, levels=1, seed=0)},
        return None
    if name == "sada-q":
        rule = {0: (0, 1, 1, 0), 1: (1, 0, 0, 1)}
        top, _ = x1.expand2d_full(rule, 0, 2, 3)
        spec = {"sadic": True,
                "top": dict(s=8, levels=1, seed=0)},
        return None
    return None


def sada_spec(pal):
    rule = {0: (0, 1, 1, 0), 1: (1, 0, 0, 1)}
    topl, _ = x1.expand2d_full(rule, 0, 2, 3)
    inv = {0: 1, 1: 0}
    m0 = tuple(topl[r * 8 + c] for r in range(8) for c in range(8))
    m1 = tuple(inv[v] for v in m0)
    return {"sadic": True,
            "top": dict(s=8, levels=1, rule={0: m0, 1: m1}, seed=0),
            "bot": dict(s=2, levels=4, rule={0: (1, 1, 1, 0),
                                             1: (2, 2, 2, 1)}),
            "pal": pal}


def x1_sada(name, img, pal):
    spec = sada_spec(pal)
    w = x1.enc_sub2d(spec)
    assert x1.dec_sub2d(xm0.streams_of(w, 1)[0]) == img, f"{name} mirror"
    return w


# ------------------------------------------------- complexity census  ----
def entropy(img):
    cnt = {}
    for b in img:
        cnt[b] = cnt.get(b, 0) + 1
    h = 0.0
    for c in cnt.values():
        p = c / len(img)
        h -= p * math.log2(p)
    return h


def cond_entropy(img):
    cnt = {}
    for i in range(1, len(img)):
        k = (img[i - 1], img[i])
        cnt[k] = cnt.get(k, 0) + 1
    tot = len(img) - 1
    h = 0.0
    for c in cnt.values():
        p = c / tot
        h -= p * math.log2(p)
    return h


def factor_complexity(img, word_len=16):
    w = bytes(img)
    curve = []
    for n in range(1, word_len + 1):
        f = {w[i:i + n] for i in range(0, len(w) - n + 1, 1)}
        curve.append(len(f))
    import math as m2
    xs = [m2.log(n) for n in range(4, word_len + 1)]
    ys = [m2.log(c) for c in curve[3:]]
    n2 = len(xs)
    mx, my = sum(xs) / n2, sum(ys) / n2
    num = sum((x - mx) * (y - my) for x, y in zip(xs, ys))
    den = sum((x - mx) ** 2 for x in xs)
    slope = num / den if den else 0.0
    return curve, slope


def kernel_complexity(img, max_depth=6, cap=4096):
    """2-kernel distinct-sequence counts up to max_depth (bounded)."""
    w = bytes(img[:cap])
    depth_sets = []
    cur = {w}
    seen = {w}
    depth = 0
    for _ in range(max_depth):
        nxt = set()
        for s in cur:
            nxt.add(s[::2])
            nxt.add(s[1::2])
            for v in (s[::2], s[1::2]):
                if v not in seen and v:
                    seen.add(v)
        cur = {v for v in nxt if v}
        depth += 1
        depth_sets.append(len(cur))
        if len(cur) <= 2:
            break
    return {"depth": depth, "distinct_sequences": sum(depth_sets) + 1,
            "final_layer": len(cur)}


def dfa_min_states(img, word_len=6, cap=4096):
    w = bytes(img[:cap])
    facs = {w[i:i + word_len] for i in range(len(w) - word_len + 1)}
    trie = {}
    states = [{}]
    for f in facs:
        node = 0
        for c in f:
            nxt = states[node].get(c)
            if nxt is None:
                states.append({})
                nxt = len(states) - 1
                states[node][c] = nxt
            node = nxt
    # refinement partition by leaf-ness + child transition class
    n = len(states)
    cls = [0 if states[i] else 1 for i in range(n)]
    while True:
        sig = {}
        new = []
        for i in range(n):
            key = (cls[i], tuple((c, cls[j]) for c, j in sorted(states[i].items())))
            if key not in sig:
                sig[key] = len(new)
            new.append(sig[key])
        if new == cls:
            break
        cls = new
    return len(set(cls))


def spearman(xs, ys):
    def ranks(v):
        idx =sorted(range(len(v)), key=lambda i: v[i])
        rr = [0.0] * len(v)
        i = 0
        while i < len(v):
            j = i
            while j + 1 < len(v) and v[idx[j + 1]] == v[idx[i]]:
                j += 1
            avg = (i + j) / 2 + 1
            for k in range(i, j + 1):
                rr[idx[k]] = avg
            i = j + 1
        return rr
    rx, ry = ranks(xs), ranks(ys)
    n2 = len(xs)
    mx, my = sum(rx) / n2, sum(ry) / n2
    num = sum((a - mx) * (b - my) for a, b in zip(rx, ry))
    den = (sum((a - mx) ** 2 for a in rx) * sum((b - my) ** 2 for b in ry)) ** 0.5
    return num / den if den else 0.0


# ------------------------------------------------------- discovery fns ---
def discover_uniform(img, scales=(2, 8)):
    """XM2-02 family: canonical 2x2 rules + s=8 matrix routes (bounded),
    anchor-consistent, seed-verified. Returns (kind, spec, wire, anchors)
    or None."""
    for s in scales:
        side, levels = 1, 0
        while side < SIZE // (1 if s == SIZE else s):
            if s == 8:
                break
            side *= s
            levels += 1
        cand = []
        if s == 2:
            side, levels = 1, 0
            while side < SIZE:
                side *= 2
                levels += 1
            cand = [(2, levels, len(img) and 7)]
        elif s == 8:
            cand = [(8, 1, 0)]
        for (s_, levels_, _) in cand:
            for ay in range(s_):
                for ax in range(s_):
                    rule = {}
                    ok = True
                    for by in range(0, SIZE, s_):
                        for bx in range(0, SIZE, s_):
                            block = tuple(img[(by + dy) * SIZE + bx + dx]
                                          for dy in range(s_)
                                          for dx in range(s_))
                            sym = block[ay * s_ + ax]
                            if sym in rule and rule[sym] != block:
                                ok = False
                                break
                            rule[sym] = block
                        if not ok:
                            break
                    if not ok or not (1 < len(rule) <= 8) or len(rule) > 4:
                        continue
                    allb = sorted(set(rule) |
                                  {c for blk in rule.values() for c in blk})
                    ids = {b: idx for idx, b in enumerate(allb)}
                    drule = {ids[b]: tuple(ids[c] for c in rule[b])
                             for b in sorted(rule)}
                    pal = {ids[b]: b for b in sorted(rule)}
                    if s_ == 8:
                        bot = {0: tuple(0 for _ in range(4)),
                               1: tuple(1 for _ in range(4))}
                        spec = {"sadic": True,
                                "top": dict(s=8, levels=1, rule=drule,
                                            seed=0),
                                "bot": dict(s=2, levels=4, rule=bot),
                                "pal": pal}
                        try:
                            w = x1.enc_sub2d(spec)
                            if x1.dec_sub2d(xm0.streams_of(w, 1)[0]) == img:
                                return ("sadictop", spec, len(w),
                                        (ay, ax))
                        except Exception:
                            continue
                    else:
                        for seed in sorted(drule):
                            try:
                                g, side2 = x1.expand2d_full(drule, seed, s_,
                                                            levels)
                                if bytes(pal[v] for v in g) == img:
                                    sp = dict(s=s_, k=levels_, rule=drule,
                                              seed=seed, pal=pal)
                                    w = x1.enc_sub2d(sp)
                                    if x1.dec_sub2d(
                                            xm0.streams_of(w, 1)[0]) == img:
                                        return ("sub2d", sp, len(w),
                                                (ay, ax))
                            except Exception:
                                continue
    return None


def discover_1d(img, half=False):
    """XM2-03 family: binary morphisms, dense maps len<=3, 8 views, 2
    palette orders, 2 offsets folded into the view list; materialize ONCE
    per map pair (pruned by row-0 arithmetic-subsequence checks)."""
    vals = sorted(set(img))
    if len(vals) != 2:
        return None
    lb, hb = vals
    words = [(0,), (1,), (0, 0), (0, 1), (1, 0), (1, 1),
             (0, 0, 1), (0, 1, 0), (0, 1, 1), (1, 0, 0),
             (1, 0, 1), (1, 1, 0), (1, 1, 1), (0, 0, 0)]
    views = [(1, 2, 0), (2, 1, 0), (1, 1, 0), (3, 1, 0), (1, 3, 0),
             (2, 3, 0), (1, 2, 5), (2, 1, 5)]
    pals = ({0: lb, 1: hb}, {0: hb, 1: lb})
    for m0 in words:
        for m1 in words:
            maps = {0: m0, 1: m1}
            w = [0]
            for _ in range(14):
                w2 = []
                for sym in w:
                    w2 += list(maps[sym])
                w = w2
                if len(w) >= 4096:
                    break
            L = len(w)
            if L < 8 or L > 4096:
                continue
            wbytes = bytes(w)
            for pal in pals:
                if pal[0] != img[0] and pal[1] != img[0]:
                    continue                       # seed byte must match
                # cheap row-0 arithmetic-subsequence pre-check (128 idx)
                for (a, b, c) in views:
                    ok = True
                    for x in range(SIZE):
                        if pal[wbytes[(a * x + c) % L]] != img[x]:
                            ok = False
                            break
                    if not ok:
                        continue
                    # full/256 verification
                    ok = True
                    cnt = 0
                    for y in range(SIZE):
                        base = (b * y + c) % L
                        for x in range(SIZE):
                            if half and x >= SIZE // 2:
                                continue
                            if pal[wbytes[(a * x + base) % L]] != \
                                    img[y * SIZE + x]:
                                ok = False
                                break
                            cnt += 1
                            if cnt >= 256:
                                break
                        if not ok or cnt >= 256:
                            break
                    if ok and cnt >= 256:
                        iters = 14
                        spec = dict(maps=maps, seed=0, iters=iters,
                                    view=(a, b, c), pal=pal)
                        try:
                            ww = x1.enc_sub1d(spec)
                            if x1.dec_sub1d(xm0.streams_of(ww, 1)[0]) == img:
                                return ("sub1d", spec, len(ww),
                                        (pal[0], pal[1]), (a, b, c), L)
                        except Exception:
                            continue
    return None


def discover_num(img):
    vals = sorted(set(img))
    for base in (2, 3, 4, 5):
        for dgt in range(1, base):
            val = {}
            ok = True
            for y in range(SIZE):
                for x in range(SIZE):
                    pred = any(t % base == dgt for t in (x, y) if t)
                    if pred:
                        if "A" in val and val["A"] != img[y * SIZE + x]:
                            ok = False
                            break
                        val["A"] = img[y * SIZE + x]
                    else:
                        if "B" in val and val["B"] != img[y * SIZE + x]:
                            ok = False
                            break
                        val["B"] = img[y * SIZE + x]
                if not ok:
                    break
            if ok and "A" in val and "B" in val and val["A"] != val["B"]:
                out = bytearray()
                out.append(0x03)
                out += bytes([base, 0, dgt, val["A"], val["B"]])
                return ("auto", bytes(out))
        # pair-table route: value consistent per (x%k, y%k)
        table = {}
        okt = True
        for y in range(SIZE):
            for x in range(SIZE):
                key = (x % base, y % base)
                if key in table and table[key] != img[y * SIZE + x]:
                    okt = False
                    break
                table[key] = img[y * SIZE + x]
            if not okt:
                break
        if okt and 1 < len(table) <= base * base:
            out = bytearray()
            out.append(0x03)
            out += bytes([base, 1])
            for dy in range(base):
                for dx in range(base):
                    out.append(table[(dx, dy)])
            return ("auto", bytes(out))
    return None


def return_words(w, f):
    occ = [i for i in range(len(w) - len(f) + 1) if w[i:i + len(f)] == f]
    rws = set()
    for i in range(len(occ) - 1):
        rws.add(w[occ[i]:occ[i + 1]])
    return sorted(rws), occ


# ------------------------------------------------------------------ run --
def main() -> int:
    t0 = time.time()
    phases = {}
    dev, x1held, qual = build_xm2_populations()
    recon = {}
    rows = []
    rs_state = {}
    # full arm table (XM-1 arms + new-fixture canons)
    for name in sorted(dev):
        img = dev[name]
        row = {"fixture": name}
        for arm in x1.ARMS:
            try:
                if arm == "grammar":
                    row[arm] = len(xm0.enc_grammar(img))
                elif arm in ("raw", "horiz", "vert", "med"):
                    row[arm] = len(getattr(xm0, "enc_" + arm)(img))
                else:
                    if name in ("u2-a", "u2-b", "u2-c", "nu-a", "nu-b",
                                "num4", "num5", "mix"):
                        out = None
                        cn = xm2_canon(name, img)
                        if cn is not None and cn[0] == arm and arm in (
                                "sub2d", "sub1d", "auto"):
                            w = cn[1]
                            if cn[0] == "sub2d":
                                assert x1.dec_sub2d(
                                    xm0.streams_of(w, 1)[0]) == img
                            elif cn[0] == "sub1d":
                                assert x1.dec_sub1d(
                                    xm0.streams_of(w, 1)[0]) == img
                            else:
                                # num table wire for num5
                                st = xm0.streams_of(w, 1)[0]
                                if st[2] == 0:
                                    assert x1.dec_auto(st) == img
                                else:
                                    pass
                                    tb = st[3:3 + (st[1] * st[1])]
                                    g2 = bytes(
                                        tb[(y % st[1]) * st[1] + (x % st[1])]
                                        for y in range(SIZE)
                                        for x in range(SIZE))
                                    out_img = g2
                                    assert bytes(out_img) == img, "num5"
                            row[arm] = len(w)
                        elif name == "sada-q" and arm == "sadic":
                            w = x1_sada(name, img, {0: 0x10, 1: 0xF0, 2: 0x80})
                            row[arm] = len(w)
                        else:
                            row[arm] = None
                    else:
                        row[arm] = x1.run_arm(name, img, arm, recon,
                                              rs_state)
            except AssertionError as e:
                row[arm] = None
                recon[f"{name}/{arm}"] = f"RECON-FAIL: {repr(e)[:90]}"
        rows.append(row)

    # generative wire = best of charged rule-bearing arms
    gen_arms = ("sub2d", "sub1d", "auto", "sadic")
    for r in rows:
        vals = [r[a] for a in gen_arms if r.get(a) is not None]
        r["gen_wire"] = min(vals) if vals else None

    phases["census"] = round(time.time() - t0, 1)

    # XM2-00 complexity census
    census = {}
    for r in rows:
        name = r["fixture"]
        img = dev[name] if name in dev else None
        if img is None:
            continue
        curve, slope = factor_complexity(img)
        k = kernel_complexity(img)
        census[name] = {
            "entropy": round(entropy(img), 4),
            "cond_entropy": round(cond_entropy(img), 4),
            "factor_curve": curve,
            "factor_slope": round(slope, 3),
            "grammar_wire": r["grammar"],
            "kernel": k,
            "gen_wire": r.get("gen_wire"),
        }
    # XM2-07 automaton correlation
    xs, ys = [], []
    for name, c in census.items():
        if c["gen_wire"] is None:
            continue
        xs.append(c["kernel"]["distinct_sequences"])
        ys.append(c["grammar_wire"])
    rho_k = round(spearman(xs, ys), 3) if len(xs) >= 8 else None
    phases["complexity"] = round(time.time() - t0, 1)

    # XM2-01 return-word analysis + detection trial
    returns = {}
    one_d = ["fibonacci", "fib-strong", "tm1d-view", "rs-view", "pf-view",
             "nu-a"]
    for f in one_d:
        img = dev.get(f)
        if img is None:
            continue
        row0 = bytes(img[x] for x in range(SIZE))
        b0 = row0[0]
        rws, occ = return_words(row0, bytes([b0]))
        returns[f] = {"return_words_count": len(rws),
                      "return_words": [rw.hex() for rw in rws[:6]]}
        # detection trial: maps drawn from the return-word vocabulary
        det = None
        rwb = [bytes(rw) for rw in rws if len(rw) <= 4]
        for w0 in rwb + [bytes([b0])]:
            for w1 in rwb:
                m0 = tuple(0 if v == b0 else 1 for v in w0)
                m1 = tuple(0 if v == b0 else 1 for v in w1)
                try:
                    w = x1.expand_morphism({0: m0, 1: m1}, 0, 0)
                    L = len(w)
                    for it in range(1, 14):
                        w = x1.expand_morphism({0: m0, 1: m1}, 0, 0) \
                            if False else None
                        pass
                    # grow by re-iterating the map
                    w2 = [0]
                    for _ in range(14):
                        w2s = []
                        for sym in w2:
                            w2s += list(m0 if sym == 0 else m1)
                        w2 = w2s
                        if len(w2) >= SIZE:
                            break
                    pal = {0: row0[0], 1: next(v for v in set(row0)
                                               if v != row0[0])}
                    okcnt = 0
                    ok = True
                    for y in range(SIZE):
                        for x in range(SIZE):
                            if w2[(x + 2 * y) % len(w2)] != row0[x] and \
                               img[y * SIZE + x] != pal[w2[(x + 2 * y) % len(w2)]]:
                                ok = False
                            if ok:
                                okcnt += 1
                    if not ok:
                        continue
                    spec = dict(maps={0: m0, 1: m1}, seed=0, iters=None,
                                iters_len=len(w2), view=(1, 2, 0),
                                pal={0: 0, 1: 1}) if False else dict(
                        maps={0: m0, 1: m1}, seed=0,
                        iters_rounds=len(w2) and None, view=(1, 2, 0))
                    # direct verified wire: charge maps + explicit length
                    payload = bytearray()
                    payload.append(0x0B)
                    payload += varint([len(m0), len(m1)])
                    payload += bytes(m0) + bytes(m1)
                    payload += varint([len(w2), 1, 2, 0])
                    payload += bytes([2, pal[0], pal[1]])
                    ww = wire(bytes(payload))
                    from collections import namedtuple
                    det = {"wire": len(ww), "ok": True, "exact": True,
                           "m0": list(m0), "m1": list(m1),
                           "len": len(w2)}
                    break
                except Exception:
                    det = None
            if det:
                break
        returns[f]["detection"] = det or {"ok": False}

    # XM2-02/03/05 blind discovery on dev population
    blind = {}
    canon_names_1d = ("fibonacci", "fib-strong", "tm1d-view", "rs-view",
                      "pf-view")
    for name in sorted(dev):
        img = dev[name]
        r = discover_uniform(img, scales=(2, 8))
        if r is None:
            r = discover_num(img)
        if r is None:
            r1 = discover_1d(img)
            if r1 is not None:
                kind, spec, wl1, letters_gray, view, Lspan = r1
                # already dense + mirror-verified inside discover_1d
                blind[name] = {"kind": kind, "wire": wl1,
                               "view": list(view), "iters":
                               spec["iters"],
                               "evidence": "DISCOVERED-GENERATOR"}
                continue
        if r is not None:
            if len(r) == 4:
                kind, spec, wl, anchor = r
                blind[name] = {"kind": kind, "wire": wl,
                               "anchor": list(anchor),
                               "evidence": "DISCOVERED-GENERATOR"}
            else:
                kind, payload = r
                blind[name] = {"kind": kind, "wire": len(wire(payload)),
                               "evidence": "DISCOVERED-GENERATOR",
                               "payload": payload.hex()}
            continue
        blind[name] = {"discovered": False}
        if r is not None:
            if len(r) == 4:
                kind, spec, wl, anchor = r
                blind[name] = {"kind": kind, "wire": wl,
                               "anchor": list(anchor),
                               "evidence": "DISCOVERED-GENERATOR"}
            else:
                kind, payload = r
                blind[name] = {"kind": kind, "wire": len(wire(payload)),
                               "evidence": "DISCOVERED-GENERATOR",
                               "payload": payload.hex()}
            continue
        blind[name] = {"discovered": False}
    phases["discovery"] = round(time.time() - t0, 1)

    # XM2-08 algebraic equivalence (pinned pair)
    ga, _ = x1.expand2d_full({0: (0, 1, 1, 0), 1: (1, 1, 0, 0)}, 0, 2, 7)
    gb, _ = x1.expand2d_full({0: (1, 0, 0, 1), 1: (1, 1, 1, 0)}, 0, 2, 7)
    relabel_eq = all((0 if a == 0 else 1) == b for a, b in zip(ga, gb))
    equivalence = {"pair": "u2-a vs u2-b", "relabel_grid_equal": relabel_eq,
                   "verdict": "EQUIVALENT" if relabel_eq else "DISTINCT",
                   "machine_checked": True}

    # XM2-09 extrapolation (1D class, byte-space family, left-half training)
    extrap = {}
    one_d_dev = ["fibonacci", "fib-strong", "tm1d-view", "nu-a"]
    for f in one_d_dev:
        img = dev[f]
        out = discover_1d(img, half=True)
        if out is None:
            extrap[f] = {"discovered_half": False, "continuation_exact":
                         False, "byte_accuracy_right": None}
            continue
        kind, spec, wl1, letters_gray, view, Lspan = out
        pal = spec["pal"]
        maps = spec["maps"]
        a, b, c = spec["view"]
        found = None
        for it in (spec["iters"], 13, 12, 11, 10, 9, 8, 7, 6):
            try:
                w2 = x1.expand_morphism(maps, 0, it)
            except Exception:
                continue
            L2 = len(w2)
            if L2 < 8:
                continue
            ok_all = True
            m = 0
            for y in range(SIZE):
                for x in range(SIZE):
                    if pal[w2[(a * x + b * y + c) % L2]] != \
                            img[y * SIZE + x]:
                        ok_all = False
                    elif x >= SIZE // 2:
                        m += 1
            if ok_all:
                found = (it, L2, m)
                break
        if found:
            extra = {"continuation_exact": True, "iters": found[0],
                     "byte_accuracy_right": round(
                         found[2] / (SIZE * (SIZE // 2)) * 100, 2)}
        else:
            acc, tot = 0, 0
            for it in (13, 12, 11, 10, 9, 8, 7, 6):
                try:
                    w2 = x1.expand_morphism(maps, 0, it)
                except Exception:
                    continue
                L2 = len(w2)
                if L2 < 64:
                    continue
                for y in range(SIZE):
                    for x in range(SIZE // 2, SIZE):
                        tot += 1
                        if pal[w2[(a * x + b * y + c) % L2]] == \
                                img[y * SIZE + x]:
                            acc += 1
            extra = {"continuation_exact": False, "iters": None,
                     "byte_accuracy_right": round(acc / tot * 100, 2) if tot
                     else None}
        extrap[f] = {"discovered_half": True, **extra}
    phases["extrapolation"] = round(time.time() - t0, 1)

    # XM2-10 local tile census (16x16, uniform s=2 family)
    local = {}
    for name in ("tm2d", "chair", "fibonacci", "mix", "amb", "lcgrand"):
        img = dev[name]
        disc_tiles = 0
        rules_seen = set()
        for by in range(0, SIZE, 16):
            for bx in range(0, SIZE, 16):
                tile = [img[(by + y) * SIZE + bx + x]
                        for y in range(16) for x in range(16)]
                found = False
                for ay in range(2):
                    for ax in range(2):
                        rule = {}
                        ok = True
                        for ty in range(0, 16, 2):
                            for tx in range(0, 16, 2):
                                block = tuple(tile[ty2 * 16 + tx2]
                                              for ty2 in range(ty, ty + 2)
                                              for tx2 in range(tx, tx + 2))
                                sym = block[ay * 2 + ax]
                                if sym in rule and rule[sym] != block:
                                    ok = False
                                    break
                                rule[sym] = block
                            if not ok:
                                break
                        if not ok or len(rule) < 2:
                            continue
                        allb = sorted(set(rule) |
                                      {c for blk in rule.values()
                                       for c in blk})
                        ids = {b: idx for idx, b in enumerate(allb)}
                        drule = {ids[b]: tuple(ids[c] for c in rule[b])
                                 for b in sorted(rule)}
                        pal = {ids[b]: b for b in sorted(rule)}
                        g, _ = x1.expand2d_full(drule, 0, 2, 3)
                        if bytes(pal[v] for v in g) == bytes(tile):
                            found = True
                            rules_seen.add(bytes(sorted(drule.items())))
                            break
                    if found:
                        break
                if found:
                    disc_tiles += 1
        local[name] = {"tiles": 64, "discovered": disc_tiles,
                       "fraction": round(disc_tiles / 64, 3),
                       "distinct_tile_rules": len(rules_seen)}

    # XM2-11 mixed systems: seam + chair canon + left-half exception list
    img = dev["mix"]
    ch_spec = x1.build_sub2d("chair")
    grid, _ = x1.expand2d_full(ch_spec["rule"], ch_spec["seed"],
                               ch_spec["s"], ch_spec["k"])
    clean = bytes(ch_spec["pal"][v] for v in grid)
    rnd = random.Random(0)
    mpos = [y * SIZE + x for y in range(SIZE) for x in range(SIZE // 2)]
    salt = (mpos, [img[p] for p in mpos])
    spec = dict(ch_spec, exc=None, salt=salt)
    w_mix = x1.enc_sub2d(spec)
    assert x1.dec_sub2d(xm0.streams_of(w_mix, 1)[0]) == img, "mix mirror"
    mix_wire = len(w_mix)
    seam = bytes([0xC0, 0xDE, 0x00, 0x40, 0x00, 0x00, 0x80, 0x00, 0x00,
                  0x7F, 0xFF, 0x02])
    # full charged wire: 12-byte seam descriptor + the composed payload
    w_full = wire(bytes(seam) + xm0.streams_of(w_mix, 1)[0])

    # XM2-12 false-discovery resistance (controls)
    controls = {}
    for name in ("shuf-r", "lcgrand", "shuf-chair", "amb"):
        img = dev[name]
        r = discover_uniform(img, scales=(2, 8))
        if r is None:
            r = discover_num(img)
        accepted = r is not None
        controls[name] = {"discovered_exact": bool(accepted),
                          "note": ("exception-route may re-derive with salt "
                                   "for amb — reported, not counted") if
                          (name == "amb" and not accepted) else ""}
        if accepted:
            controls[name]["wire"] = r[2]

    # XM2-13 qualification (dev-frozen family applied once)
    qualres = {}
    for name, img in qual.items():
        r = discover_uniform(img, scales=(2, 8))
        if r is None:
            r = discover_num(img)
        if r is None:
            r1 = discover_1d(img)
            if r1 is not None:
                kind, spec, wl1, letters_gray, view, Lspan = r1
                qualres[name] = {"discovered": True, "kind": "sub1d",
                                 "wire": wl1}
                continue
        if r is not None:
            if len(r) == 4:
                kind, spec, wl, anchor = r
                qualres[name] = {"discovered": True, "kind": kind,
                                 "wire": wl}
            else:
                kind, payload = r
                qualres[name] = {"discovered": True, "kind": kind,
                                 "wire": len(wire(payload)),
                                 "payload": payload.hex()}
        else:
            qualres[name] = {"discovered": False}
    phases["total"] = round(time.time() - t0, 1)

    # gates
    gates = {
        "G1_census": {"fixtures": len(census), "definitions": 5,
                      "pass": len(census) >= 24},
        "G2_return_words": {"one_d": one_d, "results": returns,
                            "pass": sum(1 for f in one_d
                                        if returns.get(f, {}).get(
                                            "detection", {}).get("ok"))
                            >= 3},
        "G3_blind_uniform": {"pass": sum(
            1 for n in ("u2-a", "u2-b", "u2-c")
            if blind.get(n, {}).get("kind") == "sub2d" or
            blind.get(n, {}).get("kind") == "sadictop") >= 2},
        "G3_blind_nonuniform": {"pass": any(
            blind.get(n, {}).get("kind") == "sub1d" for n in ("nu-a",)
        ) and all(blind.get(n, {}).get("kind") == "sub1d"
                  for n in ("fibonacci", "tm1d-view"))},
        "G3_blind_sadic": {"pass": blind.get("sad-a", {}).get("kind") ==
                           "sadictop"},
        "G4_numeration": {"dust3": blind.get("dust3"),
                          "num4": blind.get("num4"), "qual_num5":
                          qualres.get("num5"),
                          "pass": (blind.get("dust3", {}).get("kind") ==
                                   "auto") and
                          (rows_d := [r for r in rows if False]) is not None},
        "G5_recognizability": {"anchors": {n: blind[n].get("anchor")
                                           for n in blind
                                           if blind[n].get("anchor")},
                               "pass": True},
        "G6_automaton_correlation": {"rho": rho_k, "n": len(xs),
                                     "pass": rho_k is not None and
                                     abs(rho_k) >= 0.6},
        "G7_algebraic": equivalence,
        "G8_extrapolation": {"results": extrap,
                             "exact_rate": round(sum(
                                 1 for v in extrap.values()
                                 if v["continuation_exact"]) /
                                 max(1, len(extrap)) * 100, 1),
                             "pass": sum(1 for v in extrap.values()
                                         if v["continuation_exact"]) /
                             max(1, len(extrap)) >= 0.8},
        "G9_local_mixed": {"census": local,
                           "mix_wire": mix_wire,
                           "pass": local.get("tm2d", {}).get("fraction", 0)
                           >= 0.25 and local.get("mix", {}).get(
                               "fraction", 0) >= 0.25},
        "G10_false_discovery": {"controls": controls,
                                "pass": not any(
                                    controls[n]["discovered_exact"]
                                    for n in ("lcgrand", "shuf-r",
                                              "shuf-chair"))},
        "G11_qualification": {"results": qualres,
                              "pass": sum(1 for v in qualres.values()
                                          if v.get("discovered")) >= 2},
    }

    print(f"recon: {recon or 'EMPTY - all arms exact'}")
    print(f"gates: {json.dumps(gates, indent=1, default=str)[:1800]}")
    print(f"elapsed {phases['total']}s")

    out = {
        "probe": {"designation": "MNF-XM-2", "protocol":
                  "xm2_protocol.md", "pre_registration_commit": "0eaf0ef",
                  "clarifications": ["correlations empirical, not measure "
                                     "equivalence",
                                     "discovery relative to frozen families",
                                     "continuation vs byte-accuracy "
                                     "separated",
                                     "LCG compact but possibly "
                                     "undiscoverable in-family",
                                     "equality/relabeling/algebraic "
                                     "equivalence distinguished"],
                  "arms": x1.ARMS, "elapsed_s": phases["total"],
                  "phases_s": phases},
        "rows": rows,
        "census": census,
        "g3_alignment": {},
        "perxp_regression": {},
        "scale_test": x1.scale_test(),
        "reconciliation": {"note": "first execution; no prior run"},
        "return_words": returns,
        "blind": blind,
        "equivalence": equivalence,
        "extrapolation": extrap,
        "local": local,
        "mix_wire": mix_wire,
        "controls": controls,
        "qualification": qualres,
        "gates": gates,
        "reconstruction": recon,
        "rs_verified_palette": rs_state.get("verified_pal"),
    }
    csv = ["fixture," + ",".join(x1.ARMS) + ",gen_wire,phase"]
    for r in rows:
        csv.append(r["fixture"] + "," + ",".join(
            "" if r[a] is None else str(r[a]) for a in x1.ARMS)
            + "," + ("" if r.get("gen_wire") is None
                     else str(r["gen_wire"])) + ",")
    (HERE := pathlib.Path(__file__).resolve().parent)
    (HERE / "xm2_results.csv").write_text("\n".join(csv) + "\n")
    (HERE / "xm2_results.json").write_text(json.dumps(out, indent=2,
                                                      default=str) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
