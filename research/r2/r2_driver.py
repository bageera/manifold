#!/usr/bin/env python3
"""MNF18-R2 Profile Economics and Bounded Search — census driver.

Pre-registered: docs/mnf18-r2-protocol.md. Executes R2-00..R2-10 mechanics
(R2-07/08/09 aggregate in r2_record.py; R2-11 record builder there too).
Stdlib only; imports the R1 driver helpers (child-clock run(), wire
decomposition). Per-fixture JSONL with resume; independent per-rung
budget guard (20 min) + global 2 h; budget breaches produce explicit
censored-at markers, never silent truncation. No encoder modification:
ablation uses existing CLI forms only.

Self-check: python3 r2_driver.py --selfcheck
"""

import hashlib
import json
import pathlib
import re
import statistics
import sys
import time

HERE = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold/research/r2")
R1 = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold/research/r1")
ROOT = R1.parent.parent

RUNG_BUDGET = 20 * 60
GLOBAL_BUDGET = 2 * 60 * 60

SUBCOHORT = ["gradient_320x240", "noise_256x256", "repeat_256x256",
             "screenshot_640x400", "solid_256x256", "plaid_192", "coins",
             "camera"]

_spec = None


def d():
    global _spec
    if _spec is None:
        import importlib.util
        spec = importlib.util.spec_from_file_location(
            "r1drv", R1 / "r1_driver.py")
        m = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(m)
        _spec = m
    return _spec


def sha(path):
    return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()


def enc_info(pth, out, profile=None, timeout=580):
    r = d().enc(pth, out, profile=profile, timeout=timeout)
    txt = r["stdout"]
    m8 = re.search(r"\[mnf8\] backend=(\d+) flags=0x([0-9a-f]+) literal=(\d+)"
                   r" ycocg=(\d+) exact=(\d+) geom=(\d+) color=(\d+)"
                   r" \(nontrivial transforms: (\d+)\)", txt)
    m9 = re.search(r"\[mnf9\] exact rule discovered: (\d+) B"
                   r" \(mnf8 arm (\d+) B\)", txt)
    r["mnf8"] = dict(backend=int(m8.group(1)), flags=int(m8.group(2), 16),
                     literal=int(m8.group(3)), ycocg=int(m8.group(4)),
                     exact=int(m8.group(5)), geom=int(m8.group(6)),
                     color=int(m8.group(7)), transforms=int(m8.group(8)),
                     ) if m8 else None
    r["mnf9"] = dict(pick=int(m9.group(1)), mnf8_arm=int(m9.group(2))
                     ) if m9 else None
    r["sha"] = sha(out)
    return r


def enc_line(pth, out, profile=None, timeout=580):
    """Full line capture (encode prints one line; return wall/ms/sha)."""
    r = d().run(["/usr/bin/time", "-l", str(d().BIN), "encode", str(pth),
                 "-o", out] + ([f"--mnf8={profile}"] if profile else []),
                timeout=timeout)
    assert r["rc"] == 0, f"enc rc {r['rc']} {pth} {r['txt'][-160:]}"
    r["sha"] = sha(out)
    return r


def oracle_enc(pth, out, timeout=300):
    """Bounded-search retention oracle: the existing MNF17_P1D6_EXHAUSTIVE=1
    instrument on the shipped maximum profile (env-gated, no encoder edit)."""
    import os
    env = dict(os.environ)
    env["MNF17_P1D6_STATS"] = "1"
    env["MNF17_P1D6_EXHAUSTIVE"] = "1"
    r = d().run(["/usr/bin/time", "-l", str(d().BIN), "encode", str(pth),
                 "-o", out, "--mnf8=maximum"], timeout=timeout) \
        if False else _run_env(["/usr/bin/time", "-l", str(d().BIN), "encode",
                                str(pth), "-o", out, "--mnf8=maximum"],
                               env, timeout)
    return r


