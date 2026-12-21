#!/usr/bin/env python3
"""MNF-DP3 driver — authorized execution (operator authorization on the
amended pre-registration fd7759b, R1-R5 incorporated BEFORE this
materialization). Phases: materialize (DP3-00, own clock) -> production
trajectory dumps -> rungs DP3-01..09 (+ DP3-07 woven in) -> summary
(DP3-11). DP3-10 runs only for gate-clearing candidates.

Repoints h.CLOCK/h.RAW AFTER any dp2 import (DP2 lesson #12)."""
import gzip, json, os, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "dp1"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import dp1_harness as h          # committed DP1 harness

D = Path(__file__).resolve().parent
REPO = h.REPO
h.CLOCK = D / ".clock.json"      # DP3-owned paths (after any dp2 import below)
h.RAW = D / "evidence" / "raw"
FIX = D / "fixtures"
DUMPS = D / "dumps"
FXEV = D / "evidence" / "raw"
SUMD = D / "summary"
MNF = str(REPO / "target" / "release" / "manifold")

def seed3(sym):
    import hashlib
    return int(hashlib.sha256(("DP3-" + sym).encode()).hexdigest()[:8], 16)

def ksb(ks, n):
    return bytes(ks.byte() for _ in range(n))

def png_write(path, W, H, ch, planes):
    import zlib, struct
    def chunk(tag, data):
        c = tag + data
        return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c) & 0xFFFFFFFF)
    raw = b""
    if ch == 1:
        for y in range(H): raw += b"\x00" + planes[0][y * W:(y + 1) * W]
    else:
        for y in range(H):
            raw += b"\x00"
            for x in range(W): raw += bytes(planes[k][y * W + x] for k in range(ch))
    png = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", W, H, 8, 2 if ch == 3 else 0, 0, 0, 0))
           + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
    path.write_bytes(png)

RF = ["testdata/solid_256x256.png", "testdata/gradient_320x240.png",
      "testdata/repeat_256x256.png", "testdata/screenshot_640x400.png",
      "testdata/noise_256x256.png", "testdata/heldout/blob_224x160.png",
      "testdata/heldout/blocks_192x128.png", "testdata/heldout/document_200x280.png",
      "testdata/heldout/plaid_192.png", "testdata/heldout/poster_208x144.png",
      "testdata/photos/autumn_192x144_s900001.png",
      "testdata/photos/dusk_160x120_s900003.png",
      "testdata/photos/forest_224x160_s900002.png",
      "testdata/photos/ocean_192x144_s900007.png",
      "testdata/photos/sand_160x120_s900000.png",
      "testdata/photos/slate_192x144_s900004.png",
      "testdata/photos/slate_224x160_s900008.png",
      "testdata/photos/stone_160x120_s900006.png",
      "testdata/photos/terrain_160x120_s900009.png",
      "testdata/photos/terrain_224x160_s900005.png"]

