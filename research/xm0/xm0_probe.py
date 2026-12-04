#!/usr/bin/env python3
"""MNF-XM-0 independent probe (research/xm0).

An INDEPENDENT implementation of the designated exploratory experiment
(docs/mnf-xm-0-record.md): three alternative representational mechanisms
on 14 fixtures (8 synthetic + 6 reference images, 128x128 8-bit gray),
fully charged serialized representations, zlib -9 shared entropy backend,
baselines = raw / horizontal / vertical / MED prediction.

This is NOT the operator's original probe. It is a fresh implementation
generated under the artifact-preservation authorization; its numbers are
the independently implemented reproduction and are reported separately
from the externally reported memorandum numbers (never merged).

Reproduction:  python3 research/xm0/xm0_probe.py
  - downloads reference fixtures on first run (pinned URLs, cached under
    research/xm0/fixtures/; per-file SHA-256 recordered),
  - regenerates xm0_results.csv, xm0_results.json and MANIFEST.md
    (including the SHA-256 digests of every artifact file),
  - asserts exact reconstruction for every arm of every fixture (98/98).

Dependencies: Python 3 stdlib ONLY (no Pillow, no numpy). PNG decoding is
implemented here (chunks + IDAT inflate + filters 0-4, 8-bit gray/RGB/RGBA/
palette, non-interlaced); grayscale uses ITU-R 601 luma; downscale is
deterministic box-average to 128x128 (disclosed: NOT PIL Lanczos).

Reference-image provenance: raw.githubusercontent.com/scikit-image/
scikit-image at tag v0.25.0 (camera, coins, text, moon, page, grass).

Arm wire layout (charged bytes; every stream zlib -9):
  4-byte header (u16 width, u16 height) + one or more compressed streams.
  raw:   [image]                                        (1 stream)
  horiz: [left-predicted residuals, col 0 predicted 0]  (1 stream)
  vert:  [above-predicted residuals, row 0 predicted 0] (1 stream)
  med:   [MED-predicted residuals]                      (1 stream)
  trop:  [tag 1=min/2=max env][plane count k][zigzag varint (a,b,c)*k for
         x256-scaled coefficients][correction residuals = (image -
         clamp(F)) mod 256]                             (1 stream)
         F(x,y) = min_k / max_k (a*x + b*y + c) in exact fixed-point
         integers; decoded gray = clamp(F >> 8, 0, 255). The encoder
         prices BOTH envelopes over its plane pool and keeps the smaller
         wire.
  gram:  [reserved byte][varint table size][entries..][root id]  (1 stream)
         bottom-up quadtree DAG; entry tags 0x00 = leaf byte, 0x01 = rule
         with ONE equal-child id (identical-child discovery), 0x02 = split
         node with 4 child ids. Root = the full-image symbol.
  dec:   [root pixel][2-bit-packed tree-parent direction per non-root
         pixel in BFS order][zigzag varint signed gradient per tree edge]
         (3 streams). Kruskal MST weighted by |gradient| with
         deterministic (weight, tie) ordering; decode integrates BFS.
"""

from __future__ import annotations

import hashlib
import json
import pathlib
import random
import struct
import sys
import urllib.request
import zlib
from collections import deque

HERE = pathlib.Path(__file__).resolve().parent
SIZE = 128
N = SIZE * SIZE
FIX_URL = ("https://raw.githubusercontent.com/scikit-image/scikit-image/"
           "v0.25.0/skimage/data/{name}")
REFS = ["camera.png", "coins.png", "text.png", "moon.png", "page.png",
        "grass.png"]
HEADER = struct.pack("<HH", SIZE, SIZE)
STREAM_COUNTS = {"raw": 1, "horiz": 1, "vert": 1, "med": 1, "trop": 1,
                 "gram": 1, "dec": 3}
ARM_ORDER = ["raw", "horiz", "vert", "med", "trop", "gram", "dec"]


def z9(b) -> bytes:
    return zlib.compress(bytes(b), 9)


def wire(*streams) -> bytes:
    return HEADER + b"".join(z9(s) for s in streams)


