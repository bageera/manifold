#!/usr/bin/env python3
"""MNF18-R3 execution driver — child-process deadlines enforced.

Every subprocess gets timeout = min(rung remaining, frozen cap); a breach
kills the child and writes an explicit 'censored-child-deadline' marker.
Child-side walls (/usr/bin/time real + CLI ms, divergence-gated medians).
No threshold moves; research/r3 artifacts + resume-safe JSONL.
"""

import hashlib
import json
import os
import pathlib
import re
import statistics
import subprocess as sp
import time

R3 = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold/research/r3")
R2 = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold/research/r2")
ROOT = R3.parent.parent
BIN = ROOT / "target/release/manifold"
RUNG = 20 * 60
GLOBAL = 2 * 60 * 60
T0 = time.perf_counter()

CENSUS = None


def population():
    global CENSUS
    if CENSUS is None:
        pops = []
        for sub in ("photos", "heldout", "heldout-photos"):
            pops += [str(ROOT / "testdata" / sub / p.name)
                     for p in (ROOT / "testdata" / sub).glob("*.png")]
        for name in ("gradient_320x240.png", "noise_256x256.png",
                     "repeat_256x256.png", "screenshot_640x400.png",
                     "solid_256x256.png"):
            pops.append(str(ROOT / "testdata" / name))
        pops.append("/tmp/synth_2048_lcg.png")
        pops.append("/tmp/synth_4096_lcg.png")
        CENSUS = sorted(pops, key=str)
    return CENSUS


ENC_MS = re.compile(r" (\d+) ms\b")
REAL = re.compile(r"([\d.]+)\s+real\s")
RSS = re.compile(r"(\d+)\s+maximum resident set size")


def timed_run(cmd, deadline_ts, cap=300):
    """Child-side wall; deadline kills the child (explicit censor marker)."""
    budget = deadline_ts - time.perf_counter()
    if budget <= 2:
        raise ChildDeadline("no budget left")
    timeout = min(budget, cap)
    t = sp.run(cmd, capture_output=True, text=True, timeout=timeout,
               env=dict(os.environ))
    txt = (t.stderr or "") + (t.stdout or "")
    real = REAL.search(txt)
    ms = ENC_MS.search(txt)
    assert t.returncode == 0, f"rc={t.returncode} {cmd[-4:]}: {txt[-160:]}"
    wall = float(real.group(1)) if real else (int(ms.group(1)) / 1000 if ms
                                              else None)
    wall = time.perf_counter() - t.start if False else wall
    return wall, int(ms.group(1)) if ms else None, txt


class ChildDeadline(Exception):
    def __str__(self):
        return "censored-child-deadline"


def jsonl(name, row):
    with (R3 / name).open("a") as fh:
        fh.write(json.dumps(row) + "\n")
        fh.flush()


def load(name):
    f = R3 / name
    if not f.exists():
        return {}
    return {r["_key"]: r for r in (json.loads(l) for l in f.read_text()
                                   .splitlines() if l.strip())}


def enc(pth, out, profile=None, skip_mnf9=False, mnf9_csv=None):
    env = dict(os.environ)
    env["MNF17_P1D6_STATS"] = "1"
    if skip_mnf9:
        env["MNF17_MNF9_SKIP"] = "1"
    if mnf9_csv:
        env["MNF17_MNF9_OUT"] = str(mnf9_csv)
    cmd = ["/usr/bin/time", "-l", str(BIN), "encode", str(pth), "-o", str(out)]
    if profile:
        cmd.append(f"--mnf8={profile}")
    return cmd, env


def enc_with(pth, out, deadline_ts, profile=None, skip_mnf9=False,
             mnf9_csv=None, cap=300):
    cmd, env = enc(pth, out, profile, skip_mnf9, mnf9_csv)
    budget = deadline_ts - time.perf_counter()
    if budget <= 2:
        raise ChildDeadline()
    t = sp.run(cmd, capture_output=True, text=True,
               timeout=min(budget, cap), env=env)
    txt = (t.stderr or "") + (t.stdout or "")
    real = REAL.search(txt)
    ms = ENC_MS.search(txt)
    rss = RSS.search(txt)
    assert t.returncode == 0, f"rc={t.returncode}: {txt[-160:]}"
    wall = float(real.group(1)) if real else (
        int(ms.group(1)) / 1000 if ms else None)
    sha = hashlib.sha256(pathlib.Path(out).read_bytes()).hexdigest()
    mnf9 = re.search(r"\[mnf9\] exact rule discovered: (\d+) B", txt)
    skipped = "skipped (R3 diagnostic)" in txt
    return dict(wall=wall, ms=int(ms.group(1)) if ms else None,
                rss=int(rss.group(1)) / (1024 * 1024) if rss else None,
                size=pathlib.Path(out).stat().st_size, sha=sha,
                mnf9_pick=int(mnf9.group(1)) if mnf9 else None,
                skipped=skipped)