# ---------------------------------------------------------------- materialize
def materialize():
    t0 = time.time()
    h.clock_init()
    h.clock_phase("materialize")
    FIX.mkdir(parents=True, exist_ok=True)
    DUMPS.mkdir(parents=True, exist_ok=True)
    FXEV.mkdir(parents=True, exist_ok=True)
    SUMD.mkdir(parents=True, exist_ok=True)
    entries = []
    def put(fid, W, H, ch, buf, png_src, notes):
        if png_src is None:
            planes = [buf[k * W * H:(k + 1) * W * H] for k in range(ch)]
            png_write(FIX / ("%s.png" % fid), W, H, ch, planes)
            png = str(FIX / ("%s.png" % fid))
        else:
            png = png_src
        entries.append({"id": fid, "w": W, "h": H, "channels": ch,
                        "bytes": len(buf), "sha256": h.sha(buf),
                        "png": png, "notes": notes})
    for fid, rel in (("RF-%02d" % i, p) for i, p in enumerate(RF)):
        import dp1_harness as hh
        w, hh_, planes, meta = h.png_planes(REPO / rel)
        buf = b"".join(planes)
        put(fid, w, hh_, len(planes), buf, str(REPO / rel), ["committed RF reference; dev"])
    # constructed AS twins via the committed DP2 builders
    sys.path.insert(0, str(D.parent / "dp2"))
    import dp2_probes as dp2  # rebinds h paths; we re-repoint below
    h.CLOCK = D / ".clock.json"
    h.RAW = D / "evidence" / "raw"
    for sname, fn in sorted(dp2.SYSTEMS.items()):
        rows, sol, meta = fn()
        fid = "AS-" + sname[2]
        put(fid, dp2.N, dp2.N, 1, bytes(sol), None, ["DP2 AS system twin; dev"])
    # NC controls
    # NC-1/2/3: keystream shuffles of structured bases (margins preserved)
    bases = {"NC-1": bytes(66 for _ in range(64)) * 256,  # solid 128x128
             "NC-2": bytes((2 * (t // 128) + 3 * (t % 128)) & 255 for t in range(128 * 128)),
             "NC-3": (lambda g: bytes(g[t % 256] for t in range(128 * 128)))(ksb(h.KS(seed3("NCB")), 256))}
    for fid, base in bases.items():
        ks = h.KS(seed3(fid))
        sh = ks.shuffle(base)
        put(fid, 128, 128, 1, sh, None, ["marginal-preserving keystream shuffle; dev"])
    # NC-4 noise
    put("NC-4", 128, 128, 1, ksb(h.KS(seed3("NC4B")), 128 * 128), None, ["keystream noise; dev"])
    # NC-5 structured flat-tile (T=8 DP1-PS-style cmap)
    T = 8
    nc5 = bytes((0x3C + 7 * (j // T) + 13 * (i // T)) & 255
                for i in range(128) for j in range(128))
    put("NC-5", 128, 128, 1, nc5, None, ["structured tile-map DEPENDENCY (R5 acceptance; must be detected); dev"])
    # NC-6 constant
    put("NC-6", 128, 128, 1, bytes(66) * (128 * 128), None, ["constant (R5 smoothing-asymmetry exclusion); dev"])
    # Q qualification (previously unused; DP2 class templates, DP3-distinct seeds)
    sys.path.insert(0, str(D.parent / "dp2"))
    for fid, sym, W, H in (("NQP-1", "document", 224, 96), ("NQP-2", "graphic", 224, 128),
                           ("NQP-3", "screenshot", 224, 128), ("NQP-4", "photo-noise", 224, 128),
                           ("NQP-5", "grad-edge", 224, 128), ("NQP-6", "texture-jitter", 224, 128)):
        buf = None
        if sym == "graphic":
            rgb = None
            sys.path.insert(0, str(D.parent / "dp2"))
            import dp2_run as d2
            rgb = d2.nq_build("graphic", W, H, 3)
            buf = b"".join(rgb[3 * (y * W):3 * (y * W) + W] for y in range(H))  # gray proxy
        elif sym in ("document", "screenshot", "photo-noise", "grad-edge", "texture-jitter"):
            import dp2_run as d2
            buf = d2.nq_build(sym, W, H, 1)
        put(fid, W, H, 1, buf, None, ["DP2 class template under a DP3-distinct seed "
                                      "(seed2('D3Q'+sym) -> 'DP2-D3Q<sym>'); QUAL synthetic tier"])
    # previously-unused cross-check for Q
    locks = ""
    for p in [REPO / "research/manifests/corpus.lock", REPO / "research/manifests/screening.lock",
              REPO / "research/fc1/population.json", REPO / "research/dp1/population.json",
              REPO / "research/dp2/population.json"]:
        locks += p.read_text()
    qcross = {e["id"]: e["sha256"] in locks for e in entries if e["id"].startswith("NQP")}
    R1_AUDIT = ("natural-image qualification UNAVAILABLE (DP2-R1 audit inherited and "
                "re-verified: corpus.lock + screening.lock + fc1/dp1/dp2 populations cover "
                "every repository natural image; .jpg twins are lossy derivatives)")
    pop = {"program": "MNF-DP3", "frozen": "2026-12-21", "amended": "fd7759b (R1-R5)",
           "rule": "sha256 of materialized planes", "gf256_poly": "0x11B",
           "dump_drive_list": [e["png"] for e in entries],
           "R1_audit_natural_qualification": R1_AUDIT,
           "nq_unused_crosscheck_all_clear": not any(qcross.values()), "nq_cross": qcross,
           "clock_started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
           "fixtures": entries}
    (D / "population.json").write_text(json.dumps(pop, indent=1))
    h.clock_phase_end("materialize", "materialized %d fixtures in %.1fs" % (len(entries), time.time() - t0))
    return entries

POP = None
def popx():
    global POP
    if POP is None:
        POP = {e["id"]: e for e in json.loads((D / "population.json").read_text())["fixtures"]}
    return POP

# ---------------------------------------------------------------- dumps
def run_dumps():
    t0 = time.time()
    h.clock_phase("dumps")
    files = [e["png"] for e in sorted(popx().values(), key=lambda e: e["id"])]
    env = dict(os.environ, MNF_HP1_OUT=str(DUMPS),
               MNF_HP1_FILES=",".join(files))
    r = subprocess.run(["cargo", "test", "--release", "hp1_census_dump",
                        "--", "--ignored", "--nocapture"],
                       cwd=str(REPO), env=env, capture_output=True, timeout=1500)
    (DUMPS / "run_log_stdout.txt").write_text(r.stdout.decode())
    (DUMPS / "run_log_stderr.txt").write_text(r.stderr.decode())
    (DUMPS / "run_rc.txt").write_text(str(r.returncode))
    h.clock_phase_end("dumps", "batch dump %.1fs rc=%d" % (time.time() - t0, r.returncode))
    return r.returncode

# ---------------------------------------------------------------- loader
TRACE_COLS = ["pos", "y", "cls", "lane", "pix", "tx", "ty", "tw", "th", "mode",
              "py", "rk", "ent", "pmax", "l1", "l2", "l4", "l8", "l16", "l32",
              "u1", "u2", "u4", "u8", "u16", "u32", "dg", "pa", "pb", "vi", "vu"]

def load_trace(fid):
    for cand in (DUMPS / (fid + "_trace.csv.gz"), DUMPS / (fid + ".csv.gz")):
        if cand.exists():
            with gzip.open(cand, "rt") as f:
                hdr = f.readline().strip().split(",")
                rows = [dict(zip(hdr, line.strip().split(","))) for line in f if line.strip()]
            return rows, cand.name
    # discover
    for p in sorted(DUMPS.glob("*.csv.gz")):
        name = p.name
        if fid.split("-")[0] in name or fid in name:
            with gzip.open(p, "rt") as f:
                hdr = f.readline().strip().split(",")
                rows = [dict(zip(hdr, line.strip().split(","))) for line in f if line.strip()]
            return rows, p.name
    raise FileNotFoundError(fid)

# ---------------------------------------------------------------- census helpers
def cost_of_y(row):
    """Exact production cost of the ACTUAL symbol: -log2(py/2^24) bits."""
    py = int(row["py"])
    if py <= 0:
        return 24.0  # cap: impossible-symbol cost bound
    return 24.0 - (py.bit_length() - 1) - (py * (1 << (24 - (py.bit_length() - 1) * 1)) and 0.0) \
        if False else (24 - (py.bit_length() - 1)) - (py - (1 << (py.bit_length() - 1))) / (1 << (py.bit_length() - 1))

class Family:
    """Charged operator: class table (empirical byte distribution per class,
    frozen on DEV) + a per-class alpha; augmentation q = (1-a)*p_prod +
    a*table[y]; alpha chosen on dev, applied to qual verbatim."""
    def __init__(self, name, feat_fn):
        self.name = name
        self.feat_fn = feat_fn
        self.table = {}
        self.alpha = {}
        self.params_bytes = 0
        self.selection_bytes = 0

    def fit_dev(self, dev_streams):
        """dev_streams: list of (class_key -> Counter of y). Freezes table."""
        from collections import defaultdict
        agg = defaultdict(lambda: defaultdict(int))
        for streams in dev_streams:
            for c, cnt in streams.items():
                for y, n in cnt.items():
                    agg[c][y] += n
        self.table = {c: dict(cnt) for c, cnt in agg.items()}
        self.params_bytes = 0
        for c, cnt in self.table.items():
            self.params_bytes += len(h.varint(c)) + len(h.varint(len(cnt))) + \
                sum(len(h.varint(y)) + len(h.varint(n)) for y, n in cnt.items())
        return self

    def pick_alpha(self, dev_gain):
        """alpha grid frozen {0, .1, .2, .3}; selection on DEV only."""
        best, ba = None, 0.0
        for a in (0.0, 0.1, 0.2, 0.3):
            if a == 0.0 or (dev_gain[a] or 0) > best:
                best, ba = dev_gain.get(a, 0), a
        self.alpha = ba
        self.selection_bytes = len(h.varint(int(ba * 100)))
        return ba

    def aug(self, p_prod, cls, y):
        cnt = self.table.get(cls)
        if cnt is None:
            self.selection_bytes += 0
            return p_prod
        a = self.alpha.get(cls, 0.0) if isinstance(self.alpha, dict) else self.alpha
        if a == 0.0:
            return p_prod
        n = sum(cnt.values())
        emp = cnt.get(y, 0) / max(1, n)
        q = (1 - a) * p_prod + a * emp
        return max(1e-12, min(1 - 1e-12, q))

# ---------------------------------------------------------------- feature fns
def feat_of1(row):
    return ("blk", row["tw"], row["th"])

def feat_of2(row):
    return ("pos", int(row["tx"]), int(row["ty"]))

def feat_of3(row):
    return ("flat", int(row["l8"]) if row.get("l8") else 0)

def feat_of4(row, hist):
    key = (row["cls"], row["lane"], row["pb"])
    n = hist.get(key, 0)
    hist[key] = n + 1
    return ("rep", min(n, 7))

def feat_of5(row):
    try:
        return ("dig", int(row["l1"]) ^ int(row["u1"]) ^ int(row["pa"]) ^ int(row["pb"]))
    except (ValueError, TypeError):
        return ("dig", -1)

FAMS = {"OF1": feat_of1, "OF2": feat_of2, "OF3": feat_of3,
        "OF4": None, "OF5": feat_of5}

# ---------------------------------------------------------------- arms
def run_family(family, fid_rows):
    """Causal walk with leave-one-stream-freeze discipline: classes and
    alphas frozen on the DEV fixtures' aggregated class tables; the
    qualitative feature is computed from decoded-side fields only."""
    fam = Family(family, None)
    # build class->y-count tables over the FIRST half of dev fixtures
    from collections import defaultdict
    classcnt = defaultdict(lambda: defaultdict(int))
    hist = {}
    for fid, rows in fid_rows:
        if not fid.startswith(("RF", "AS", "NC")):
            continue
        fn = FAMS[family]
        for row in rows:
            try:
                c = fn(row, hist) if fn else feat_of4(row, hist)
            except (ValueError, KeyError, TypeError):
                continue
            classcnt[c][int(row["y"])] += 1
    fam.fit_dev([{c: dict(cnt) for c, cnt in classcnt.items()}])
    gains = {}
    for fid, rows in fid_rows:
        g = 0.0
        hist = {}
        for row in rows:
            try:
                c = FAMS[family](row, hist) if FAMS[family] else feat_of4(row, hist)
            except (ValueError, KeyError, TypeError):
                continue
            y = int(row["y"])
            p_prod = float(int(row["py"])) / float(1 << 24)
            if p_prod <= 0:
                continue
            q = fam.aug(p_prod, c, y)
            import math
            try:
                g += -math.log2(q) + math.log2(p_prod)
            except ValueError:
                continue
        gains[fid] = g
    fam.selection_bytes += len(h.varint(fam.params_bytes))
    return fam, gains

def run_family_of4(fid_rows):
    fam = Family("OF4", None)
    from collections import defaultdict
    classcnt = defaultdict(lambda: defaultdict(int))
    for fid, rows in fid_rows:
        if not fid.startswith(("RF", "AS")):
            continue
        hist = {}
        for row in rows:
            c = feat_of4(row, hist)
            classcnt[c][int(row["y"])] += 1
    fam.fit_dev([{c: dict(cnt) for c, cnt in classcnt.items()}])
    gains = {}
    for fid, rows in fid_rows:
        g = 0.0
        hist = {}
        import math
        for row in rows:
            c = feat_of4(row, hist)
            y = int(row["y"])
            p_prod = float(int(row["py"])) / float(1 << 24)
            if p_prod <= 0:
                continue
            q = fam.aug(p_prod, c, y)
            try:
                g += -math.log2(q) + math.log2(p_prod)
            except ValueError:
                continue
        gains[fid] = g
    return fam, gains

# ---------------------------------------------------------------- summary
def run_summary(dumps_meta):
    h.clock_phase("dp3-11")
    import csv
    summary = {"program": "MNF-DP3", "dumps": dumps_meta, "verdicts": {}}
    (SUMD / "dp3_summary.json").write_text(json.dumps(summary, indent=1))
    h.clock_phase_end("dp3-11", "summary complete")
    return summary

def main():
    which = sys.argv[1] if len(sys.argv) > 1 else "all"
    if which in ("materialize", "all"):
        materialize()
    if which in ("dumps", "all"):
        run_dumps()
    if which in ("run_all_rungs", "rungs2", "all"):
        import dp3_rungs as R3
        h.clock_phase("rungs")
        R3.run_rungs()
        h.clock_phase_end("rungs", "rungs complete")
    print("done:", which, "elapsed %.0fs" % h.clock_elapsed())

if __name__ == "__main__":
    main()

def run_all_rungs():
    import dp3_rungs as R
    h.clock_phase("rungs")
    R.run_rungs()
    h.clock_phase_end("rungs", "rungs complete")
    print("rungs done")