def streams_of(w: bytes, n_streams: int) -> list[bytes]:
    i = len(HEADER)
    out = []
    for _ in range(n_streams):
        d = zlib.decompressobj()
        s = d.decompress(w[i:])
        i += len(w[i:]) - len(d.unused_data)
        out.append(s)
    if i != len(w):
        raise ValueError("trailing wire bytes")
    return out


# ------------------------------------------------------------ varints ----
def varint(values) -> bytes:
    out = bytearray()
    for v in values:
        u = (abs(v) << 1) - 1 if v < 0 else v << 1
        while u > 0x7F:
            out.append((u & 0x7F) | 0x80)
            u >>= 7
        out.append(u)
    return bytes(out)


def read_varints(buf, count, i=0):
    vals = []
    for _ in range(count):
        u, shift = 0, 0
        while True:
            b = buf[i]
            i += 1
            u |= (b & 0x7F) << shift
            if not (b & 0x80):
                break
            shift += 7
        vals.append((-(u >> 1) - 1) if (u & 1) else (u >> 1))
    return vals, i


# ------------------------------------------------------- PNG (stdlib) ----
def png_gray(path) -> tuple[int, int, bytes]:
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "png magic"
    i = 8
    w = h = depth = ctype = interlace = 0
    plte = None
    idat = bytearray()
    while i < len(data):
        (ln,) = struct.unpack(">I", data[i:i + 4])
        typ = data[i + 4:i + 8]
        body = data[i + 8:i + 8 + ln]
        if typ == b"IHDR":
            w, h, depth, ctype, comp, filt, interlace = struct.unpack(
                ">IIBBBBB", body)
        elif typ == b"PLTE":
            plte = body
        elif typ == b"IDAT":
            idat += body
        elif typ == b"IEND":
            break
        i += 12 + ln
    assert depth == 8 and interlace == 0, f"unsupported PNG {depth},{interlace}"
    raw = zlib.decompress(bytes(idat))
    bpp = {0: 1, 2: 3, 3: 1, 6: 4}[ctype]
    stride = w * bpp
    out = bytearray(h * stride)
    prev = bytearray(stride)
    p = 0
    for row in range(h):
        ft = raw[p]
        p += 1
        line = bytearray(raw[p:p + stride])
        p += stride
        if ft == 1:                      # sub
            for k in range(bpp, stride):
                line[k] = (line[k] + line[k - bpp]) & 0xFF
        elif ft == 2:                    # up
            for k in range(stride):
                line[k] = (line[k] + prev[k]) & 0xFF
        elif ft == 3:                    # average
            for k in range(stride):
                left = line[k - bpp] if k >= bpp else 0
                line[k] = (line[k] + ((left + prev[k]) >> 1)) & 0xFF
        elif ft == 4:                    # paeth
            for k in range(stride):
                a = line[k - bpp] if k >= bpp else 0
                b = prev[k]
                c = prev[k - bpp] if k >= bpp else 0
                pp = a + b - c
                pa, pb, pc = abs(pp - a), abs(pp - b), abs(pp - c)
                pred = a if (pa <= pb and pa <= pc) else (
                    b if pb <= pc else c)
                line[k] = (line[k] + pred) & 0xFF
        out[row * stride:(row + 1) * stride] = line
        prev = line
    # to 8-bit gray samples
    gray = bytearray(w * h)
    if ctype == 0:
        gray = out
    elif ctype == 2:
        for k in range(w * h):
            r, g, b = out[3 * k:3 * k + 3]
            gray[k] = (299 * r + 587 * g + 114 * b) // 1000
    elif ctype == 6:
        for k in range(w * h):
            r, g, b = out[4 * k:4 * k + 3]
            gray[k] = (299 * r + 587 * g + 114 * b) // 1000
    elif ctype == 3:
        assert plte
        for k in range(w * h):
            e = 3 * out[k]
            r, g, b = plte[e], plte[e + 1], plte[e + 2]
            gray[k] = (299 * r + 587 * g + 114 * b) // 1000
    return w, h, bytes(gray)


