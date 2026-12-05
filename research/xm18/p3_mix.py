import subprocess, json, time, re, hashlib, pathlib, statistics, os
BIN = "/Users/jonbethea/projects/blacktech/manifold/target/release/manifold"
ROOT = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold")
HERE = ROOT / "research/xm18"

def enc_mnf8(pth, out, cand):
    env = dict(os.environ)
    env["MNF17_P1D6_STATS"] = "1"
    if cand:
        env["MNF18_P3_ORDER"] = "1"
    t = time.perf_counter()
    r = subprocess.run(["/usr/bin/time", "-l", BIN, "encode", str(pth), "-o", out, "--mnf8=maximum"], capture_output=True, text=True, timeout=600, env=env)
    wall = time.perf_counter() - t
    txt = (r.stderr or "") + (r.stdout or "")
    rss = re.search(r"(\d+)\s+maximum resident set size", txt)
    rss = int(rss.group(1)) / (1024*1024) if rss else None
    d6 = re.search(r"dominated=(\d+) completed=(\d+) dom_symbols=(\d+)", txt)
    dom, comp, dsym = (int(d6.group(i)) for i in (1, 2, 3)) if d6 else (None,)*3
    return dict(rc=r.returncode, wall=wall, rss=rss, dom=dom, comp=comp, dsym=dsym, digest=hashlib.sha256(pathlib.Path(out).read_bytes()).hexdigest())

fixtures = []
for name in ("gradient_320x240.png", "noise_256x256.png", "repeat_256x256.png", "screenshot_640x400.png", "solid_256x256.png"):
    fixtures.append(("synth", ROOT / "testdata" / name))
for sub in ("photos", "heldout", "heldout-photos"):
    for p in sorted((ROOT / "testdata" / sub).glob("*.png")):
        fixtures.append((sub, p))
for p in sorted((ROOT / "research/xm0/fixtures").glob("*.png")):
    fixtures.append(("refs", p))
for n in ("synth_2048_lcg", "synth_4096_lcg"):
    fixtures.append(("large", pathlib.Path(f"/tmp/{n}.png")))

rows = []
allmatch = True
for cls, pth in fixtures:
    name = pth.stem
    rb, rc_ = [], []
    last = None
    for rep in range(3):
        b = enc_mnf8(pth, f"/tmp/p3m-{name}-b{rep}.mnf", False)
        c = enc_mnf8(pth, f"/tmp/p3m-{name}-c{rep}.mnf", True)
        if b["digest"] != c["digest"]:
            allmatch = False
        rb.append(b); rc_.append(c)
        last = (b, c)
    rows.append({"fixture": name, "class": cls, "digest": last[0]["digest"],
                 "wall_base_med": round(statistics.median([r["wall"] for r in rb]), 3),
                 "wall_cand_med": round(statistics.median([r["wall"] for r in rc_]), 3),
                 "rss_base_med": round(statistics.median([r["rss"] for r in rb]), 1),
                 "rss_cand_med": round(statistics.median([r["rss"] for r in rc_]), 1),
                 "dom_b": rb[2]["dom"], "comp_b": rb[2]["comp"], "dsym_b": rb[2]["dsym"],
                 "dom_c": rc_[2]["dom"], "comp_c": rc_[2]["comp"], "dsym_c": rc_[2]["dsym"]})
    print("done", name, flush=True)
HERE.joinpath("p3_mix_results.json").write_text(json.dumps({"g1_all_digests_identical": allmatch, "rows": rows}, indent=2))
print("MATCH:", allmatch)
for r in rows:
    d = (r["wall_cand_med"] / r["wall_base_med"] - 1) * 100
    print(f"{r['fixture']:32s} {r['wall_base_med']:7.3f} {r['wall_cand_med']:7.3f} {d:+6.1f}% RSS {r['rss_base_med']:6.1f}/{r['rss_cand_med']:6.1f} mix dom/completed {r['dom_b']}/{r['comp_b']} -> {r['dom_c']}/{r['comp_c']}", flush=True)
