#!/usr/bin/env python3
"""MNF18-R1 Production Opportunity Census driver.

Pre-registered: docs/mnf18-r1-protocol.md (2026-12-05). Executes R1-00..R1-08
mechanics; R1-09/R1-10 aggregation + the record live in r1_record.py.
Stdlib only. Resumable: writes partial JSON per stage before moving on.

Formats on the incumbent path: MNF5 (CLI default — 24 B header + zlib
record stream), MNF8 (--mnf8 profiles — 32 B header + opaque backend
payload), MNF9 (generative pick can replace an mnf8 wire).
MNF5 record stream: per tile in raster order [mode u8][literal n bytes |
ref u32 LE | geom u32 LE + transform u8]; tile n = pixel count x 3 from
dims + the 16x16 grid (row-major, partial edges).

Self-check: python3 r1_driver.py --selfcheck
"""

import json
import pathlib
import re
import statistics
import subprocess
import sys
import time
import zlib

ROOT = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold")
BIN = ROOT / "target/release/manifold"
HERE = ROOT / "research/r1"
TMP = pathlib.Path("/tmp/r1")

SMALL_SYNTH = ["gradient_320x240.png", "noise_256x256.png",
               "repeat_256x256.png", "screenshot_640x400.png",
               "solid_256x256.png"]
SWEEP_SIZES = [32, 48, 64, 96, 128, 192, 256]
LARGE = [("synth_2048_lcg", 2048, 0x11), ("synth_4096_lcg", 4096, 0x12)]
MAX_SRC_CAP_PX = 2048 * 2048  # frozen: --mnf8=maximum capped to <=2048^2


def population():
    out = [(ROOT / "testdata" / n, "synth") for n in SMALL_SYNTH]
    for sub in ("photos", "heldout", "heldout-photos"):
        out += [(p, sub) for p in sorted((ROOT / "testdata" / sub).glob("*.png"))]
    out += [(p, "refs") for p in sorted((ROOT / "research/xm0/fixtures").glob("*.png"))]
    for name, dim, seed in LARGE:
        out.append((TMP / f"{name}.png", "large"))
    return out


def write_png(path, w, h, fn):
    import struct
    raw = bytearray()
    for y in range(h):
        raw.append(0)
        for x in range(w):
            raw.append(fn(x, y))
    def chunk(t, b):
        import zlib as _z
        c = struct.pack(">I", len(b)) + t + b
        return c + struct.pack(">I", _z.crc32(t + b) & 0xFFFFFFFF)
    path.write_bytes(b"\x89PNG\r\n\x1a\n"
                     + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0))
                     + chunk(b"IDAT", zlib.compress(bytes(raw)))
                     + chunk(b"IEND", b""))


def ensure_sources():
    TMP.mkdir(exist_ok=True)
    # sweep diagnostics (frozen seeds): gray solid=17, gray gradient 16+223*x/(w-1)
    for name, dim, seed in LARGE:
        p = TMP / f"{name}.png"
        st = [seed, 0]
        def rng_factory():
            def rng():
                st[1] = (st[0] * 1103515245 + 12345) & 0x7FFFFFFF
                st[0] = st[1]
                return st[1]
            return rng
        r = rng_factory()
        w = h = dim
        def fn(x, y, r=r, w=w):
            return 16 + (r() * 0)  # not used; lcg pool below
        # simple deterministic per-pixel lcg keyed from the seed
        pool = [abs((seed * 1103515245 + 12345) & 0x7FFFFFFF)]
        for _ in range(w * h):
            pool.append((pool[-1] * 1103515245 + 12345) & 0x7FFFFFFF)
        def lcg(x, y, pool=pool, w=w):
            return 16 + (pool[(y * w + x) * 73 % len(pool)] % 224)
        write_png(p, w, h, lcg)
    for size in SWEEP_SIZES:
        p = TMP / f"solid_{size}.png"
        write_png(p, size, size, lambda x, y: 17)
        p = TMP / f"gradient_{size}.png"
        write_png(p, size, size, lambda x, y, s=size: 16 + (223 * x) // max(s - 1, 1))


def run(cmd, timeout=580):
    """Canonical wall = the child's own clocks: /usr/bin/time's `real`
    footnote and, for encodes, the CLI ms field. Parent perf_counter is
    kept only as a cross-check (instrument fix after the stage-A wall
    divergence was caught: parse-real was adopted as canonical)."""
    import os
    env = dict(os.environ)
    env["MNF17_P1D6_STATS"] = "1"
    t = time.perf_counter()
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=env)
    parent = time.perf_counter() - t
    txt = (r.stderr or "") + (r.stdout or "")
    rss = re.search(r"(\d+)\s+maximum resident set size", txt)
    real = re.search(r"([\d.]+)\s+real\s", txt)
    enc_ms = re.search(r" (\d+) ms\b", txt)
    d6 = re.search(r"\[d6\] dominated=(\d+) completed=(\d+) "
                   r"dom_symbols=(\d+) mix_symbols=(\d+) dom_streams=(\d+)", txt)
    return dict(rc=r.returncode,
                wall=float(real.group(1)) if real else round(parent, 3),
                enc_ms=int(enc_ms.group(1)) if enc_ms else None,
                parent_wall=round(parent, 3),
                rss=int(rss.group(1)) / (1024 * 1024) if rss else None,
                d6=dict(dominated=int(d6.group(1)), completed=int(d6.group(2)),
                        dom_symbols=int(d6.group(3)), mix_symbols=int(d6.group(4)),
                        dom_streams=int(d6.group(5))) if d6 else None, txt=txt,
                stdout=r.stdout or "")