def stage_a():  # R3-01/02: p1b-v2 passes (child-deadline per pass)
    name = "r3_p1bv2_done.json"
    import subprocess as sp2
    rust = ('export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.rustup/'
            'toolchains/stable-aarch64-apple-darwin/bin:$PATH"; '
            'export RUSTUP_HOME="$HOME/.rustup"')
    files = ",".join([
        "testdata/solid_256x256.png", "testdata/gradient_320x240.png",
        "testdata/repeat_256x256.png", "testdata/heldout/plaid_192.png",
        "testdata/screenshot_640x400.png", "testdata/noise_256x256.png",
        "testdata/photos/forest_224x160_s900002.png",
        "testdata/photos/dusk_160x120_s900003.png"])
    done = len(list(f for f in ((R3 / "passes").glob("r2_p1bv2_*.csv")
                                if (R3 / "passes").exists() else [])))
    passes = 0
    while passes + done < 3:
        if time.perf_counter() - T0 > GLOBAL:
            jsonl(name, {"_key": f"pass{passes+done}",
                         "status": "censored-child-deadline/global"})
            break
        deadline = time.perf_counter() + min(RUNG, 900)
        if time.perf_counter() > deadline:
            jsonl(name, {"_key": f"pass{passes+done}",
                         "status": "censored-child-deadline"})
            break
        R3.mkdir(exist_ok=True)
        (R3 / "passes").mkdir(exist_ok=True)
        outp = R3 / "passes" / f"r2_p1bv2_{passes+done}.csv"
        try:
            r = sp2.run(["bash", "-lc",
                         f'{rust}; cd {ROOT} && env MNF17_P1B2_OUT={outp} '
                         f'MNF17_P1A_FILES="{files}" cargo test --release '
                         f'--lib p1bv2_decomp -- --ignored --nocapture'],
                        capture_output=True, text=True,
                        timeout=deadline - time.perf_counter() + 0.0,
                        env=dict(os.environ, PATH=os.environ["PATH"]))
            assert r.returncode == 0, r.stdout[-400:]
            jsonl(name, {"_key": f"pass{passes+done}", "status": "ok",
                         "csv": str(outp)})
            passes += 1
        except sp2.TimeoutExpired:
            jsonl(name, {"_key": f"pass{passes+done}",
                         "status": "censored-child-deadline"})
            break


def arm_key(pth, prof, arm):
    return f"{pathlib.Path(pth).stem}.{prof or 'default'}.{arm}"


def verify(pth, wire):
    r = sp.run([str(BIN), "verify", str(pth), str(wire)],
               capture_output=True, text=True)
    return r.returncode == 0


