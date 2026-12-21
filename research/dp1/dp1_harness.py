#!/usr/bin/env python3
"""MNF-DP1 harness — fixture materialization, clock, byte-only loader, meter.

Research-only per docs/mnf-dp1-protocol.md (no src/ edits, no production wire).
Fixtures materialize from docs/mnf-dp1-population.md, the single frozen source.
Discovery modules receive fixture bytes + neutral ids ONLY (G4).
"""
import hashlib, json, struct, sys, time, zlib
from pathlib import Path

D = Path(__file__).resolve().parent
FIXDIR = D / "fixtures"
RAW = D / "evidence" / "raw"
CLOCK = D / ".clock.json"
POPJSON = D / "population.json"
GLOBAL_BUDGET_S = 3 * 3600
ARM_DEADLINE_S = 120

# ---------------------------------------------------------------- keystream
class KS:
    """K(SEED): s <- (1103515245*s + 12345) mod 2^31; byte = (s>>23)&0xFF."""
    def __init__(self, seed):
        self.s = seed & 0x7FFFFFFF
    def byte(self):
        self.s = (1103515245 * self.s + 12345) & 0x7FFFFFFF
        return (self.s >> 23) & 0xFF
    def distinct(self, n):
        out, seen = [], set()
        while len(out) < n:
            b = self.byte()
            if b not in seen:
                seen.add(b); out.append(b)
        return bytes(out)
    def kpos(self, n, W, H):
        pos, seen = [], set()
        while len(pos) < n:
            i = self.byte() % H  # row
            j = self.byte() % W  # column
            if (i, j) in seen:
                continue
            seen.add((i, j)); pos.append((i, j))
        return pos
    def shuffle(self, buf):
        """Frozen Fisher-Yates descending: advance the 31-bit state once per
        step; j = current state mod (k+1) (population §6)."""
        a = bytearray(buf)
        for k in range(len(a) - 1, 0, -1):
            self.byte()
            j = self.s % (k + 1)
            a[k], a[j] = a[j], a[k]
        return bytes(a)

def seed(sym):
    """Symbolic seed 0x00D1<SYM>: first 8 hex digits of SHA-256('DP1-<SYM>')."""
    return int(hashlib.sha256(("DP1-" + sym).encode()).hexdigest()[:8], 16)

SEEDS = ["PM01", "PM02", "PM03", "PS03", "PE01", "PC01", "PC02",
         "CGM1", "CGM2", "CGM3", "CGS3", "CGE1",
         "CQM1", "CQM2", "CQM3", "CQS3", "CQE1", "CQC1", "CQC2",
         "PTM1", "PTS3", "PTA1", "PTR1", "PTE1", "PTC1",
         "SHR1", "SHC1", "LZ1"]

def seed_table():
    return {s: seed(s) for s in SEEDS}

# ---------------------------------------------------------------- GF(256)
_POLY = 0x11B  # x^8 + x^4 + x^3 + x^2 + 1 (frozen, protocol §4)

def _gf_mul(a, b):
    r = 0
    while b:
        if b & 1:
            r ^= a
        b >>= 1
        a <<= 1
        if a & 0x100:
            a ^= _POLY
    return r & 0xFF

MUL = [[_gf_mul(a, b) for b in range(256)] for a in range(256)]

def _gf_pow(a, e):
    r, base = 1, a
    while e:
        if e & 1:
            r = _gf_mul(r, base)
        base = _gf_mul(base, base)
        e >>= 1
    return r

INV = [0] * 256
for a in range(1, 256):
    INV[a] = _gf_pow(a, 254)
ALPHA = 3
ALPHA_POW = [1] * 255  # ALPHA_POW[j] = a^(j mod 255) under 0x11B
for j in range(1, 255):
    ALPHA_POW[j] = _gf_mul(ALPHA_POW[j - 1], ALPHA)