def enc(pth, out, profile=None, timeout=580):
    cmd = ["/usr/bin/time", "-l", str(BIN), "encode", str(pth), "-o", out]
    if profile:
        cmd.append(f"--mnf8={profile}")
    r = run(cmd, timeout=timeout)
    assert r["rc"] == 0, f"encode rc {r['rc']}: {pth} {r['txt'][-200:]}"
    return r


def dec(wire, png):
    return run(["/usr/bin/time", "-l", str(BIN), "decode", str(wire), "-o", str(png)])


def verify(img, wire):
    return run([str(BIN), "verify", str(img), str(wire)])


HDR = {"MNF5": 24, "MNF6": 28, "MNF7": 28, "MNF8": 32}


def header_fields(wire):
    import struct
    magic = wire[:4].decode("ascii", "replace")
    if magic not in HDR:
        return dict(magic=magic, sections=None)
    v = struct.unpack("<4I", wire[4:20])
    f = dict(magic=magic, width=v[0], height=v[1], tile=v[2], tile_count=v[3],
             payload_len=int.from_bytes(wire[20:24], "little"))
    if magic == "MNF8":
        f["flags"] = int.from_bytes(wire[24:28], "little")
        f["backend"] = int.from_bytes(wire[28:32], "little")
    assert len(wire) == HDR[magic] + f["payload_len"], f"size mismatch {magic}"
    return f