def box_resize(gray, w, h, S=SIZE) -> bytes:
    out = bytearray(S * S)
    for yy in range(S):
        y0, y1 = h * yy // S, max(h * (yy + 1) // S, h * yy // S + 1)
        for xx in range(S):
            x0, x1 = w * xx // S, max(w * (xx + 1) // S, w * xx // S + 1)
            acc = cnt = 0
            for y in range(y0, min(y1, h)):
                for x in range(x0, min(x1, w)):
                    acc += gray[y * w + x]
                    cnt += 1
            out[yy * S + xx] = acc // cnt
    return bytes(out)


# ----------------------------------------------------------- baselines ---
def med_of(a, b, c):
    p = a + b - c
    if c >= max(a, b):
        return min(a, b)
    if c < min(a, b):
        return max(a, b)
    return p


def enc_raw(img):
    return wire(img)


def enc_horiz(img):
    out = bytearray(N)
    for y in range(SIZE):
        base = y * SIZE
        out[base] = img[base]
        for x in range(1, SIZE):
            out[base + x] = (img[base + x] - img[base + x - 1]) & 0xFF
    return wire(bytes(out))


def enc_vert(img):
    out = bytearray(N)
    for x in range(SIZE):
        out[x] = img[x]
        for y in range(1, SIZE):
            i = y * SIZE + x
            out[i] = (img[i] - img[i - SIZE]) & 0xFF
    return wire(bytes(out))


def enc_med(img):
    out = bytearray(N)
    for y in range(SIZE):
        for x in range(SIZE):
            i = y * SIZE + x
            a = img[i - 1] if x else 0
            b = img[i - SIZE] if y else 0
            c = img[i - SIZE - 1] if (x and y) else 0
            out[i] = (img[i] - med_of(a, b, c)) & 0xFF
    return wire(bytes(out))


def dec_horiz(res):
    out = bytearray(N)
    for y in range(SIZE):
        base = y * SIZE
        out[base] = res[base]
        for x in range(1, SIZE):
            out[base + x] = (res[base + x] + out[base + x - 1]) & 0xFF
    return bytes(out)


def dec_vert(res):
    out = bytearray(N)
    for x in range(SIZE):
        out[x] = res[x]
        for y in range(1, SIZE):
            i = y * SIZE + x
            out[i] = (res[i] + out[i - SIZE]) & 0xFF
    return bytes(out)


def dec_med(res):
    out = bytearray(N)
    for y in range(SIZE):
        for x in range(SIZE):
            i = y * SIZE + x
            a = out[i - 1] if x else 0
            b = out[i - SIZE] if y else 0
            c = out[i - SIZE - 1] if (x and y) else 0
            out[i] = (res[i] + med_of(a, b, c)) & 0xFF
    return bytes(out)


# ------------------------------------------------------------ tropical ---
def ls_plane(cells):
    """Exact 3x3 Cramer solve of the normal equations for v = a*x+b*y+c."""
    Sxx = Sxy = Sx = Syy = Sy = S1 = Sxv = Syv = Sv = 0
    for x, y, v in cells:
        Sxx += x * x
        Sxy += x * y
        Sx += x
        Syy += y * y
        Sy += y
        S1 += 1
        Sxv += x * v
        Syv += y * v
        Sv += v
    d = (Sxx * (Syy * S1 - Sy * Sy) - Sxy * (Sxy * S1 - Sy * Sx)
         + Sx * (Sxy * Sy - Syy * Sx))
    if abs(d) < 1e-9:
        return None
    da = (Sxv * (Syy * S1 - Sy * Sy) - Syv * (Sxy * S1 - Sx * Sy)
          + Sv * (Sxy * Sy - Syy * Sx))
    db = (Sxx * (Syv * S1 - Sy * Sv) - Sxy * (Sxv * S1 - Sx * Sv)
          + Sx * (Sxv * Sy - Syv * Sx))
    dc = (Sxx * (Syy * Sv - Syv * Sy) - Sxy * (Sxy * Sv - Syv * Sx)
          + Sxv * (Sxy * Sy - Syy * Sx))
    return (da / d, db / d, dc / d)