# ---------------------------------------------------------------- PNG
def png_planes(path):
    """Minimal PNG reader: 8-bit, non-interlaced, color types 0/2/3."""
    d = Path(path).read_bytes()
    assert d[:8] == b"\x89PNG\r\n\x1a\n"
    pos = 8
    plte = None
    idat = b""
    while pos < len(d):
        ln, typ = struct.unpack(">I4s", d[pos:pos + 8])
        body = d[pos + 8:pos + 8 + ln]
        if typ == b"IHDR":
            w, h, bd, ct, cm, fm, il = struct.unpack(">IIBBBBB", body)
        elif typ == b"PLTE":
            plte = body
        elif typ == b"IDAT":
            idat += body
        elif typ == b"IEND":
            break
        pos += 12 + ln
    assert bd == 8 and il == 0, f"unsupported PNG: depth={bd} interlace={il}"
    raw = zlib.decompress(idat)
    nch = {0: 1, 2: 3, 3: 1}[ct]
    stride = w * nch
    out = bytearray()
    prev = bytearray(stride)
    p = 0
    for _ in range(h):
        f = raw[p]; p += 1
        line = bytearray(raw[p:p + stride]); p += stride
        if f == 1:
            for i in range(nch, stride):
                line[i] = (line[i] + line[i - nch]) & 0xFF
        elif f == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif f == 3:
            for i in range(stride):
                a = line[i - nch] if i >= nch else 0
                line[i] = (line[i] + ((a + prev[i]) >> 1)) & 0xFF
        elif f == 4:
            for i in range(stride):
                a = line[i - nch] if i >= nch else 0
                b = prev[i]
                c = prev[i - nch] if i >= nch else 0
                pa = abs(b - c); pb = abs(a - c); pc = abs(a + b - 2 * c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 0xFF
        out += line
        prev = line
    if ct == 0:
        return w, h, [bytes(out)], {"color_type": ct}
    if ct == 3:
        return w, h, [bytes(out)], {"color_type": ct, "palette_index_plane": True}
    return w, h, [bytes(out[k::3]) for k in range(3)], {"color_type": ct}

# ------------------------------------------------------- fixture builders
def _separable(W, H, T, u, w):
    """v[i][j] = u[i%T] ^ w[j%S], row-major gray."""
    return bytes(u[i % T] ^ w[j % len(w)] for i in range(H) for j in range(W))

def _tileimage(W, H, T, c0, dE, dS, sv, sh, corrupt):
    """f02-class: constant tiles + constant seam columns/rows; horizontal
    seam ROW wins at intersections (population §3)."""
    tiles_r, tiles_c = H // T, W // T
    v0, dvs, dvr = sv
    h0, dhs, dhr = sh
    cm = [[(c0 + dE * s + dS * r) % 256 for s in range(tiles_c)] for r in range(tiles_r)]
    out = bytearray(W * H)
    for i in range(H):
        r = i // T
        for j in range(W):
            s = j // T
            if i % T == T - 1 and r < tiles_r - 1:
                out[i * W + j] = (h0 + dhs * s + dhr * r) % 256
            elif j % T == T - 1 and s < tiles_c - 1:
                out[i * W + j] = (v0 + dvs * s + dvr * r) % 256
            else:
                out[i * W + j] = cm[min(r, tiles_r - 1)][min(s, tiles_c - 1)]
    for (i, j), v in corrupt:
        out[i * W + j] = v
    return bytes(out)

def _windowed(W, H, win, fbase, fphase):
    out = bytearray(W * H)
    for i in range(H):
        wi = i // win
        for j in range(W):
            out[i * W + j] = (fbase(i, j) + fphase(wi, j // win)) % 256
    return bytes(out)

def _cluster(W, H, seedrow, seedcol, c):
    """Cross-ratio exchange grid with the declared zero-fallback rule."""
    q = [[0] * W for _ in range(H)]
    for j in range(W):
        q[0][j] = seedrow[j]
    for i in range(1, H):
        q[i][0] = seedcol[i - 1]
    fb = 0
    for i in range(1, H):
        for j in range(1, W):
            y, z, wq = q[i - 1][j], q[i][j - 1], q[i - 1][j - 1]
            num = MUL[y][z] ^ c
            if wq == 0:
                q[i][j] = num; fb += 1
            else:
                q[i][j] = MUL[num][INV[wq]]
    return bytes(v for row in q for v in row), fb

def _operator_blocks(W, H, B, consts, g):
    """Block grid: partial edge blocks allowed (ceil row/col counts; const
    index row-major) — materialization convention disclosed in the record."""
    out = bytearray(W * H)
    Kb = W // B
    Rb = -(-H // B)
    for i in range(H):
        u = i % B
        for j in range(W):
            out[i * W + j] = (consts[(i // B) * Kb + (j // B)] + g(u, j % B)) % 256
    return bytes(out), consts

RF_PATHS = ["testdata/solid_256x256.png", "testdata/gradient_320x240.png",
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

SYNTH_SPECS = {  # fid -> (W, H)
    "f01": (192, 192), "f02": (192, 192), "f03": (100, 100), "f04": (192, 192),
    "f05": (192, 192), "f06": (48, 48), "f07": (176, 144), "f08": (160, 160),
    "f09": (112, 128), "f10": (160, 160), "f11": (160, 120), "f12": (56, 40),
    "f13": (192, 192), "f14": (192, 192), "f15": (100, 100), "f16": (192, 192),
    "f17": (192, 192), "f18": (48, 48), "f19": (128, 128), "f20": (128, 128),
    "f21": (128, 128), "f24": (160, 120), "f25": (128, 128), "f26": (128, 128),
    "f43": (144, 160), "f44": (192, 192), "f45": (96, 120), "f46": (176, 176),
    "f47": (144, 144), "f48": (40, 56), "f22": (192, 192), "f23": (48, 48),
}

def build(fid):
    """Frozen per docs/mnf-dp1-population.md §3–§7. Returns (bytes, notes)."""
    W, H = SYNTH_SPECS[fid]
    if fid == "f01":
        u = KS(seed("PM01")).distinct(8)
        wv = KS(seed("PM02")).distinct(12)
        buf = _separable(W, H, 8, u, wv)
        ks = KS(seed("PM03"))
        pos = ks.kpos(24, W, H)
        pl = ks.distinct(0) if False else [ks.byte() for _ in range(24)]
        for (i, j), v in zip(pos, pl):
            buf = buf[:i * W + j] + bytes([v]) + buf[i * W + j + 1:]
        return bytes(buf), []
    if fid == "f07":
        u = KS(seed("CGM1")).distinct(12)
        wv = KS(seed("CGM2")).distinct(10)
        buf = _separable(W, H, 12, u, wv)
        ks = KS(seed("CGM3"))
        pos = ks.kpos(28, W, H)
        pl = [ks.byte() for _ in range(28)]
        b = bytearray(buf)
        for (i, j), v in zip(pos, pl):
            b[i * W + j] = v
        return bytes(b), []
    if fid == "f43":
        u = KS(seed("CQM1")).distinct(6)
        wv = KS(seed("CQM2")).distinct(16)
        buf = _separable(W, H, 6, u, wv)
        ks = KS(seed("CQM3"))
        pos = ks.kpos(20, W, H)
        pl = [ks.byte() for _ in range(20)]
        b = bytearray(buf)
        for (i, j), v in zip(pos, pl):
            b[i * W + j] = v
        return bytes(b), []
    if fid in ("f02", "f08", "f14", "f44"):
        spec = {"f02": (24, 0x3C, 7, 13, (61, 17, 3), (97, 5, 9), "PS03", 4),
                "f08": (20, 0x11, 5, 9, (101, 13, 7), (43, 3, 11), "CGS3", 6),
                "f14": (24, 0x3C, 7, 13, (61, 17, 3), (97, 5, 9), "PTS3", 12),
                "f44": (32, 0x2A, 11, 3, (200, 7, 5), (77, 13, 2), "CQS3", 8)}[fid]
        T, c0, dE, dS, sv, sh, ssym, nc = spec
        ks = KS(seed(ssym))
        pos = ks.kpos(nc, W, H)
        pl = [ks.byte() for _ in range(nc)]
        return _tileimage(W, H, T, c0, dE, dS, sv, sh, list(zip(pos, pl))), []
    if fid in ("f03", "f09", "f45"):
        spec = {"f03": (3, 5, 2, 4, 4, 11, 5), "f09": (7, 2, 9, 8, 2, 3, 130),
                "f45": (2, 9, 21, 8, 4, 3, 130)}[fid]
        a, b, c, m, k, g, b2 = spec
        Rp = bytearray(W * H); Gp = bytearray(W * H); Bp = bytearray(W * H)
        for i in range(H):
            for j in range(W):
                R = (a * i + b * j + c + k * ((i * j) % m)) % 256
                t = i * W + j
                Rp[t] = R
                Gp[t] = (R + g) % 256
                Bp[t] = (R + b2) % 256
        return bytes(Rp) + bytes(Gp) + bytes(Bp), []
    if fid in ("f04", "f10", "f46"):
        spec = {"f04": (48,), "f10": (40,), "f46": (44,)}[fid]
        win = spec[0]
        if fid == "f04":
            def base(i, j):
                return (5 * (i % 6) + 11 * (j % 10) + 3 * ((i * j) % 4) * (1 if i % 2 == 0 else 2)) % 256
            ph = lambda wi, wj: (11 * wi + 13 * wj) % 256
        elif fid == "f10":
            def base(i, j):
                d = (1, 2, 4)[i % 3]
                return (7 * (i % 5) + 3 * (j % 12) + 9 * ((i * j) % 3) * d) % 256
            ph = lambda wi, wj: (5 * wi + 9 * wj) % 256
        else:  # f46
            def base(i, j):
                e = 1 if i % 2 == 0 else 3
                return (3 * (i % 9) + 13 * (j % 7) + 5 * ((i * j) % 6) * e) % 256
            ph = lambda wi, wj: (17 * wi + 3 * wj) % 256
        return _windowed(W, H, win, base, ph), []
    if fid in ("f05", "f11", "f17", "f47"):
        spec = {"f05": (16, "PE01", 32, 192, "quad"),
                "f11": (16, "CGE1", 48, 160, "mix"), "f17": (16, "PE01", 32, 192, "quad"),
                "f47": (8, "CQE1", 16, 224, "sq")}[fid]
        B, ssym, cbase, crange, gkind = spec
        ks = KS(seed(ssym))
        n = (-(-H // B)) * (W // B)
        consts = [cbase + ks.byte() % crange for _ in range(n)]
        if gkind == "quad":
            g = lambda u, v: (3 * u * u + u * v + v * v) % 256
        elif gkind == "mix":
            g = lambda u, v: (u * v + 2 * u + 3 * v) % 256
        else:
            g = lambda u, v: (u * u + 5 * v * v) % 256
        if fid == "f17":
            ksk = KS(seed("PTE1"))
            pos = ksk.kpos(6, W, H)
            gset = {(i // B) * (W // B) + (j // B) for (i, j) in pos}
            g2 = lambda u, v: (3 * u + v + 1) % 256
            out = bytearray(W * H)
            for i in range(H):
                for j in range(W):
                    idx = (i // B) * (W // B) + (j // B)
                    gg = g2(i % B, j % B) if idx in gset else g(i % B, j % B)
                    out[i * W + j] = (consts[idx] + gg) % 256
            return bytes(out), ["g2_blocks=%s" % sorted(gset)]
        bufb, _c = _operator_blocks(W, H, B, consts, g)
        return bufb, []
    if fid in ("f06", "f12", "f18", "f48"):
        base = {"f06": "f06", "f12": "f12", "f48": "f48", "f18": "f06"}[fid]
        if fid == "f06":
            row = [ALPHA_POW[j % 255] for j in range(48)]
            col = [ALPHA_POW[(5 * i + 1) % 255] for i in range(1, 48)]
            flat, fb = _cluster(48, 48, row, col, 1)
            return flat, ["zero_fallback_positions=%d" % fb]
        if fid == "f12":
            row = [ALPHA_POW[(2 * j + 3) % 255] for j in range(56)]
            col = [ALPHA_POW[(4 * i + 2) % 255] for i in range(1, 40)]
            flat, fb = _cluster(56, 40, row, col, 1)
            return flat, ["zero_fallback_positions=%d" % fb]
        if fid == "f48":
            row = [ALPHA_POW[j % 255] for j in range(40)]
            col = [ALPHA_POW[(3 * i) % 255] for i in range(1, 56)]
            flat, fb = _cluster(40, 56, row, col, 0)
            return flat, ["zero_fallback_positions=%d" % fb]
        # f18: f06 with 12 interior corruptions
        flat, fb = _cluster(48, 48, [ALPHA_POW[j % 255] for j in range(48)],
                            [ALPHA_POW[(5 * i + 1) % 255] for i in range(1, 48)], 1)
        ks = KS(seed("PTC1"))
        pos = ks.kpos(12, W, H)
        pl = [ks.byte() for _ in range(12)]
        b = bytearray(flat)
        for t, (i, j) in enumerate(pos):
            b[i * W + j] = pl[t]
        return bytes(b), [f"base_zero_fallback={fb}"]
    if fid == "f13":
        u = KS(seed("PM01")).distinct(8)
        wv = KS(seed("PM02")).distinct(12)
        buf = _separable(W, H, 8, u, wv)
        ks = KS(seed("PTM1"))
        pos = ks.kpos(56, W, H)
        pl = [ks.byte() for _ in range(56)]
        b = bytearray(buf)
        for (i, j), v in zip(pos, pl):
            b[i * W + j] = v
        return bytes(b), []
    if fid == "f15":
        flat, _ = build("f03")
        ks = KS(seed("PTA1"))
        pos = ks.kpos(16, W, H)
        pl = [ks.byte() for _ in range(48)]
        b = bytearray(flat)
        WH = W * H
        for t, (i, j) in enumerate(pos):
            tidx = i * W + j
            b[tidx] = pl[3 * t]              # R plane
            b[WH + tidx] = pl[3 * t + 1]     # G plane
            b[2 * WH + tidx] = pl[3 * t + 2] # B plane
        return bytes(b), []
    if fid == "f16":
        flat, _ = build("f04")
        ks = KS(seed("PTR1"))
        pos = ks.kpos(40, W, H)
        b = bytearray(flat)
        for (i, j) in pos:
            sgn = 1 if ks.byte() % 2 == 0 else -1
            d = 1 + ks.byte() % 3
            b[i * W + j] = (b[i * W + j] + sgn * d) % 256
        return bytes(b), []
    if fid == "f19":
        ks = KS(12345)
        return bytes(ks.byte() for _ in range(W * H)), []
    if fid == "f20":
        ks = KS(987654321)
        return bytes(ks.byte() for _ in range(W * H)), []
    if fid == "f21":
        x = 0x9E3779B97F4A7C15
        M = (1 << 64) - 1
        out = bytearray()
        for _ in range(W * H):
            x ^= (x << 13) & M
            x ^= x >> 7
            x ^= (x << 17) & M
            out.append(x & 0xFF)
        return bytes(out), []
    if fid == "f22":
        flat, _ = build("f04")
        return KS(seed("SHR1")).shuffle(flat), ["multiset of f04, layout destroyed"]
    if fid == "f23":
        flat, _ = build("f06")
        return KS(seed("SHC1")).shuffle(flat), ["multiset of f06, adjacency destroyed"]
    if fid == "f24":
        ks = KS(seed("LZ1"))
        tmpl = bytes(ks.byte() for _ in range(40))
        return bytes(tmpl[(j + 5 * (i % 3)) % 40] for i in range(H) for j in range(W)), []
    if fid == "f25":
        return bytes(255 if bin(i & j).count("1") % 2 else 0
                     for i in range(H) for j in range(W)), []
    if fid == "f26":
        return bytes((3 * i + 5 * j + ((73 * i) ^ (151 * j)) % 4) % 256
                     for i in range(H) for j in range(W)), []
    raise KeyError(fid)

ROLES = {}
for n in range(1, 49):
    fid = "f%02d" % n
    ROLES[fid] = "qual" if n in (25, 26, 41, 42, 43, 44, 45, 46, 47, 48) else "dev"

# ---------------------------------------------------------------- clock
def clock_init():
    if CLOCK.exists():
        return json.loads(CLOCK.read_text())
    c = {"t_start": time.time(), "budget_s": GLOBAL_BUDGET_S, "phases": {}}
    CLOCK.write_text(json.dumps(c))
    return c

def clock_read():
    return json.loads(CLOCK.read_text())

def clock_phase(name, note=""):
    c = clock_read()
    c["phases"].setdefault(name, {"start": time.time()})
    if note:
        c["phases"][name]["note"] = note
    CLOCK.write_text(json.dumps(c))
    return c

def clock_phase_end(name, note=""):
    c = clock_read()
    if name in c["phases"]:
        c["phases"][name]["end"] = time.time()
        c["phases"][name]["wall_s"] = round(c["phases"][name]["end"] - c["phases"][name]["start"], 1)
        if note:
            c["phases"][name]["note"] = note
    CLOCK.write_text(json.dumps(c))

def clock_elapsed():
    return time.time() - clock_read()["t_start"]

def clock_over():
    return clock_elapsed() > GLOBAL_BUDGET_S

# ---------------------------------------------------------------- loader
REPO = Path("/Users/jbilla/projects/blacktech/manifold")

def materialize():
    """Clock starts here (DP1-00). Writes fixtures/ + population.json."""
    t0 = time.time()
    clock_init()
    FIXDIR.mkdir(parents=True, exist_ok=True)
    RAW.mkdir(parents=True, exist_ok=True)
    entries = []
    for fid in ["f%02d" % n for n in range(1, 49)]:
        if fid in RF_IDS:
            idx = RF_IDS.index(fid)
            w, h, planes, meta = png_planes(REPO / RF_PATHS[idx])
            buf = b"".join(planes)
            ch = len(planes)
            notes = ["png:" + ";".join("%s=%s" % kv for kv in meta.items()), "source=" + RF_PATHS[idx]]
        else:
            buf, notes = build(fid)
            w, h = SYNTH_SPECS[fid][0], SYNTH_SPECS[fid][1]
            ch = max(1, len(buf) // (w * h))
        (FIXDIR / f"{fid}.bin").write_bytes(buf)
        entries.append({"id": fid, "role": ROLES[fid], "w": w, "h": h,
                        "channels": ch, "bytes": len(buf),
                        "sha256": hashlib.sha256(buf).hexdigest(),
                        "materialization_notes": notes})
    pop = {"program": "MNF-DP1", "frozen": "2026-12-20",
           "source": "docs/mnf-dp1-population.md (frozen at the pre-registration commit)",
           "rule": "sha256 of materialized raw planes; never edited after measurement begins",
           "note": "raw planes row-major; RGB fixtures store R,G,B planes concatenated",
           "seed_table": seed_table(), "gf256_poly": "0x11B", "alpha": ALPHA,
           "clock_started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
           "fixtures": entries}
    POPJSON.write_text(json.dumps(pop, indent=1))
    clock_phase_end("materialize", note="materialized %d fixtures in %.1fs" % (len(entries), time.time() - t0))
    return entries

_META = None
def pop_index():
    global _META
    if _META is None:
        _META = {e["id"]: e for e in json.loads(POPJSON.read_text())["fixtures"]}
    return _META

def load(fid):
    """Byte-only discovery interface: dims + planes. No class/params exposed."""
    e = pop_index()[fid]
    buf = (FIXDIR / f"{fid}.bin").read_bytes()
    W, H, ch = e["w"], e["h"], e["channels"]
    planes = [buf[k * W * H:(k + 1) * W * H] for k in range(ch)]
    return {"id": fid, "role": e["role"], "w": W, "h": H, "channels": ch,
            "raw": buf, "planes": planes}

# ---------------------------------------------------------------- meter
def varint(n):
    out = bytearray()
    while True:
        b = n & 0x7F
        n >>= 7
        if n:
            out.append(b | 0x80)
        else:
            out.append(b); break
    return bytes(out)

def wire(desc, indep=b"", exc=b""):
    zd = zlib.compress(bytes(desc), 9)
    zi = zlib.compress(bytes(indep), 9)
    ze = zlib.compress(bytes(exc), 9)
    L = 32 + len(zd) + len(zi) + len(ze)
    return {"L_total": L, "L_desc": len(zd), "L_indep": len(zi), "L_exc": len(ze),
            "sections_ok": (L == 32 + len(zd) + len(zi) + len(ze)),
            "payload": zd + zi + ze,
            "section_bytes": (len(zd), len(zi), len(ze))}

def unwire(payload, sec):
    """Split a wire payload back into decompressed (desc, indep, exc)."""
    zd, zi, ze = sec
    return (zlib.decompress(payload[:zd]),
            zlib.decompress(payload[zd:zd + zi]),
            zlib.decompress(payload[zd + zi:zd + zi + ze]))

def sha(b):
    return hashlib.sha256(b).hexdigest()

def rss_mb():
    import resource
    return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1048576.0  # macOS: bytes

def ev_base(lane, rung, fid):
    return {"program": "MNF-DP1", "lane": lane, "rung": rung, "fixture": fid,
            "status": "ok", "level": None, "exact": False, "L_total": None,
            "wall_s": None, "rss_mb": None, "search_count": None, "notes": []}

def ev_finish(ev, t0):
    ev["wall_s"] = round(time.time() - t0, 3)
    ev["rss_mb"] = round(rss_mb(), 1)
    if "payload" in ev:
        del ev["payload"]
    return ev

def write_ev(ev):
    RAW.mkdir(parents=True, exist_ok=True)
    p = RAW / ("%s_%s_%s.json" % (ev["lane"], ev["rung"], ev["fixture"]))
    p.write_text(json.dumps(ev, indent=1, sort_keys=True))
    return p
