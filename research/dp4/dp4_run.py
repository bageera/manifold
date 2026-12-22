#!/usr/bin/env python3
"""MNF-DP4 driver. Phases:
  selftest    — DP4-01 identity census + declared constants (runnable NOW,
                returned with the pre-registration).
  materialize — population materialization (EXECUTION-AUTHORIZED ONLY).
  rungs       — DP4-02..11 (EXECUTION-AUTHORIZED ONLY; refuses otherwise).

Standing lessons inherited: own persisted clock (never inherited);
sys.path order dp1 -> dp2 -> dp4 with h repoints; evidence under
research/dp4/evidence/raw; arm deadline 120 s; global budget 3 h.
"""
import sys
from pathlib import Path

D = Path(__file__).resolve().parent
_root = Path("/Users/jbilla/projects/blacktech/manifold/research")

def _harness():
    for p in (str(_root / "dp1"), str(_root / "dp2"), str(_root / "dp3"), str(D)):
        if p not in sys.path:
            sys.path.insert(0, p)
    import dp1_harness as h
    h.CLOCK = D / ".clock.json"
    h.EVDIR = D
    h.RAW = D / "evidence" / "raw"
    h.clock_init()  # fresh DP4-owned clock (never inherited)
    return h

AUTH_FLAG = D / ".EXECUTION-AUTHORIZED"
NO_AUTH_MSG = ("DP4 rungs are EXECUTION-GATED: pre-registration returned per "
               "the charter. Rung measurement requires the operator's "
               "separate execution authorization (the authorization marker "
               "file " + str(AUTH_FLAG) + " must exist).")

def selftest():
    import dp4_arith as A
    rows = A.census()
    h = _harness()
    h.clock_phase("selftest")
    for (name, ok, val) in rows:
        e = h.ev_base("d4", "census", "identity")
        e.update({"check": name, "ok": ok, "value": val})
        h.write_ev(e)
    e = h.ev_base("d4", "census", "declared")
    e.update({"families": A.FAMILIES, "thresholds": A.THRESH,
              "bounds": A.BOUNDS, "pert_densities": A.PERT_DENS,
              "generator": A.GEN})
    h.write_ev(e)
    h.clock_phase_end("selftest", "identity census complete")
    fails = [r for r in rows if not r[1]]
    print("selftest:", "PASS (0 failures)" if not fails else "FAIL",
          "| rows:", len(rows), "| generator g =", A.GEN)
    return 1 if fails else 0

def materialize():
    h = _harness()
    if not AUTH_FLAG.exists():
        raise SystemExit(NO_AUTH_MSG)

def run_rungs():
    h = _harness()
    if not AUTH_FLAG.exists():
        raise SystemExit(NO_AUTH_MSG)

def main():
    which = sys.argv[1] if len(sys.argv) > 1 else "selftest"
    if which == "selftest":
        sys.exit(selftest())
    elif which == "materialize":
        materialize()
    elif which == "rungs":
        run_rungs()
    else:
        raise SystemExit("unknown phase: %s" % which)

if __name__ == "__main__":
    main()