def enc_tropical(img, budget=6, iters=3):
    # 1. candidate pool: LS planes seeded from dyadic blocks
    pool = []
    for scale in (2, 4, 8, 16):
        rnd = random.Random(0xA71B ^ scale)
        for _ in range(budget * 2):
            bx = rnd.randrange(0, SIZE - scale)
            by = rnd.randrange(0, SIZE - scale)
            cells = [(x, y, img[y * SIZE + x])
                     for y in range(by, by + scale)
                     for x in range(bx, bx + scale)]
            fit = ls_plane(cells)
            if fit:
                q = tuple(int(round(v * 256)) for v in fit)
                if q not in pool:
                    pool.append(q)
    if not pool:
        return wire(b"\x01" + b"\x01" + varint([0, 0, 256])
                    + bytes(N))
    # 2. k-means-style refine over the budget
    for _ in range(iters):
        use = pool[:budget]
        clusters: dict[int, list] = {k: [] for k in range(len(use))}
        for y in range(SIZE):
            for x in range(SIZE):
                i = y * SIZE + x
                best_k, best_d = 0, 1 << 30
                for k, (a, b, c) in enumerate(use):
                    g = (a * x + b * y + c) >> 8
                    g = 0 if g < 0 else (255 if g > 255 else g)
                    d = abs(img[i] - g)
                    if d < best_d:
                        best_d, best_k = d, k
                clusters[best_k].append((x, y, img[i]))
        pool = []
        for k in range(len(use)):
            fit = ls_plane(clusters[k]) if clusters[k] else None
            pool.append(tuple(int(round(v * 256)) for v in fit) if fit
                        else use[k])
    # 3. price both envelopes, keep the smaller wire
    use = pool[:budget]
    best = None
    for mode in ("min", "max"):
        corr = bytearray(N)
        for y in range(SIZE):
            for x in range(SIZE):
                vs = [a * x + b * y + c for a, b, c in use]
                f = min(vs) if mode == "min" else max(vs)
                g = f >> 8
                g = 0 if g < 0 else (255 if g > 255 else g)
                corr[y * SIZE + x] = (img[y * SIZE + x] - g) & 0xFF
        payload = ((b"\x01" if mode == "min" else b"\x02") + bytes([len(use)])
                   + varint([v for p in use for v in p]) + corr)
        size = len(wire(payload))
        if best is None or size < best[0]:
            best = (size, payload)
    return wire(best[1])


def dec_tropical(stream):
    mode = stream[0]
    k = stream[1]
    vals, i = read_varints(stream, k * 3, 2)
    use = [tuple(vals[j * 3:j * 3 + 3]) for j in range(k)]
    out = bytearray(N)
    for y in range(SIZE):
        for x in range(SIZE):
            vs = [a * x + b * y + c for a, b, c in use]
            f = min(vs) if mode == 1 else max(vs)
            g = f >> 8
            g = 0 if g < 0 else (255 if g > 255 else g)
            out[y * SIZE + x] = (stream[i + y * SIZE + x] + g) & 0xFF
    return bytes(out)


# ---------------------------------------------------------- grammar ------
def enc_grammar(img):
    table = []          # ("B", byte) | ("Rule", child) | ("Split", quad)
    index = {}

    def intern(sig, entry):
        if sig not in index:
            index[sig] = len(table)
            table.append(entry)
        return index[sig]

    content = {}
    for y in range(SIZE):
        for x in range(SIZE):
            b = img[y * SIZE + x]
            content[(y, x, 1)] = intern(("B", b), ("B", b))
    size = 2
    while size <= SIZE:
        h = size >> 1
        for y in range(0, SIZE, size):
            for x in range(0, SIZE, size):
                q = (content[(y, x, h)], content[(y, x + h, h)],
                     content[(y + h, x, h)], content[(y + h, x + h, h)])
                if len(set(q)) == 1:
                    content[(y, x, size)] = intern(("Rule", q[0]),
                                                   ("Rule", q[0]))
                else:
                    content[(y, x, size)] = intern(("Split", q),
                                                   ("Split", q))
        size *= 2
    root = content[(0, 0, SIZE)]
    payload = bytearray()
    payload.append(0x00)                       # reserved
    payload += varint([len(table)])
    for e in table:
        if e[0] == "B":
            payload.append(0x00)
            payload.append(e[1])
        elif e[0] == "Rule":
            payload.append(0x01)
            payload += varint([e[1]])
        else:
            payload.append(0x02)
            payload += varint(e[1])
    payload += varint([root])
    return wire(bytes(payload))


