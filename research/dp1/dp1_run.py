#!/usr/bin/env python3
"""MNF-DP1 driver: materialize → baseline → lanes(dev) → lanes(qual) → summary.
Enforcement: ONE persisted clock (3 h global), per-arm child deadline 120 s,
per-lane screening budget 1200 s (dev+qual arms share the lane budget; the
qualification arms of a lane run only while its budget remains)."""
import json, subprocess, sys, time
from pathlib import Path
import dp1_harness as h

D = Path(__file__).resolve().parent
LANE_BUDGET_S = 1200
LANES = ["m", "s", "a", "r", "e", "c"]

def spawn_arm(lane, rung, fid, timeout=h.ARM_DEADLINE_S):
    t0 = time.time()
    try:
        r = subprocess.run([sys.executable, str(D / "dp1_run.py"), "arm", lane, rung, fid],
                           cwd=str(D), capture_output=True, timeout=timeout)
        if r.returncode == 0:
            if not ev_path(lane, rung, fid).exists():
                p = h.ev_base(lane, rung, fid)
                p["status"] = "defect"
                p["notes"].append("child exited 0 but wrote no evidence file (rung-label bug?)")
                h.write_ev(h.ev_finish(p, t0))
                return {"status": "defect", "wall_s": round(time.time() - t0, 2)}
            return {"status": "ok", "wall_s": round(time.time() - t0, 2)}
        ev = ev_path(lane, rung, fid)
        if ev.exists():
            d = json.loads(ev.read_text())
            if d.get("status") == "defect":
                d["notes"].append("child stderr tail: " + r.stderr.decode()[-300:])
                ev.write_text(json.dumps(d, indent=1, sort_keys=True))
                return {"status": "defect", "wall_s": round(time.time() - t0, 2)}
        p = h.ev_base(lane, rung, fid)
        p["status"] = "defect"
        p["notes"].append("child exit %d; stderr tail: %s" % (r.returncode, r.stderr.decode()[-300:]))
        h.write_ev(h.ev_finish(p, t0))
        return {"status": "defect", "wall_s": round(time.time() - t0, 2)}
    except subprocess.TimeoutExpired:
        p = h.ev_base(lane, rung, fid)
        p["status"] = "censored"
        p["notes"].append("child deadline %ds exceeded (killed)" % timeout)
        h.write_ev(h.ev_finish(p, t0))
        return {"status": "censored"}
    except Exception as e:
        p = h.ev_base(lane, rung, fid)
        p["status"] = "defect"
        p["notes"].append("runner-level failure: %r" % (e,))
        h.write_ev(h.ev_finish(p, t0))
        return {"status": "defect"}

def ev_path(lane, rung, fid):
    return D / "evidence" / "raw" / ("%s_%s_%s.json" % (lane, rung, fid))

def run_phase(lane, phase):
    """Run every (rung, fid) the lane module declares for this phase."""
    mod = __import__("lane_" + lane)
    arms = mod.arms(phase)
    budget = LANE_BUDGET_S
    t0 = time.time()
    log = []
    for rung, fid in arms:
        remaining = budget - (time.time() - t0)
        if remaining <= 0:
            p = h.ev_base(lane, rung, fid)
            p["status"] = "censored"
            p["notes"].append("lane budget exhausted before arm start")
            h.write_ev(h.ev_finish(p, 0))
            log.append((rung, fid, "censored"))
            continue
        res = spawn_arm(lane, rung, fid, timeout=min(h.ARM_DEADLINE_S, max(5, int(remaining))))
        log.append((rung, fid, res["status"]))
    wall = round(time.time() - t0, 1)
    return log, wall

# --------------------------------------------------------------- phases
def phase_materialize():
    h.clock_init()
    c = h.clock_read()
    if "materialize" in c.get("phases", {}) and c["phases"]["materialize"].get("end"):
        print("materialize already done: %s" % c["phases"]["materialize"].get("note"))
        return
    ents = h.materialize()
    print("materialized %d fixtures; clock started; wall+seed table in population.json"
          % len(ents))

