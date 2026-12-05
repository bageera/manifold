import subprocess, json, re, hashlib, pathlib, os
BIN = "/Users/jonbethea/projects/blacktech/manifold/target/release/manifold"
ROOT = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold")

def enc8(pth, out, cand):
    env = dict(os.environ)
    env["MNF17_P1D6_STATS"] = "1"
    if cand:
        env["MNF18_P3_ORDER"] = "1"
    else:
        env.pop("MNF18_P3_ORDER", None)
    r = subprocess.run([BIN, "encode", str(pth), "-o", out, "--mnf8=maximum"], capture_output=True, text=True, timeout=580, env=env)
    txt = (r.stderr or "") + (r.stdout or "")
    d6 = re.search(r"dominated=(\d+) completed=(\d+) dom_symbols=(\d+)", txt)
    return dict(dom=int(d6.group(1)) if d6 else None,
                comp=int(d6.group(2)) if d6 else None,
                dsym=int(d6.group(3)) if d6 else None,
                digest=hashlib.sha256(pathlib.Path(out).read_bytes()).hexdigest())

fixtures = [ROOT / "testdata/gradient_320x240.png", ROOT / "testdata/noise_256x256.png",
            ROOT / "testdata/screenshot_640x400.png",
            ROOT / "testdata/heldout/blob_224x160.png", ROOT / "testdata/heldout/plaid_192.png",
            ROOT / "research/xm0/fixtures/coins.png"]
rows = []
for pth in fixtures:
    b = enc8(pth, "/tmp/p3ms-b.mnf", False)
    c = enc8(pth, "/tmp/p3ms-c.mnf", True)
    rows.append(dict(fixture=pth.stem, dom_b=b["dom"], comp_b=b["comp"], dsym_b=b["dsym"],
                     dom_c=c["dom"], comp_c=c["comp"], dsym_c=c["dsym"],
                     digest=b["digest"], digest_c=c["digest"]))
    print("mixstage", pth.stem, (b["dom"], b["comp"], b["dsym"]), "->", (c["dom"], c["comp"], c["dsym"]), flush=True)
(ROOT / "p3_mixstage.json").write_text(json.dumps(rows, indent=2))
print("MIXSTAGE-DONE")