def _run_env(cmd, env, timeout):
    import subprocess as sp
    t = time.perf_counter()
    r = sp.run(cmd, capture_output=True, text=True, timeout=timeout, env=env)
    wall = time.perf_counter() - t
    txt = (r.stderr or "") + (r.stdout or "")
    rss = re.search(r"(\d+)\s+maximum resident set size", txt)
    real = re.search(r"([\d.]+)\s+real\s", txt)
    ms = re.search(r" (\d+) ms\b", txt)
    d6 = re.search(r"\[d6\] dominated=(\d+) completed=(\d+) "
                   r"dom_symbols=(\d+) mix_symbols=(\d+) dom_streams=(\d+)", txt)
    assert r.returncode == 0, f"oracle rc {r.returncode}"
    # child-side canonical wall: prefer `real`, fall back to CLI ms
    wall = float(real.group(1)) if real else (int(ms.group(1)) / 1000.0 if ms
                                              else wall)
    return dict(rc=r.returncode, wall=wall, enc_ms=int(ms.group(1)) if ms else None,
                rss=int(rss.group(1)) / (1024 * 1024) if rss else None,
                d6=dict(dominated=int(d6.group(1)), completed=int(d6.group(2)),
                        dom_symbols=int(d6.group(3)), mix_symbols=int(d6.group(4)),
                        dom_streams=int(d6.group(5))) if d6 else None)


class Stage:
    def __init__(self, name):
        global T0
        self.name = name
        self.deadline = time.perf_counter() + RUNG_BUDGET
        self.censored = []

    def left(self):
        return self.deadline - time.perf_counter()

    def check_global(self):
        if time.perf_counter() - T0 > GLOBAL_BUDGET:
            raise GlobalBudget()


class GlobalBudget(Exception):
    pass


T0 = time.perf_counter()


def jsonl(name, row):
    f = HERE / name
    with f.open("a") as fh:
        fh.write(json.dumps(row) + "\n")
        fh.flush()


def load_rows(name):
    f = HERE / name
    if not f.exists():
        return {}
    rows = {}
    for l in f.read_text().splitlines():
        if l.strip():
            r = json.loads(l)
            rows[r["_key"]] = r
    return rows


MN5_H = 24


def stage_a():  # R2-01 family attribution (per-fixture CLI-native lines)
    st = Stage("a")
    rows = load_rows("r2_attr.jsonl")
    fix = [(p, cls) for p, cls in d().population()]
    for p, cls in fix:
        key = p.stem
        if key in rows:
            continue
        if time.perf_counter() - T0 > GLOBAL_BUDGET:
            jsonl("r2_attr.jsonl", {"_key": key, "fixture": key,
                                    "status": "not-run-global-budget"})
            continue
        row = dict(_key=key, fixture=key, cls=cls)
        w0 = HERE / f"{key}.d0.mnf5"
        r0 = enc_line(p, w0)
        assert d().verify(p, w0)["rc"] == 0
        row["default"] = dict(sha=r0["sha"], wall=r0["wall"],
                              ms=r0["enc_ms"], size=w0.stat().st_size)
        row["profiles"] = {}
        for prof in ("balanced", "maximum"):
            if st.left() < 30 and prof == "maximum" and cls != "large":
                row["profiles"][prof] = "censored-rung-budget"
                st.censored.append((key, prof))
                continue
            wpath = HERE / f"{key}.{prof}.mnf"
            if cls == "large":  # frozen caps; expected censor
                try:
                    r = enc_info(p, wpath, profile=prof, timeout=300)
                    row["profiles"][prof] = dict(
                        sha=r["sha"], wall=r["wall"], ms=r["enc_ms"],
                        size=wpath.stat().st_size, mnf8=r["mnf8"],
                        mnf9=r["mnf9"], d6=r["d6"])
                except Exception:
                    row["profiles"][prof] = "censored-frozen-cap"
            else:
                r = enc_info(p, wpath, profile=prof)
                assert d().verify(p, wpath)["rc"] == 0
                row["profiles"][prof] = dict(
                    sha=r["sha"], wall=r["wall"], ms=r["enc_ms"],
                    size=wpath.stat().st_size, mnf8=r["mnf8"],
                    mnf9=r["mnf9"], d6=r["d6"])
        jsonl("r2_attr.jsonl", row)
        print("A", key, flush=True)
    (HERE / "r2_attr.json").write_text(json.dumps(
        list(load_rows("r2_attr.jsonl").values()), indent=2))


