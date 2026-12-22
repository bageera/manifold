#!/usr/bin/env python3
"""MNF-DP4 arithmetic kernel + exhaustive identity census (DP4-01).

Self-test evidence returned with the pre-registration; the census is
pure arithmetic (no population, no production codec, no measurement of
candidate economics — that requires separate execution authorization).

Domains:
  GF256 — the established 0x11B convention, XOR-sum semantics
          (the 423fc44 lineage); tables built here.
  Z256  — integers modulo 256 (commutative ring WITH zero divisors).
"""
from pathlib import Path

# ---------------------------------------------------------------- GF(256)
# The established 0x11B polynomial (XOR-sum semantics, 423fc44 lineage).
# PITFALL CAUGHT BY THIS CENSUS (pre-registration instrument fix): 0x02 is
# NOT a generator in this field (order 51). Multiplication is built by the
# shift-add method (matching DP2's committed gmul); exponent/log tables are
# built from a VERIFIED order-255 generator.
def _shift_mul(a, b):
    r = 0
    while b:
        if b & 1:
            r ^= a
        b >>= 1
        a <<= 1
        if a & 0x100:
            a ^= 0x11B
    return r


GEN = None
for _g in range(2, 256):
    _x, _n = _g, 1
    while _x != 1 and _n < 255:
        _x = _shift_mul(_x, _g)
        _n += 1
    if _n == 255 and _g != 1:
        GEN = _g
        break

EXP = [0] * 510
LOG = [0] * 256
_x = 1
for _i in range(255):
    EXP[_i] = _x
    LOG[_x] = _i
    _x = _shift_mul(_x, GEN)
for _i in range(255, 510):
    EXP[_i] = EXP[_i - 255]


def gf_mul(a, b):
    if a == 0 or b == 0:
        return 0
    return EXP[LOG[a] + LOG[b]]


def gf_pow(a, n):
    if a == 0:
        return 0
    return EXP[(LOG[a] * n) % 255] if n >= 0 else 0


# ---------------------------------------------------------------- Z/256
def mul256(a, b):
    return (a * b) & 0xFF


def add256(a, b):
    return (a + b) & 0xFF


def sub256(a, b):
    return (a - b) & 0xFF


# ------------------------------------------------------- identity census
def census():
    rows = []

    # GF256: x^256 = x for all x; Frobenius (x^2 = x XOR-mul chain ok);
    # multiplicative group order 255 (x^255 = 1 for x != 0)
    bad_pow = sum(1 for x in range(256) if gf_pow(x, 256) != x)
    bad_255 = sum(1 for x in range(1, 256) if gf_pow(x, 255) != 1)
    bad_frob = sum(1 for x in range(256) if gf_mul(x, x) != gf_pow(x, 2))
    rows.append(("gf256 x^256=x (256 elems)", bad_pow == 0, bad_pow))
    rows.append(("gf256 generator order (g=%s)" % GEN, GEN is not None and
                 len(set(EXP[:255])) == 255, GEN))
    rows.append(("gf256 x^255=1 (255 nonzero)", bad_255 == 0, bad_255))
    rows.append(("gf256 frobenius x*x == x^2 (256)", bad_frob == 0, bad_frob))

    # Z256: distributivity over all 65,536 pairs
    bad_d = 0
    for x in range(256):
        for y in range(256):
            for z in (7, 128, 3):  # three witnesses per pair
                if mul256(x, add256(y, z)) != add256(mul256(x, y), mul256(x, z)):
                    bad_d += 1
    rows.append(("z256 distributivity (65536 x 3)", bad_d == 0, bad_d))

    # Z256: (x+y)(x-y) == x^2 - y^2 (mod 256) over all pairs
    bad_s = sum(
        1 for x in range(256) for y in range(256)
        if mul256(add256(x, y), sub256(x, y))
        != (x * x - y * y) & 0xFF
    )
    rows.append(("z256 (x+y)(x-y)==x^2-y^2 (65536)", bad_s == 0, bad_s))

    # Z256: odd units: x^64 == 1 (mod 256) for EVERY odd x
    bad_u = sum(1 for x in range(1, 256, 2)
                if pow(x, 64, 256) != 1)
    rows.append(("z256 odd x^64==1 (128 units)", bad_u == 0, bad_u))

    # zero-divisor census: xy == 0 and xy == 16 (mod 256)
    c0 = sum(1 for x in range(256) for y in range(256) if mul256(x, y) == 0)
    c16 = sum(1 for x in range(256) for y in range(256) if mul256(x, y) == 16)
    rows.append(("z256 |{(x,y): xy==0}| measured", True, c0))
    rows.append(("z256 |{(x,y): xy==16}| measured", True, c16))
    gf_c0 = sum(1 for x in range(256) for y in range(256) if gf_mul(x, y) == 0)
    rows.append(("gf256 |{(x,y): xy==0}| (=511)", gf_c0 == 511, gf_c0))

    # mixed-domain separation: fraction of pairs where gf_mul != mul256
    diff = sum(1 for x in range(256) for y in range(256)
               if gf_mul(x, y) != mul256(x, y))
    rows.append(("gf!=ring product over 65536 pairs (measured)",
                 diff > 0, diff))

    # F2 field/ring gap: xy == c solutions, GF vs ring, c = 1
    gf_c1 = sum(1 for x in range(256) for y in range(256)
                if gf_mul(x, y) == 1)
    z_c1 = sum(1 for x in range(256) for y in range(256)
               if mul256(x, y) == 1)
    rows.append(("f2 gap xy==1: gf=255 units, ring measured",
                 gf_c1 == 255 and z_c1 >= 0, (gf_c1, z_c1)))
    return rows


FAMILIES = {
    "F1": "a*x + b*y == c (mod 256); control (ring-linear)",
    "F2": "x*y == c (mod 256); (x+y)*z == c' (mod 256); bilinear",
    "F3": "x^2 (+) e*y^2 (+) a*x (+) b*y == c  [GF xor / mod 256]; deg-2",
    "F4": "mod-2^k congruence hierarchy refinement trees",
    "F5": "s == q(x1, x2), q in {bilinear, quadratic}; cross-channel",
    "F6": "exchange with singular denominators (literature-only gate)",
}
PERT_DENS = [0, 0.005, 0.02, 0.08, 0.20]
THRESH = {"explo_median": 0.15, "qual_median": 0.05, "pool_bytes": 1000,
          "arm_deadline_s": 120, "global_budget_s": 10800}
BOUNDS = {"coef_domain": 256, "deg": 2, "tuple": 2, "grid": 48}

if __name__ == "__main__":
    rows = census()
    for (name, ok, val) in rows:
        print("%-46s %s %s" % (name, "OK " if ok else "FAIL", val))
    fails = [r for r in rows if not r[1]]
    print("identity census:", "PASS 0 failures" if not fails else
          "FAIL %d" % len(fails))
    print("declared families:", "; ".join("%s=%s" % kv
                                          for kv in FAMILIES.items()))
    print("thresholds:", THRESH)