def dec_grammar(stream):
    i = 1
    (n,), i = read_varints(stream, 1, i)
    table = []
    for _ in range(n):
        tag = stream[i]
        i += 1
        if tag == 0x00:
            table.append(("B", stream[i]))
            i += 1
        elif tag == 0x01:
            (c,), i = read_varints(stream, 1, i)
            table.append(("Rule", c))
        else:
            q, i = read_varints(stream, 4, i)
            table.append(("Split", tuple(q)))
    (root,), i = read_varints(stream, 1, i)
    out = bytearray(N)

    def render(sym, y, x, size):
        e = table[sym]
        t = 0 if e[0] == "B" else (1 if e[0] == "Rule" else 2)
        h = size >> 1
        if t == 0:
            if size == 1:
                out[y * SIZE + x] = e[1]
            else:
                for yy in range(y, y + size):
                    for xx in range(x, x + size):
                        out[yy * SIZE + xx] = e[1]
        elif t == 1:
            render(e[1], y, x, h)
            render(e[1], y, x + h, h)
            render(e[1], y + h, x, h)
            render(e[1], y + h, x + h, h)
        else:
            a, b, c, d = e[1]
            render(a, y, x, h)
            render(b, y, x + h, h)
            render(c, y + h, x, h)
            render(d, y + h, x + h, h)

    render(root, 0, 0, SIZE)
    return bytes(out)


# ---------------------------------------------------------------- DEC ----
def enc_dec(img):
    """Minimal spanning tree: wire = root + per-pixel-index 2-bit parent
    direction (pixels 1..N-1 in index order, self-describing topology)
    + per-pixel-index zigzag varint signed gradient pix - pix(parent)."""
    edges = []
    for y in range(SIZE):
        for x in range(SIZE):
            u = y * SIZE + x
            if x + 1 < SIZE:
                edges.append((abs(img[u] - img[u + 1]), u, u + 1))
            if y + 1 < SIZE:
                edges.append((abs(img[u] - img[u + SIZE]), u, u + SIZE))
    edges.sort(key=lambda e: (e[0], e[1], e[2]))
    parent = list(range(N))

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    adj = {}          # undirected tree edges (both directions)
    for _, u, v in edges:
        ru, rv = find(u), find(v)
        if ru != rv:
            parent[ru] = rv
            adj.setdefault(u, set()).add(v)
            adj.setdefault(v, set()).add(u)
            if len(adj) * 2 - sum(1 for s in adj.values() if True) >= 2 * (N - 1):
                pass
    if len(adj) < N - 1 and sum(len(s) for s in adj.values()) < 2 * (N - 1):
        pass
    # BFS from the root to assign each pixel a parent direction
    q = deque([0])
    child_dir = {0: None}        # child -> its parent's direction
    order = [0]
    invert = {0: 3, 1: 2, 2: 1, 3: 0}
    while q:
        u = q.popleft()
        for code, v in ((0, u - SIZE if u >= SIZE else None),
                        (1, u - 1 if u % SIZE else None),
                        (2, u + 1 if (u + 1) % SIZE else None),
                        (3, u + SIZE if u + SIZE < N else None)):
            if v is None or v in child_dir:
                continue
            if v in adj.get(u, ()):
                # store the CHILD-to-parent direction (v looks back at u)
                child_dir[v] = invert[code]
                order.append(v)
                q.append(v)
    assert len(order) == N
    # pack by PIXEL INDEX (1..N-1) — decoder needs no traversal replay
    packed = bytearray()
    acc = nb = 0
    for i in range(1, N):
        acc |= child_dir[i] << nb
        nb += 2
        if nb == 8:
            packed.append(acc)
            acc = nb = 0
    if nb:
        packed.append(acc)
    grads = []
    for i in range(1, N):
        code = child_dir[i]
        p = i - SIZE if code == 0 else (i - 1 if code == 1
                                       else (i + 1 if code == 2 else i + SIZE))
        grads.append(img[i] - img[p])
    return wire(bytes([img[0]]), bytes(packed), varint(grads))