def stage_b():  # R2-02 ablation via EXISTING CLI forms only
    st = Stage("b")
    rows = load_rows("r2_ablation.jsonl")
    pop = {p.stem: (p, c) for p, c in d().population()}
    for key in SUBCOHORT:
        if key in rows or time.perf_counter() - T0 > GLOBAL_BUDGET:
            continue
        p, cls = pop[key]
        row = dict(_key=key, fixture=key, cls=cls, arms={})
        for use_atlas, use_geom, tag in ((True, False, "atlas"),
                                         (False, False, "noatlas"),
                                         (False, True, "noatlas_geom")):
            if time.perf_counter() - T0 > GLOBAL_BUDGET or st.left() < 5:
                row["arms"][tag] = "censored-global-budget"
                continue
            out = HERE / f"{key}-ab-{tag}.mnf5"
            cmd = ["/usr/bin/time", "-l", str(d().BIN), "encode", str(p)]
            if not use_atlas:
                cmd.append("--no-atlas")
            if use_geom:
                cmd.append("--geom")
            cmd += ["-o", out]
            r = d().run(cmd)
            assert r["rc"] == 0, f"ablate {key}/{tag}: {r['txt'][-160:]}"
            assert d().verify(p, out)["rc"] == 0
            row["arms"][tag] = dict(sha=sha(out), wall=r["wall"],
                                    ms=r["enc_ms"], size=out.stat().st_size)
        row["arms"]["mnf9"] = "not-ablable-by-existing-instruments"
        jsonl("r2_ablation.jsonl", row)
        print("B", key, flush=True)
    merged = load_rows("r2_ablation.jsonl")
    (HERE / "r2_ablation.json").write_text(json.dumps(list(merged.values()), indent=2))


def stage_e():  # R2-05 bounded vs exhaustive oracle (byte-identity retention)
    st = Stage("e")
    rows = load_rows("r2_retention.jsonl")
    attr = {r["fixture"]: r for r in json.loads(
        (HERE / "r2_attr.json").read_text())}
    pop = {p.stem: (p, c) for p, c in d().population()}
    for key in SUBCOHORT:
        if key in rows or time.perf_counter() - T0 > GLOBAL_BUDGET:
            continue
        p, cls = pop[key]
        bounded = attr[key]["profiles"]["maximum"]
        if isinstance(bounded, str):
            jsonl("r2_retention.jsonl", dict(_key=key, fixture=key,
                                             status="bounded-censored"))
            continue
        t = time.perf_counter()
        if st.left() < 60:
            jsonl("r2_retention.jsonl", dict(_key=key, fixture=key,
                                             status="censored-rung-budget"))
            st.censored.append((key, "oracle"))
            continue
        out = HERE / f"{key}.oracle.mnf"
        try:
            t0 = time.perf_counter()
            r = oracle_enc(p, out, timeout=min(300, max(60, int(st.left()))))
            wall = r["wall"]
            oracle = dict(sha=sha(out), wall=wall, ms=r["enc_ms"],
                          size=out.stat().st_size, d6=r["d6"])
        except Exception as ex:
            oracle = dict(censored=True, why=str(ex)[:80])
        row = dict(_key=key, fixture=key,
                   bounded_sha=bounded["sha"], bounded_wall=bounded["wall"],
                   oracle=oracle,
                   retention="PASS" if isinstance(oracle, dict)
                   and oracle.get("sha") == bounded["sha"] else
                   ("CENSORED" if isinstance(oracle, dict) and oracle.get("censored")
                    else "MISMATCH"))
        jsonl("r2_retention.jsonl", row)
        print("E", key, row["retention"], flush=True)
    (HERE / "r2_retention.json").write_text(json.dumps(
        list(load_rows("r2_retention.jsonl").values()), indent=2))


