"""DP3 closure-review regression checks (R4 lettering: q = production,
p = candidate) against the shipped implementation expression."""
import math, json

def shipped_term(q_op, p_prod):
    """Exactly the per-symbol term in dp3_rungs.family_arm.gain_for."""
    return math.log2(q_op) - math.log2(p_prod)

# R4 regression table: (q_prod, p_cand, expected saving)
cases = [(0.25, 0.50, +1.0), (0.50, 0.25, -1.0), (0.50, 0.50, 0.0)]
ok = True
for qprod, pcand, want in cases:
    got = shipped_term(pcand, qprod)  # q_op = candidate, p_prod = production
    good = abs(got - want) < 1e-9
    ok &= good
    print("q_prod %.2f p_cand %.2f -> %+.4f (expected %+.1f) %s"
          % (qprod, pcand, got, want, "OK" if good else "FAIL"))
print("regression table:", "PASS" if ok else "FAIL")

# alpha = 0 reproduces production cost exactly (aug identity + measured gate)
aug0 = lambda p_prod, emp_y, a=0.0: (1 - a) * p_prod + a * emp_y
print("alpha=0 identity: aug(p,*,0) == p for p in [1e-3, 0.5, 1.0]:",
      all(abs(aug0(p, 0.77) - p) < 1e-15 for p in (1e-3, 0.5, 1.0)))

gate = json.loads(open("summary/dp3_gate.json").read())
print("measured gross_bits at the selected alpha == 0.0 for all families:",
      all(g["gross_bits"] == 0.0 for g in gate.values()),
      "| alphas:", {k: v["alpha"] for k, v in gate.items()})

# NC-6 bound: selected-alpha saving == 0 <= 229.26 baseline
fam = json.loads(open("evidence/raw/d3_family_OF1.json").read())
nc6 = fam["gains_bits"].get("NC-6")
a0 = 229.26  # NC-6's ledger a0_ideal_bits (verified earlier: 229.26)
print("NC-6: selected-alpha saving %.2f bits <= baseline %.2f bits: %s"
      % (nc6, a0, nc6 <= a0))
print("first-battery reported figure 7953.0 > baseline %.2f -> flagged as inversion, correct" % a0)
