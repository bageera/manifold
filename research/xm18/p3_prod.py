import subprocess, json, time, re, hashlib, pathlib, statistics, os
BIN = "/Users/jonbethea/projects/blacktech/manifold/target/release/manifold"
ROOT = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold")

def enc(pth, out, cand):
    env = dict(os.environ)
    env["MNF17_P1D6_STATS"] = "1"
    if cand:
        env["MNF18_P3_ORDER"] = "1"
    else:
        env.pop("MNF18_P3_ORDER", None)
    t = time.perf_counter()
    r = subprocess.run(["/usr/bin/time", "-l", BIN, "encode", str(pth), "-o", out], capture_output=True, text=True, timeout=580, env=env)
    wall = time.perf_counter() - t
    txt = (r.stderr or "") + (r.stdout or "")
    rss = re.search(r"(\d+)\s+maximum resident set size", txt)
    d6 = re.search(r"dominated=(\d+) completed=(\d+) dom_symbols=(\d+)", txt)
    return dict(wall=wall, rss=int(rss.group(1))/(1024*1024) if rss else None, dom=d6.group(1) if d6 else None, comp=d6.group(2) if d6 else None, dsym=d6.group(3) if d6 else None, digest=hashlib.sha256(pathlib.Path(out).read_bytes()).hexdigest())

fixtures = []
for name in ("gradient_320x240.png", "noise_256x256.png", "repeat_256x256.png", "screenshot_640x400.png", "solid_256x256.png"):
    fixtures.append(("synth", ROOT / "testdata" / name))
for sub in ("photos", "heldout", "heldout-photos"):
    fixtures += [(sub, p) for p in sorted((ROOT / "testdata" / sub).glob("*.png"))]
fixtures += [("refs", p) for p in sorted((ROOT / "research/xm0/fixtures").glob("*.png"))]
fixtures += [("large", pathlib.Path("/tmp/synth_2048_lcg.png")), ("large", pathlib.Path("/tmp/synth_4096_lcg.png"))]

out_rows, allmatch, allrepeat = [], True, True
for cls, pth in fixtures:
    name = pth.stem
    rb, rc_ = [], []
    for rep in range(3):
        rb.append(enc(pth, f"/tmp/m18-{name}-b{rep}.mnf", False))
        rc_.append(enc(pth, f"/tmp/m18-{name}-c{rep}.mnf", True))
    db = {r["digest"] for r in rb}
    dc = {r["digest"] for r in rc_}
    if not (len(db) == 1 and len(dc) == 1 and db == dc):
        allmatch = False
        allrepeat = False
    m = (rb[-1], rc_[-1])
    out_rows.append(dict(fixture=name, cls=cls,
                         wall_b=round(statistics.median([r["wall"] for r in rb]), 3),
                         wall_c=round(statistics.median([r["wall"] for r in rc_]), 3),
                         rss_b=round(statistics.median([r["rss"] for r in rb]), 1),
                         rss_c=round(statistics.median([r["rss"] for r in rc_]), 1),
                         dom_b=m[0]["dom"], comp_b=m[0]["comp"], dsym_b=m[0]["dsym"],
                         dom_c=m[1]["dom"], comp_c=m[1]["comp"], dsym_c=m[1]["dsym"],
                         digest=m[0]["digest"]))
    print("done", name, flush=True)
(ROOT / "research/xm18/p3_prod_results.json").write_text(json.dumps({"g1_digests": allmatch, "g4_repeats": allrepeat, "rows": out_rows}, indent=2))
print("MATCH", allmatch, allrepeat)
tot_b = sum(r["wall_b"] for r in out_rows)
tot_c = sum(r["wall_c"] for r in out_rows)
print(f"TOTAL {tot_b:.1f} -> {tot_c:.1f} s")
for r in out_rows:
    d = (r["wall_c"] / r["wall_b"] - 1) * 100
    print(f"{r['fixture']:32s} {r['wall_b']:7.3f}->{r['wall_c']:7.3f} {d:+6.1f}% RSS {r['rss_b']:6.1f}/{r['rss_c']:6.1f} mix {r['dom_b']}/{r['comp_b']}->{r['dom_c']}/{r['comp_c']}", flush=True)