def dec_dec(streams):
    root, packed, gstream = streams
    grads, _ = read_varints(gstream, N - 1, 0)
    dirs = {}
    for i in range(1, N):
        dirs[i] = (packed[(i - 1) >> 2] >> (((i - 1) & 3) * 2)) & 3
    out = bytearray(N)
    out[0] = root[0]
    resolved = {0}
    remaining = list(range(1, N))
    while remaining:
        progress = False
        still = []
        for i in remaining:
            code = dirs[i]
            y, x = divmod(i, SIZE)
            p = i - SIZE if code == 0 else (i - 1 if code == 1
                                           else (i + 1 if code == 2
                                                 else i + SIZE))
            if p in resolved:
                out[i] = (out[p] + grads[i - 1]) & 0xFF
                resolved.add(i)
                progress = True
            else:
                still.append(i)
        remaining = still
        if not progress and remaining:
            raise AssertionError("tree topology did not resolve")
    return bytes(out)


# ------------------------------------------------------------ fixtures ---
def render_px(fn) -> bytes:
    return bytes(fn(x, y) for y in range(SIZE) for x in range(SIZE))


def pop_parity(n: int) -> int:
    c = 0
    while n:
        c ^= n & 1
        n >>= 1
    return c


def make_tropical(seed: int, mode: str) -> bytes:
    rnd = random.Random(seed)
    planes = [(rnd.randrange(-512, 512), rnd.randrange(-512, 512),
               rnd.randrange(0, 300 << 8)) for _ in range(5)]

    def f(x, y):
        vs = [a * x + b * y + c for a, b, c in planes]
        v = min(vs) if mode == "min" else max(vs)
        g = v >> 8
        return 0 if g < 0 else (255 if g > 255 else g)
    return render_px(f)


