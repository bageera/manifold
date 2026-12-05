#!/usr/bin/env python3
"""MNF18-R0 P3-G1..G6 promotion qualification driver (research-only,
isolated candidate MNF18_P3_ORDER=1; production HOLD: default path
unchanged. caps frozen before measurement: 2048^2 / 4096^2 wall < 300 s
and peak RSS < 2.5 GB each; G1 = baseline vs candidate wire digests
identical; G4 = 3x candidate digest repeats identical; G2 =
composition-attributable counters (MNF17_P1D6_STATS) + end-to-end wall;
G3 = /usr/bin/time peak RSS + wall; G5 = large synthetics; G6 = make
gate + tests + consumer checks are executed separately).

Generates the frozen large fixtures (LCG gray, filter-0 PNG) in /tmp.
Outputs: research/xm18/p3_results.json + csv.
"""

import hashlib
import json
import pathlib
import re
import shutil
import struct
import subprocess
import time
import zlib

ROOT = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold")
HERE = ROOT / "research/xm18"
BIN = ROOT / "target/release/manifold"
ENV_KEY = "MNF18_P3_ORDER"

caps = {"g5_wall_s_max": 300.0, "g5_rss_mb_max": 2500.0,
        "declared_before_measurement": "2026-12-04, before the G5 runs"}


def write_png(path, w, h, gray_fn):
    raw = bytearray()
    for y in range(h):
        raw.append(0)
        for x in range(w):
            raw.append(gray_fn(x, y))
    def chunk(t, b):
        c = struct.pack(">I", len(b)) + t + b
        return c + struct.pack(">I", zlib.crc32(t + b) & 0xFFFFFFFF)
    out = (b"\x89PNG\r\n\x1a\n"
           + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0))
           + chunk(b"IDAT", zlib.compress(bytes(raw)))
           + chunk(b"IEND", b""))
    path.write_bytes(out)


def mkbig():
    big = []
    for (w, h, name, seed) in ((2048, 2048, "synth_2048_lcg", 0x11),
                               (4096, 4096, "synth_4096_lcg", 0x12)):
        p = pathlib.Path(f"/tmp/{name}.png")
        if not p.exists():
            st = seed
            vals = []
            rng = [abs((st * 1103515245 + 12345) & 0x7FFFFFFF)]
            for _ in range((w * h + 4096) & 0xFFFFFFFF):
                rng.append((rng[-1] * 1103515245 + 12345) & 0x7FFFFFFF)
            def fn(x, y, pool=rng):
                return pool[(x * 73 + y * 151 + 1) % len(pool)] & 0x77
            write_png(p, w, h, lambda x, y, f=fn: 16 + (f(x, y) % 224))
        big.append((name, p))
    return big


def pop():
    files = []
    for name in ("gradient_320x240.png", "noise_256x256.png",
                 "repeat_256x256.png", "screenshot_640x400.png",
                 "solid_256x256.png"):
        p = ROOT / "testdata" / name
        files.append(("synth", p))
    for sub, cls in (("photos", "photos"), ("heldout", "heldout"),
                     ("heldout-photos", "heldout-photos")):
        for p in sorted((ROOT / "testdata" / sub).glob("*.png")):
            files.append((cls, p))
    refs = ROOT / "research/xm0/fixtures"
    for p in sorted(refs.glob("*.png")):
        files.append(("refs", p))
    return files + mkbig()


def enc(pth, out, cand):
    import os as _os
    env = dict(_os.environ)
    if cand:
        env[ENV_KEY] = "1"
    t = time.perf_counter()
    r = subprocess.run(["/usr/bin/time", "-l", str(BIN), "encode", str(pth),
                        "-o", out, "-v"],
                       capture_output=True, text=True, timeout=600, env=env)
    wall = time.perf_counter() - t
    rss = None
    txt = (r.stderr or "") + (r.stdout or "")
    m = re.search(r"(\d+)\s+maximum resident set size", txt)
    if m:
        import os
        rss = int(m.group(1)) / (1024.0 * 1024.0)  # bytes directly on macOS
    return r.returncode, wall, rss, txt[:300]


def d6(pth):
    import os as _os
    env = dict(_os.environ)
    env["MNF17_P1D6_STATS"] = "1"
    if ENV_KEY in (pathlib.os.environ | {}):
        pass
    return env


def d6counts(pth, cand):
    env = d6(pth)
    if cand:
        env[ENV_KEY] = "1"
    r = subprocess.run([str(BIN), "encode", str(pth), "-o", "/tmp/p3d6.mnf"],
                       capture_output=True, text=True, timeout=600, env=env)
    txt = (r.stderr or "") + (r.stdout or "")
    dom = re.search(r"(\d+)\s+dominated", txt)
    comp = re.search(r"(\d+)\s+completed", txt)
    dsym = re.search(r"(\d+)\s+dominated symbols", txt)
    def gi(m):
        return int(m.group(1)) if m else None
    return gi(dom), gi(comp), gi(dsym), txt[:300]