def mnf5_records(raw, width, height):
    per_tile = []
    pos = 0
    for ty in range((height + 15) // 16):
        th = min(16, height - ty * 16)
        for tx in range((width + 15) // 16):
            tw = min(16, width - tx * 16)
            n = tw * th * 3
            mode = raw[pos]
            pos += 1
            if mode == 0:
                body = n
                meta = 0
                kind = "literal"
            elif mode == 1:
                body = n  # residual vs the referenced patch (decoded additively)
                meta = 4
                kind = "exact_ref"
            elif mode == 2:
                body = n
                meta = 5
                kind = "geom_ref"
            else:
                raise AssertionError(f"mode {mode} at tile {len(per_tile)}")
            per_tile.append(dict(mode=kind, mode_bytes=1, meta=meta, body=body))
            pos += meta + body
    assert pos == len(raw), f"record stream {pos} != {len(raw)}"
    return per_tile


def decompose(wire_path, img_path):
    wire = wire_path.read_bytes()
    f = header_fields(wire)
    row = dict(size=len(wire), **{k: f.get(k) for k in
                                  ("magic", "width", "height", "tile_count",
                                   "payload_len", "flags", "backend")})
    row["header"] = HDR.get(f.get("magic"), None)
    row["px"] = f.get("width", 0) * f.get("height", 0)
    row["record_classes"] = None
    if f.get("magic") in ("MNF5", "MNF6", "MNF7"):
        payload = wire[HDR[f["magic"]]:]
        d = zlib.decompressobj()
        raw = d.decompress(payload) + d.flush()
        assert len(d.unused_data) == 0, "zlib tail"
        row["raw_stream"] = len(raw)
        row["container_overhead"] = len(wire) - HDR[f["magic"]] - len(raw)
        if f["magic"] == "MNF5":
            recs = mnf5_records(raw, f["width"], f["height"])
            lit = [r for r in recs if r["mode"] == "literal"]
            refs = [r for r in recs if r["mode"] != "literal"]
            row["record_classes"] = dict(
                tiles=len(recs),
                literal_tiles=len(lit),
                ref_tiles=len(refs),
                literal_body=sum(r["body"] for r in lit),
                residual_body=sum(r["body"] for r in refs),
                mode_bytes=len(recs),
                ref_meta=sum(r["meta"] for r in recs))
    return row


def stage_a():  # R1-01/02/04 decomposition + R1-08 default wall (median of 3)
    rows, walls = [], []
    for p, cls in population():
        name = p.stem
        w_path = TMP / f"{name}.mnf5"
        imgs = []
        for rep in range(3):
            r = enc(p, w_path)
            assert verify(p, w_path)["rc"] == 0, f"verify {name}"
            walls.append(r["wall"])
        row = decompose(w_path, p)
        row.update(fixture=name, cls=cls, wall_default_med=round(statistics.median(walls), 3))
        d3 = []
        for rep in range(3):
            rr = dec(w_path, TMP / f"{name}-dec.png")
            assert rr["rc"] == 0, f"decode {name}"
            d3.append(rr)
        row["wall_decode_med"] = round(statistics.median(r["wall"] for r in d3), 3)
        row["rss_decode_med"] = round(statistics.median(r["rss"] for r in d3), 1)
        rows.append(row)
        print("A", name, row["size"], row["magic"], flush=True)
    (HERE / "r1_sections.json").write_text(json.dumps(rows, indent=2))


def stage_b():  # R1-03 sweep + R1-09 scaling columns
    rows = []
    for s in SWEEP_SIZES:
        for kind in ("solid", "gradient"):
            p = TMP / f"{kind}_{s}.png"
            r = enc(p, TMP / f"{kind}_{s}.mnf5")
            v = verify(p, TMP / f"{kind}_{s}.mnf5")
            row = decompose(TMP / f"{kind}_{s}.mnf5", p)
            row.update(fixture=p.stem, cls="sweep", rc_verify=v["rc"])
            rows.append(row)
            print("B", p.stem, row["size"], flush=True)
    (HERE / "r1_sweep.json").write_text(json.dumps(rows, indent=2))


def stage_c():  # R1-07/R1-08 balanced + maximum walls, RSS, D6 (<=2048^2 only)
    jsonl = HERE / "r1_profiles.jsonl"
    done = set()
    if jsonl.exists():
        done = {json.loads(l)["fixture"] for l in jsonl.read_text().splitlines() if l.strip()}
    out_f = jsonl.open("a")
    rows = []
    for p, cls in population():
        if p.stem in done:
            continue
        row = dict(fixture=p.stem, cls=cls)
        wall_b = {}
        for prof in ("balanced", "maximum"):
            w_path = TMP / f"{p.stem}.{prof}.mnf"
            if prof == "maximum" and p.stem.endswith("4096_lcg"):
                row[prof] = "skipped-frozen-4096-maximum-timeout"
                continue
            ws, rs, d6s = [], [], []
            timeout = 300 if p.stem.endswith(("2048_lcg",)) else 580
            for rep in range(3):
                try:
                    r = enc(p, w_path, profile=prof, timeout=timeout)
                except subprocess.TimeoutExpired:
                    wall_b[prof] = f"exceeded-frozen-{timeout}s-cap"
                    break
                ws.append(r["wall"])
                rs.append(r["rss"])
                d6s.append(r["d6"])
                assert verify(p, w_path)["rc"] == 0, f"verify {p.stem} {prof}"
            if prof in wall_b:
                continue
            wall_b[prof] = dict(wall_med=round(statistics.median(ws), 3),
                                rss_med=round(statistics.median([x or 0 for x in rs]), 1),
                                size=w_path.stat().st_size,
                                d6=d6s[-1])
        row.update(**wall_b)
        out_f.write(json.dumps(row) + "\n")
        out_f.flush()
        rows.append(row)
        print("C", p.stem, flush=True)
    out_f.close()
    merged = {}
    for l in jsonl.read_text().splitlines():
        if l.strip():
            r = json.loads(l)
            merged[r["fixture"]] = r
    (HERE / "r1_profiles.json").write_text(json.dumps(list(merged.values()), indent=2))


def stage_d():  # R1-05 in-crate stage instrument (frozen cohort)
    import os
    cohort = ["testdata/solid_256x256.png", "testdata/gradient_320x240.png",
              "testdata/repeat_256x256.png", "testdata/heldout/plaid_192.png",
              "testdata/screenshot_640x400.png", "testdata/noise_256x256.png"]
    out = HERE / "r1_p1b.csv"
    env = dict(os.environ)
    env["MNF17_P1B_OUT"] = str(out)
    env["MNF17_P1A_FILES"] = ",".join(cohort)
    rust = ('export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.rustup/toolchains/'
            'stable-aarch64-apple-darwin/bin:$PATH"; export RUSTUP_HOME="$HOME/.rustup"')
    r = subprocess.run(["bash", "-lc",
                        f'{rust}; cd {ROOT} && cargo test --release --lib p1b_decomp '
                        f'-- --ignored --nocapture'],
                       env=env, text=True, capture_output=True, timeout=1700)
    print("D rc", r.returncode, (r.stdout or "")[-300:], flush=True)
    assert out.exists(), "p1b csv missing"


def selfcheck():
    f = here_file("r1_sections.json")
    for r in f:
        assert r["header"] + r["payload_len"] == r["size"], r["fixture"]
    print("selfcheck ok:", len(f), "sections")


def here_file(n):
    return json.loads((HERE / n).read_text())


if __name__ == "__main__":
    if "--selfcheck" in sys.argv:
        selfcheck()
        sys.exit(0)
    stages = {"a": stage_a, "b": stage_b, "c": stage_c, "d": stage_d}
    which = sys.argv[1] if len(sys.argv) > 1 else "abcd"
    HERE.mkdir(exist_ok=True)
    if "prep" in which:
        ensure_sources()
    for k in which.replace("prep", ""):
        if k in stages:
            t = time.perf_counter()
            print(f"== stage {k} ==", flush=True)
            stages[k]()
            print(f"== stage {k} done {time.perf_counter()-t:.1f}s ==", flush=True)