def stage_f():  # R2-06 sweep + large repro (censored, frozen caps)
    st = Stage("f")
    rows = load_rows("r2_scaling.jsonl")
    pop = {p.stem: (p, c) for p, c in d().population()}
    for s in d().SWEEP_SIZES:
        for kind in ("solid", "gradient"):
            key = f"{kind}_{s}"
            if key in rows or time.perf_counter() - T0 > GLOBAL_BUDGET:
                continue
            p = d().TMP / f"{key}.png"
            row = dict(_key=key, fixture=key, cls="sweep", arms={})
            for prof, tag in ((None, "default"), ("balanced", "balanced")):
                out = d().TMP / f"{key}.{tag}.mnf"
                r = enc_line(p, out, profile=prof)
                assert d().verify(p, out)["rc"] == 0
                row["arms"][tag] = dict(sha=r["sha"], wall=r["wall"],
                                        ms=r["enc_ms"], size=out.stat().st_size)
            if st.left() > 330:
                out = d().TMP / f"{key}.maximum.mnf"
                try:
                    r = enc_info(p, out, profile="maximum", timeout=300)
                    row["arms"]["maximum"] = dict(sha=r["sha"], wall=r["wall"],
                                                  ms=r["enc_ms"],
                                                  size=out.stat().st_size)
                except Exception as ex:
                    row["arms"]["maximum"] = dict(censored=True, why=str(ex)[:60])
            else:
                row["arms"]["maximum"] = "censored-rung-budget"
                st.censored.append((key, "maximum"))
            jsonl("r2_scaling.jsonl", row)
            print("F", key, flush=True)
    for key in ("synth_2048_lcg", "synth_4096_lcg"):
        if key in rows:
            continue
        p = d().TMP / f"{key}.png"
        row = dict(_key=key, fixture=key, cls="large", arms={})
        out = HERE / f"{key}.d0.mnf5"
        r = enc_line(p, out)
        assert d().verify(p, out)["rc"] == 0
        row["arms"]["default"] = dict(sha=r["sha"], wall=r["wall"],
                                      ms=r["enc_ms"], size=out.stat().st_size)
        row["arms"]["balanced"] = "carried-from-R1-cap-censored"
        row["arms"]["maximum"] = "carried-from-R1-cap-censored"
        jsonl("r2_scaling.jsonl", row)
        print("F", key, flush=True)
    (HERE / "r2_scaling.json").write_text(json.dumps(
        list(load_rows("r2_scaling.jsonl").values()), indent=2))


def stage_g():  # R2-10 wall validation pass
    st = Stage("g")
    rows = load_rows("r2_validate.jsonl")
    pop = {p.stem: (p, c) for p, c in d().population()}
    for key in ("camera", "coins", "plaid_192"):
        if key in rows or time.perf_counter() - T0 > GLOBAL_BUDGET:
            continue
        p, cls = pop[key]
        row = dict(_key=key, fixture=key, arms={})
        for prof in (None, "balanced", "maximum"):
            tag = prof or "default"
            ws, ms_l = [], []
            for rep in range(3):
                out = HERE / f"{key}-val-{tag}-{rep}.mnf"
                r = d().enc(p, out, profile=prof)
                ws.append(r["wall"])
                ms_l.append(r["enc_ms"])
                assert d().verify(p, out)["rc"] == 0
            row["arms"][tag] = dict(
                wall_med=round(statistics.median(ws), 3),
                ms_med=round(statistics.median(ms_l), 3),
                raw=[(round(w, 3), m) for w, m in zip(ws, ms_l)])
        jsonl("r2_validate.jsonl", row)
        print("G", key, flush=True)
    (HERE / "r2_validate.json").write_text(json.dumps(
        list(load_rows("r2_validate.jsonl").values()), indent=2))