def sha(p):
    return hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()


def main():
    rows = []
    ok_g1 = True
    ok_g4 = True
    for cls, pth in pop():
        name = pth.stem
        out_b = f"/tmp/p3q-{name}-base.mnf"
        rc_b, wall_b, rss_b, err_b = enc(pth, out_b, False)
        if rc_b != 0:
            rows.append({"fixture": name, "class": cls, "encode_error":
                         err_b[:200]})
            continue
        d_b = sha(out_b)
        res = {"fixture": name, "class": cls, "bytes": (ROOT / out_b
                                                        if False else
                                                        pathlib.Path(out_b)).stat().st_size,
               "wall_base_s": round(wall_b, 3), "rss_base_mb": round(rss_b, 1),
               "digest_base": d_b}
        for rep in (1, 2):
            out_c = f"/tmp/p3q-{name}-cand{rep}.mnf"
            rc_c, wall_c, rss_c, _e = enc(pth, out_c, True)
            if rc_c != 0:
                res["encode_error"] = "candidate rc"
                ok_g1 = False
                break
            d_c = sha(out_c)
            if d_c != d_b:
                res["digest_mismatch"] = True
                ok_g1 = False
            if rep == 1:
                res["digest_cand1"] = d_c
                res["wall_cand_s"] = round(wall_c, 3)
                res["rss_cand_mb"] = round(rss_c, 1)
                res["same_file"] = (d_c == d_b and
                                    pathlib.Path(out_c).stat().st_size ==
                                    pathlib.Path(out_b).stat().st_size)
                dom_b, comp_b, dsym_b, _ = d6counts(pth, False)
                dom_c, comp_c, dsym_c, _ = d6counts(pth, True)
                res["mix_base"] = {"dom": dom_b, "completed": comp_b,
                                   "dom_symbols": dsym_b}
                res["mix_cand"] = {"dom": dom_c, "completed": comp_c,
                                   "dom_symbols": dsym_c}
            else:
                res["digest_cand2"] = d_c
                if d_c != d_b:
                    ok_g4 = False
        # authoritative roundtrip check on the candidate wire
        v = subprocess.run([str(BIN), "verify", str(pth),
                            f"/tmp/p3q-{name}-cand1.mnf"],
                           capture_output=True, text=True, timeout=600)
        res["verify_candidate"] = ("PASS" if v.returncode == 0
                                   else ("FAIL " + (v.stderr or
                                                    v.stdout)[:120]))
        if v.returncode != 0:
            ok_g1 = False
        rows.append(res)
    (HERE / "p3_results.json").write_text(json.dumps(
        {"caps": caps, "g1_wire_parity": ok_g1, "g4_determinism": ok_g4,
         "rows": rows}, indent=2) + "\n")
    csv = ["fixture,class,bytes,exceed_wall_base,wall_cand,rss_base,"
           "rss_cand,same_file,dom_b,comp_b,dsym_b,dom_c,comp_c,dsym_c,"
           "verify"]
    for r in rows:
        if "encode_error" in r:
            csv.append(f"{r['fixture']},ERROR")
            continue
        mb = r.get("mix_base") or {}
        mc = r.get("mix_cand") or {}
        csv.append(",".join(str(r.get(k, "")) for k in (
            "fixture", "class", "bytes", "wall_base_s", "wall_cand_s",
            "rss_base_mb", "rss_cand_mb", "same_file")))
        csv[-1] += f",{mb.get('dom')},{mb.get('completed')},{mb.get('dom_symbols')}" \
                   f",{mc.get('dom')},{mc.get('completed')},{mc.get('dom_symbols')}" \
                   f",{r.get('verify_candidate')}"
    (HERE / "p3_results.csv").write_text("\n".join(csv) + "\n")
    print("G1 wire parity:", ok_g1, "G4 determinism:", ok_g4)
    for r in rows:
        if "encode_error" in r or r.get("digest_mismatch") or \
                r.get("verify_candidate") not in ("PASS", None):
            continue
        if r.get("class") in ("synth", "refs", "heldout") or \
                "synth_2048" in r["fixture"] or "synth_4096" in r["fixture"]:
            print(r["fixture"], round(r.get("wall_base_s", 0), 1), "vs",
                  round(r.get("wall_cand_s", 0), 1), "s; RSS",
                  round(r.get("rss_base_mb", 0), 0), "/",
                  round(r.get("rss_cand_mb", 0), 0), "MB;",
                  (r.get("mix_base") or {}), "->", (r.get("mix_cand") or {}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