def phase_baseline():
    h.clock_phase("baseline")
    if h.clock_over():
        print("GLOBAL BUDGET EXCEEDED before baseline — censored by policy")
        h.clock_phase_end("baseline", note="skipped: global budget exceeded")
        return
    for fid in ["f%02d" % n for n in range(1, 49)]:
        if fid in ("f25", "f26", "f41", "f42", "f43", "f44", "f45", "f46", "f47", "f48"):
            continue  # dev-phase baselines cover dev fixtures; qual fixtures get baselines in qual phase
        rungs = ["B0", "B2", "B3", "B4", "B7_lag", "B7_lagw", "B7_dedup",
                 "B7_qtree", "B7_genfunc", "B7_lz"]
        if fid in ("f27", "f28", "f29", "f30", "f31", "f32", "f33", "f34",
                   "f35", "f36", "f37", "f38", "f39", "f40"):
            rungs.append("B6")
        for rung in rungs:
            spawn_arm("base", rung, fid)
        print("baseline %s done (elapsed %.0fs)" % (fid, h.clock_elapsed()))
    # qual fixtures baselines (needed for C* in qual economics)
    for fid in ["f25", "f26", "f41", "f42", "f43", "f44", "f45", "f46", "f47", "f48"]:
        rungs = ["B0", "B2", "B3", "B4", "B7_lag", "B7_lagw", "B7_dedup",
                 "B7_qtree", "B7_genfunc", "B7_lz"]
        if fid in ("f41", "f42"):
            rungs.append("B6")
        for rung in rungs:
            spawn_arm("base", rung, fid)
        print("baseline %s done (elapsed %.0fs)" % (fid, h.clock_elapsed()))
    h.clock_phase_end("baseline")

def phase_lanes(dev_or_qual):
    tag = "lanes_dev" if dev_or_qual == "dev" else "lanes_qual"
    h.clock_phase(tag)
    for lane in LANES:
        if h.clock_over():
            print("GLOBAL BUDGET EXCEEDED — remaining lanes censored by policy")
            p = h.ev_base(lane, "LANE", "all")
            p["status"] = "censored"; p["notes"].append("global budget exceeded")
            h.write_ev(h.ev_finish(p, 0))
            continue
        log, wall = run_phase(lane, dev_or_qual)
        cens = sum(1 for (_, _, s) in log if s == "censored")
        defn = sum(1 for (_, _, s) in log if s == "defect")
        print("lane %s %s: %d arms (%d censored, %d defect) wall %.1fs | elapsed %.0fs"
              % (lane, dev_or_qual, len(log), cens, defn, wall, h.clock_elapsed()))
    h.clock_phase_end(tag)

def phase_summary():
    import summary as S
    S.build()
    h.clock_phase_end("summary")
    print("summary artifacts written")

def phase_manifest():
    import manifest as MF
    MF.build()
    print("MANIFEST written")

def arm_dispatch(lane, rung, fid):
    t0 = time.time()
    if lane == "base":
        import baseline as B
        fn = {"B0": B.arm_B0, "B2": lambda f: B.arm_pred(f, 2, "B2"),
              "B3": lambda f: B.arm_pred(f, 3, "B3"),
              "B4": lambda f: B.arm_pred(f, 4, "B4"),
              "B6": B.arm_B6, "B7_lag": B.arm_B7_lag, "B7_lagw": B.arm_B7_lagw,
              "B7_dedup": B.arm_B7_dedup, "B7_qtree": B.arm_B7_qtree,
              "B7_genfunc": B.arm_B7_genfunc, "B7_lz": B.arm_B7_lz}[rung]
        ev = fn(fid)
    else:
        mod = __import__("lane_" + lane)
        ev = mod.run(rung, fid)
    h.write_ev(h.ev_finish(ev, t0))
    print("arm %s %s %s -> %s L=%s" % (lane, rung, fid, ev["status"], ev.get("L_total")))

if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "materialize":
        phase_materialize()
    elif cmd == "baseline":
        phase_baseline()
    elif cmd == "lane":
        phase_lanes(sys.argv[2])
    elif cmd == "laneone":
        log, wall = run_phase(sys.argv[2], sys.argv[3])
        print(log)
    elif cmd == "summary":
        phase_summary()
    elif cmd == "manifest":
        phase_manifest()
    elif cmd == "arm":
        arm_dispatch(sys.argv[2], sys.argv[3], sys.argv[4])
    elif cmd == "clock":
        c = h.clock_read()
        print("elapsed %.1fs / %ds" % (h.clock_elapsed(), h.GLOBAL_BUDGET_S),
              json.dumps({k: v.get("wall_s") for k, v in c["phases"].items()}))
    else:
        print("unknown cmd")