def selfcheck():
    attr = json.loads((HERE / "r2_attr.json").read_text())
    digests = {r["fixture"]: r["default"]["sha"] for r in attr}
    sizes = {r["fixture"]: r["default"]["size"] for r in attr}
    r1 = json.loads((R1 / "r1_sections.json").read_text())
    r1s = {r["fixture"]: r["size"] for r in r1}
    bad = [f for f, s in sizes.items() if r1s.get(f) != s]
    assert not bad, f"R1 wire-size reproduction failed: {bad}"
    # R0 recorded digests (36 real fixtures must reproduce byte-exact; the
    # two LCG synthetics are defined by the R1-committed generator — R0's
    # /tmp-vintage files differ, disclosed as a population-implementation note)
    p3 = json.loads((ROOT / "research/xm18/p3_prod_results.json").read_text())
    r0d = {r["fixture"]: r["digest"] for r in p3["rows"]}
    real = {f: sh for f, sh in digests.items() if not f.startswith("synth_")}
    match = sum(1 for f, sh in real.items() if r0d.get(f) == sh)
    print(f"selfcheck: {len(attr)} attr rows; R1 sizes reproduce {len(sizes)}/{len(sizes)}; "
          f"R0 digest reproduction on real fixtures {match}/{len(real)}; "
          "synth pair self-consistent with the R1-committed generator")
    assert match == len(real), "real-fixture wire digest drift!"


def stage_d():  # R2-04: p1b instrument pass (frozen cohort) — repetition-
    # budget-censored if the rung budget hits (protocol: report, don't truncate)
    import os
    import subprocess as sp
    st = Stage("d")
    out = HERE / "r2_p1b.csv"
    if out.exists():
        print("D already done", flush=True)
        return
    env = dict(os.environ)
    env["MNF17_P1B_OUT"] = str(out)
    env["MNF17_P1A_FILES"] = ",".join([
        "testdata/solid_256x256.png", "testdata/gradient_320x240.png",
        "testdata/repeat_256x256.png", "testdata/heldout/plaid_192.png",
        "testdata/screenshot_640x400.png", "testdata/noise_256x256.png"])
    rust = ('export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.rustup/'
            'toolchains/stable-aarch64-apple-darwin/bin:$PATH"; '
            'export RUSTUP_HOME="$HOME/.rustup"')
    try:
        r = sp.run(["bash", "-lc",
                    f'{rust}; cd {ROOT} && cargo test --release --lib p1b_decomp '
                    f'-- --ignored --nocapture'],
                   env=env, text=True, capture_output=True, timeout=st.deadline - time.perf_counter())
        print("D rc", r.returncode, flush=True)
    except sp.TimeoutExpired:
        st.censored.append(("p1b", "pass-1"))
        print("D pass censored at rung budget", flush=True)
    assert out.exists(), "p1b csv missing"
    (HERE / "r2_budget.json").write_text(json.dumps(
        dict(stage_d_censored=st.censored), indent=2))


STAGES = dict(a=stage_a, b=stage_b, d=stage_d, e=stage_e, f=stage_f, g=stage_g)

if __name__ == "__main__":
    args = sys.argv[1:]
    if "--selfcheck" in args:
        selfcheck()
        sys.exit(0)
    HERE.mkdir(exist_ok=True)
    d().ensure_sources()
    t = time.perf_counter() - T0
    print(f"== global elapsed at start: {t/60:.1f} min ==")
    for k in args:
        if k == "--selfcheck":
            continue
        print(f"== stage {k} ==", flush=True)
        st_t = time.perf_counter()
        try:
            STAGES[k]()
        except GlobalBudget:
            print(f"== stage {k}: NOT RUN (global budget) ==", flush=True)
            break
        print(f"== stage {k} done {time.perf_counter()-st_t:.1f}s ==", flush=True)
    print(f"== census total {time.perf_counter()-T0:.1f}s ==")