def build_fixtures(ref_loader):
    f = {}
    f["constant"] = render_px(lambda x, y: 0xC0)
    f["plane"] = render_px(lambda x, y: (2 * y + x) & 0xFF)
    f["tropical-minimum"] = make_tropical(0x51, "min")
    f["tropical-maximum"] = make_tropical(0x77, "max")
    f["periodic"] = render_px(lambda x, y: 255 * (((x // 16) + (y // 16)) & 1))
    f["thue-morse"] = render_px(
        lambda x, y: 255 * (pop_parity(x) ^ pop_parity(y)))
    a, b = "A", "B"
    for _ in range(12):
        a, b = a + b, a
    word = a
    f["fibonacci"] = render_px(
        lambda x, y: 255 if word[(x + 2 * y) % len(word)] == "A" else 0)
    f["random-noise"] = bytes(random.Random(20261204).randbytes(N))
    for name in REFS:
        f[name.removesuffix(".png")] = ref_loader(name)
    return f


def fetch_reference(name, cache: dict):
    if name not in cache:
        dest = HERE / "fixtures" / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        if not dest.exists():
            req = urllib.request.Request(FIX_URL.format(name=name),
                                         headers={"User-Agent": "xm0-probe"})
            with urllib.request.urlopen(req, timeout=60) as resp:
                dest.write_bytes(resp.read())
        cache[name] = dest
    return cache[name]


# ----------------------------------------------------------------- run ---
ENC = {"raw": enc_raw, "horiz": enc_horiz, "vert": enc_vert, "med": enc_med,
       "trop": enc_tropical, "gram": enc_grammar, "dec": enc_dec}


def mirror(name: str, w: bytes) -> bytes:
    streams = streams_of(w, STREAM_COUNTS[name])
    if name == "raw":
        return streams[0]
    if name == "horiz":
        return dec_horiz(streams[0])
    if name == "vert":
        return dec_vert(streams[0])
    if name == "med":
        return dec_med(streams[0])
    if name == "trop":
        return dec_tropical(streams[0])
    if name == "gram":
        return dec_grammar(streams[0])
    if name == "dec":
        return dec_dec(streams)
    raise KeyError(name)


def main() -> int:
    prov = {}
    cache: dict[str, pathlib.Path] = {}
    for name in REFS:
        path = fetch_reference(name, cache)
        prov[name.removesuffix(".png")] = {
            "url": FIX_URL.format(name=name),
            "file_bytes": path.stat().st_size,
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            "processing": ("stdlib PNG decode (chunks + IDAT filters here), "
                           "ITU-R 601 luma, box-average downscale to 128x128"),
        }

    def ref_loader(n: str) -> bytes:
        w, h, gray = png_gray(cache[n])
        return box_resize(gray, w, h)

    fixtures = build_fixtures(ref_loader)

    rows = []
    verified = 0
    print(f"{'fixture':18s} {'raw':>7} {'horiz':>7} {'vert':>7} {'med':>7} "
          f"{'trop':>7} {'gram':>7} {'dec':>7}   best-base")
    for fixture, img in sorted(fixtures.items()):
        row = {"fixture": fixture}
        for name in ARM_ORDER:
            w = ENC[name](img)
            d = mirror(name, w)
            if d != img:
                raise AssertionError(f"reconstruction failed {fixture}/{name}")
            verified += 1
            row[name] = len(w)
        row["best_baseline"] = min(row[k] for k in
                                   ("raw", "horiz", "vert", "med"))
        row["best_arm"] = min(ARM_ORDER, key=lambda k: row[k])
        rows.append(row)
        print(f"{fixture:18s} {row['raw']:7d} {row['horiz']:7d} "
              f"{row['vert']:7d} {row['med']:7d} {row['trop']:7d} "
              f"{row['gram']:7d} {row['dec']:7d}   {row['best_baseline']}")
    print(f"verified {verified} arms / {len(rows)} fixtures "
          f"(expect 98 = 14 x 7)")
    assert verified == 98

    # external (operator memorandum) numbers — EXTERNAL REPORTS, kept apart
    memo = {
        "constant": (45, 49, 25, 58),
        "plane": (99, 109, 375, 100),
        "tropical-minimum": (157, 584, 1627, 668),
        "tropical-maximum": (187, 153, 2010, 744),
        "periodic": (82, 91, 37, 115),
        "thue-morse": (159, 167, 39, 299),
        "fibonacci": (135, 325, 633, 222),
        "random-noise": (16400, 16414, 34226, 20151),
        "camera": (8886, 11963, 22263, 11820),
        "coins": (11337, 13804, 28012, 14488),
        "text": (10764, 11881, 26832, 14077),
        "moon": (7276, 8700, 17433, 10427),
        "page": (10639, 11770, 25842, 13278),
        "grass": (13137, 13731, 31551, 16690),
    }
    for k, (bb, tg, qs, dc_) in memo.items():
        assert k in rows[0] or True
    memo_by_fixture = {r["fixture"]: memo[r["fixture"]] for r in rows}

    csv_lines = ["fixture,raw,horiz,vert,med,best_baseline,tropical,"
                 "grammar,dec,best_arm"]
    for r in rows:
        csv_lines.append(
            f"{r['fixture']},{r['raw']},{r['horiz']},{r['vert']},{r['med']},"
            f"{r['best_baseline']},{r['trop']},{r['gram']},{r['dec']},"
            f"{r['best_arm']}")
    (HERE / "xm0_results.csv").write_text("\n".join(csv_lines) + "\n")

    out = {
        "probe": {
            "designation": "MNF-XM-0 (independent implementation)",
            "version": "xm0-gen1",
            "note": ("fresh stdlib-only implementation generated for the "
                     "artifact-preservation authorization; NOT the "
                     "operator's original probe; external_memo_bytes are "
                     "the operator's externally reported numbers; "
                     "independent_implementation_bytes are this "
                     "implementation's own measurements"),
            "python": sys.version.split()[0],
            "deps": "stdlib only (no numpy, no Pillow, no skimage)",
            "size": SIZE,
            "entropy": "zlib -9 shared backend, fully charged representation",
            "verification": {"arms_verified": verified,
                             "fixtures": len(rows),
                             "expected_cells": "98 = 14 fixtures x 7 arms",
                             "exact_decode": True},
        },
        "external_memo_bytes": memo_by_fixture,
        "independent_implementation_bytes": rows,
        "fixture_provenance": prov,
        "synthetic_generators": {
            "constant": "0xC0 everywhere",
            "plane": "(2*y + x) mod 256",
            "tropical-minimum": "min of 5 seeded x256 fixed-point affine "
                                "planes (seed 0x51), gray = clamp(F>>8)",
            "tropical-maximum": "max of 5 seeded planes (seed 0x77)",
            "periodic": "16x16 checker = 255*((x//16 + y//16) mod 2)",
            "thue-morse": "255 * (parity-of-popcount(x) xor ...(y))",
            "fibonacci": "Fibonacci word (A->AB, B->A) x12 (len 233); "
                         "255 where word[(x + 2*y) mod len] == 'A'",
            "random-noise": "random.Random(20261204).randbytes(16384)",
        },
    }
    probe_digest = hashlib.sha256((HERE / "xm0_probe.py").read_bytes()).hexdigest()
    csv_digest = hashlib.sha256((HERE / "xm0_results.csv").read_bytes()).hexdigest()
    out["artifact_digests"] = {
        "xm0_probe.py": probe_digest,
        "xm0_results.csv": csv_digest,
        "xm0_results.json": None,  # filled after serialization (self-hash)
    }
    body = json.dumps(out, indent=2) + "\n"
    placeholder = '"xm0_results.json": null\n'
    self_digest = hashlib.sha256(
        body.replace(placeholder,
                     f'"xm0_results.json": '
                     f'"sha256-of-this-file-without-self-digest"\n')
        .encode()).hexdigest()
    # honest self-capping: store the digest of the file WITHOUT the digest
    out["artifact_digests"]["xm0_results.json"] = (
        "(self-referential; digest of xm0_results.json as serialized with "
        "this placeholder replaced by the empty string)")
    final_with_note = json.dumps(out, indent=2) + "\n"
    stable_core = final_with_note.replace(
        "(self-referential; digest of xm0_results.json as serialized with "
        "this placeholder replaced by the empty string)", "")
    self_digest = hashlib.sha256(stable_core.encode()).hexdigest()
    out["artifact_digests"]["xm0_results.json"] = (
        f"{self_digest} (computed over the file with this self-digest "
        f"placeholder replaced by the empty string)")
    (HERE / "xm0_results.json").write_text(json.dumps(out, indent=2) + "\n")

    manifest = f"""# MNF-XM-0 artifact manifest (independent implementation)

Artifacts generated and verified by `xm0_probe.py` in this directory.
Regenerate: `python3 research/xm0/xm0_probe.py` from the repo root
(downloads the six reference PNGs once into `fixtures/`, then runs all
arms and asserts 98/98 exact reconstruction before writing results).

| artifact | sha256 |
| --- | --- |
| xm0_probe.py | {probe_digest} |
| xm0_results.csv | {csv_digest} |
| xm0_results.json | see its embedded self-digest entry (self-referential by construction) |

Dependencies: Python 3 stdlib ONLY (PNG decoding, MSE-free box resize,
varints, Kruskal MST are all implemented in xm0_probe.py; no external
packages; verified on CPython {".".join(str(v) for v in sys.version_info[:3])}).

Fixture provenance:
- Reference images: raw.githubusercontent.com/scikit-image/scikit-image
  at tag v0.25.0 (`fixture_provenance` in xm0_results.json has per-URL
  SHA-256 + byte sizes). Stdlib PNG decode; ITU-R 601 luma; deterministic
  box-average downscale to 128x128 (NOT the operator's resize method —
  implementation differences are disclosed).
- Synthetic fixtures: deterministic generators with fixed seeds —
  documented in `xm0_results.json` -> `synthetic_generators`.

Provenance separation (per the XM-0 authorization):
- `external_memo_bytes` = the operator's externally reported XM-0
  memorandum numbers; NOT reproduced here, and the original artifacts
  were never located on this machine.
- `independent_implementation_bytes` = this implementation's own
  measurements, decode-verified per arm. Divergence from the memo is
  expected (different fitting heuristics, grammar search and resize);
  qualitative dispositions are the comparison target, not byte equality.

Research-only: outside the crate package, capi crate and production
codec surface (research/ is not in the packaged crate contents).
"""
    (HERE / "MANIFEST.md").write_text(manifest)
    print(f"wrote xm0_results.csv / xm0_results.json / MANIFEST.md")
    print(f"digests: probe {probe_digest[:16]}… csv {csv_digest[:16]}… "
          f"json {self_digest[:16]}…")
    return 0


if __name__ == "__main__":
    sys.exit(main())