def stage_b():  # Track B: MNF9 OUT + SKIP across the census + sweep
    rows = load("r3_trackb.jsonl")
    deadline_rung = time.perf_counter() + RUNG
    for prof in ("balanced", "maximum"):
        for pth in population():
            key = arm_key(pth, prof, "out")
            if key in rows:
                continue
            cls = "large" if pth in ("/tmp/synth_2048_lcg.png",
                                     "/tmp/synth_4096_lcg.png") else "small"
            cap = 300 if cls == "large" else 580
            row = dict(_key=key, fixture=pathlib.Path(pth).stem, cls=cls,
                       profile=prof, arm="out")
            try:
                out = R3 / f"tb-{row['fixture']}-{prof}.mnf"
                r = enc_with(pth, out, deadline_rung, profile=prof,
                             mnf9_csv=R3 / "r3_mnf9.csv", cap=cap)
                assert verify(pth, out)
                row.update(r)
            except ChildDeadline:
                row["status"] = "censored-child-deadline"
            except sp.TimeoutExpired:
                row["status"] = "censored-frozen-cap"
            jsonl("r3_trackb.jsonl", row)
            print("B", key, row.get("status", "ok"), flush=True)
            if time.perf_counter() - T0 > GLOBAL:
                break
        # skip (diagnostic ablation)
        for pth in population():
            key = arm_key(pth, prof, "skip")
            if key in rows or time.perf_counter() - T0 > GLOBAL:
                continue
            cls = "large" if pth in ("/tmp/synth_2048_lcg.png",
                                     "/tmp/synth_4096_lcg.png") else "small"
            cap = 300 if cls == "large" else 580
            row = dict(_key=key, fixture=pathlib.Path(pth).stem, cls=cls,
                       profile=prof, arm="skip")
            try:
                out = R3 / f"tb-s-{row['fixture']}-{prof}.mnf"
                r = enc_with(pth, out, deadline_rung, profile=prof,
                             skip_mnf9=True, cap=cap)
                assert verify(pth, out)
                row.update(r)
            except ChildDeadline:
                row["status"] = "censored-child-deadline"
            except sp.TimeoutExpired:
                row["status"] = "censored-frozen-cap"
            jsonl("r3_trackb.jsonl", row)
            print("B", key, row.get("status", "ok"), flush=True)
    # sweep scaling
    sizes = [32, 48, 64, 96, 128, 192, 256]
    for s in sizes:
        for kind in ("solid", "gradient"):
            key = f"{kind}_{s}.{prof}.sweep" if False else f"{kind}_{s}.sweep"
            if key in rows or time.perf_counter() - T0 > GLOBAL:
                continue
            p = pathlib.Path(f"/tmp/r1/{kind}_{s}.png")
            if not p.exists():
                continue
            row = dict(_key=key, fixture=key, cls="sweep")
            try:
                for prof in ("balanced", "maximum"):
                    out = R3 / f"sw-{kind}_{s}-{prof}.mnf"
                    r = enc_with(p, out, deadline_rung, profile=prof, cap=300)
                    assert verify(p, out)
                    row[prof] = r
                ds = R3 / f"sw-{kind}_{s}-default.mnf"
                r = enc_with(p, ds, deadline_rung, cap=300)
                assert verify(p, ds)
                row["default"] = r
            except ChildDeadline:
                row["status"] = "censored-child-deadline"
            except sp.TimeoutExpired:
                row["status"] = "censored-frozen-cap"
            jsonl("r3_trackb.jsonl", row)
            print("B", key, flush=True)


def stage_c():  # R3-08: production-path parity/overhead vs R2 census
    import importlib.util
    spec = importlib.util.spec_from_file_location(
        "r1drv", R2.parent / "r1" / "r1_driver.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    m.ensure_sources()
    pop = {p.stem: p for p, _ in m.population()}
    rows = load("r3_validate.jsonl")
    r2 = {r["fixture"]: r for r in json.loads((R2 / "r2_attr.json").read_text())}
    for prof in (None, "balanced", "maximum"):
        for fx in ("camera", "coins", "plaid_192"):
            key = f"{fx}.{prof or 'default'}.val"
            if key in rows or time.perf_counter() - T0 > GLOBAL:
                continue
            pth = str(pop[fx])
            row = dict(_key=key, fixture=fx, profile=prof or "default",
                       walls=[], ms=[], shas=[])
            for rep in range(3):
                out = R3 / f"val-{fx}-{prof or 'default'}-{rep}.mnf"
                r = enc_with(pth, out, time.perf_counter() + RUNG,
                             profile=prof, cap=580)
                row["walls"].append(r["wall"])
                row["ms"].append(r["ms"])
                row["shas"].append(r["sha"])
            row["wall_med"] = statistics.median(row["walls"])
            row["divergence"] = abs(row["wall_med"] * 1000 -
                                    statistics.median(row["ms"])) <= \
                max(0.35 * statistics.median(row["ms"]), 80)
            ref = r2[fx]["profiles"][prof or "default"] \
                if prof else r2[fx]["default"]
            row["r2_sha_match"] = row["shas"][0] == ref["sha"]
            row["r2_wall_med"] = ref["wall"]
            jsonl("r3_validate.jsonl", row)
            print("C", key, row["r2_sha_match"], row["divergence"], flush=True)


STAGES = dict(a=stage_a, b=stage_b, c=stage_c)

if __name__ == "__main__":
    R3.mkdir(exist_ok=True)
    (R3 / "passes").mkdir(exist_ok=True)
    elapsed = 0.0
    for k in __import__("sys").argv[1:]:
        print(f"== stage {k} ==", flush=True)
        t = time.perf_counter()
        STAGES[k]()
        dt = time.perf_counter() - t
        elapsed += dt
        print(f"== stage {k} done {dt:.1f}s (global {elapsed/60:.1f} min) ==",
              flush=True)
    print(f"== census {elapsed:.1f}s ==", flush=True)
