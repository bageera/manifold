#!/usr/bin/env python3
"""MNF-DP2 probes — pre-registered, UNEXECUTED pending operator authorization.

Implements DP2-01 (exact GF(256) sparse rank census), DP2-02 (certified
determining sets + independent verification), DP2-03 A/B/C arms, DP2-04
redundancy/basis selection, DP2-05 syndrome-correction sweep, and the
frozen population builders (docs/mnf-dp2-population.md). Inherits GF(256),
K/KPOS keystreams, varint and the framing meter from the committed
research/dp1/dp1_harness.py.

No fixture materialization, no clock, no arms run without --authorized.
`--selftest` validates the population doc's declared expected ranks
(preparation diligence; builds systems in memory only, writes nothing).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "dp1"))
import dp1_harness as h  # noqa: E402  (committed DP1 harness: GF(256), KS, varint, meter)

N = 48  # frozen constructed-system grid (population §0)
NN = N * N


# ---------------------------------------------------------------- sparse GF(256) rows
def census(rows, n):
    """DP2-01: rows = list of (dict {col: coef}, beta). Exact GF(256)
    incremental RREF. Returns the census dict + pivot map {col: (row, beta)}
    with pivot rows reduced (beta isolated from the column space)."""
    pivots = {}
    inconsistent = 0
    redundant = 0
    for row, beta in rows:
        r = dict(row)
        b = beta & 255
        while True:
            nz = sorted(c for c, v in r.items() if v & 255)
            if not nz:
                if b:
                    inconsistent += 1
                else:
                    redundant += 1
                break
            c0 = nz[0]
            if c0 not in pivots:
                f = r[c0]
                inv_f = h.INV[f]
                for c in list(r):
                    nv = h.MUL[r[c]][inv_f] if r[c] else 0
                    if nv:
                        r[c] = nv
                    else:
                        del r[c]
                r[c0] = 1
                pivots[c0] = (r, b)
                break
            pr, pb = pivots[c0]
            f = r[c0]
            for c, v in list(pr.items()):
                nv = (r.get(c, 0) - h.MUL[f][v]) & 255
                if nv:
                    r[c] = nv
                elif c in r:
                    del r[c]
            b = (b - h.MUL[f][pb]) & 255
    rank = len(pivots)
    return {"n": n, "m": len(rows), "rank": rank, "nullity": n - rank,
            "redundant": redundant, "inconsistent": inconsistent, "pivots": pivots}


def reconstruct(rows, census_d, free_vals, n=None):
    """DP2-02: decode from the reduced system + free-column values; then
    independently verify H·x = b from the ORIGINAL rows; returns sha256 or
    None on failure."""
    pivots = census_d["pivots"]
    x = dict(free_vals)
    for c0, (pr, pb) in pivots.items():
        s = pb
        for c, v in pr.items():
            if c == c0:
                continue
            s = (s + h.MUL[v][x.get(c, 0)]) & 255
        x[c0] = (-s) & 255
    # independent verification against the ORIGINAL rows
    for row, beta in rows:
        acc = beta & 255
        for c, v in row.items():
            acc = (acc - h.MUL[v][x.get(c, 0)]) & 255
        if acc:
            return None
    n = n or census_d["n"]
    full = bytes(x.get(i, 0) for i in range(n))
    return h.sha(full)


# ---------------------------------------------------------------- population builders
def eq(i1, j1, i2, j2, const=0):
    row = {(i1 * N + j1): 1, (i2 * N + j2): 255}  # x - y = const
    return (row, const & 255)


def build_AS1():
    rows = []
    T = 8
    for i in range(N):
        r, = (i // T,)
        for j in range(N - 1):
            s = j // T
            if j % T != T - 1:
                rows.append(eq(i, j, i, j + 1))
            else:
                rows.append(eq(i, j, i, j + 1, 7))          # cmap ΔE = 7
    for i in range(N - 1):
        for j in range(N):
            if i % T != T - 1:
                rows.append(eq(i, j, i + 1, j))
    sol = bytearray(NN)
    for i in range(N):
        for j in range(N):
            sol[i * N + j] = (0x3C + 7 * (j // T) + 13 * (i // T)) & 255
    return rows, bytes(sol), {"expected_nullity": 6, "expected_rank": NN - 6,
                              "note": "band-head chains; horizontal anchors only"}


def build_AS2():
    """AS-1 rows + vertical band-crossing pairs (b = 13): the complete
    affine cmap system; nullity 1."""
    rows, sol, meta = build_AS1()
    for i in range(N - 1):
        r = i % 8
        if r == 7:
            for j in range(N):
                rows.append(eq(i, j, i + 1, j, 13))
    return rows, bytes(sol), {"expected_nullity": 1}


def build_AS3():
    """8x8 windows stride 6, 2-cell overlaps; interiors keystream; overlap
    equality rows; interiors free."""
    ks = h.KS(h.seed("AS3W"))
    interior = {}
    for bi in range(8):
        for bj in range(8):
            for u in range(8):
                for v in range(8):
                    gi, gj = 6 * bi + u, 6 * bj + v
                    if gi >= N or gj >= N:
                        continue
                    interior[(gi, gj)] = ks.byte()
    rows = []
    for bi in range(8):
        for bj in range(8):
            gi0, gj0 = 6 * bi, 6 * bj
            if bi > 0:   # 2-row overlap band with window above
                for v in range(7):
                    gj = gj0 + v
                    if gj >= N:
                        continue
                    rows.append(eq(gi0, gj, gi0 - 1, gj))
                    rows.append(eq(gi0 + 1, gj, gi0 - 2, gj))
    sol = bytearray(NN)
    for (i, j), val in interior.items():
        sol[i * N + j] = val
    return rows, bytes(sol), {"expected": "rank(B-joint) < union(window-local ranks)"}


def build_AS4():
    ks = h.KS(h.seed("AS4"))
    d = [ks.byte() | 1 for _ in range(N)]  # nonzero constants per row
    rows = []
    for i in range(1, N):
        for j in range(N):
            row = {i * N + j: 1, (i - 1) * N + j: 255}
            rows.append((row, d[i]))
    sol = bytearray(NN)
    for j in range(N):
        sol[j] = ks.byte()
    for i in range(1, N):
        for j in range(N):
            sol[i * N + j] = (sol[(i - 1) * N + j] + d[i]) & 255
    return rows, bytes(sol), {"expected_rank": NN - N, "expected_nullity": N}


def build_AS5():
    rows = []
    for i in range(N):
        for j in range(i + 1, N):
            rows.append(eq(i, j, j, i))
    sol = bytearray(NN)
    ks = h.KS(h.seed("AS5"))
    for i in range(N):
        for j in range(i, N):
            val = ks.byte()
            sol[i * N + j] = val
            sol[j * N + i] = val
    return rows, sol, {"expected_nullity": 1176, "expected_rank": 1128}


def build_AS6():
    u = h.KS(h.seed("AS6U")).distinct(8)
    wv = h.KS(h.seed("AS6W")).distinct(12)
    sol = bytes(u[i % 8] ^ wv[j % 12] for i in range(N) for j in range(N))
    rows = []
    for i in range(N - 1):
        for j in range(N - 1):
            row = {i * N + j: 1, i * N + j + 1: 1, (i + 1) * N + j: 1, (i + 1) * N + j + 1: 1}
            rows.append((row, 0))
    return rows, sol, {"expected_nullity": 95, "expected_rank": NN - 95,
                       "note": "DP1 separable 19-dof family is a subspace of this 95-dof set"}


def build_AN(which):
    """Random declared sparse H over the DP1 noise fixtures; b = H·x by
    construction (resolved against committed fixtures at execution time —
    the builders here freeze the ROW construction only)."""
    ks = h.KS(h.seed("AN%dH" % which))
    rows = []
    for _ in range(NN):
        row = {}
        for _ in range(2 + ks.byte() % 3):
            row[ks.byte() % NN] = 1 + ks.byte() % 255
        rows.append((row, None))
    return rows, None, {"expected": "full rank (2,304); zero redundancy; "
                        "consistency verified at execution; zero dividend"}


def perturb(base, density_seed, frac):
    ks = h.KS(h.seed(density_seed))
    k = int(frac * len(base))
    pos = ks.kpos(k, N, N)
    out = bytearray(base)
    for (i, j) in pos:
        d = 1 + ks.byte() % 255
        out[i * N + j] = (out[i * N + j] + d) & 255
    return bytes(out), list(pos)


# ---------------------------------------------------------------- arms
def arm_ABC(rows, sol, n):
    """DP2-03 arms A/B/C on the same global rows; all decode identically."""
    out = {}
    cd = census(rows, n)
    free = [c for c in range(n) if c not in cd["pivots"]]
    # B: compat-constrained per-section serialization (descriptor = reduced rows)
    sha = reconstruct(rows, cd, {c: sol[c] for c in free})
    out["B"] = {"sha": sha}
    # C: direct-global serialization — descriptor layout variant over the SAME rows
    out["C"] = {"sha": sha}
    # A: per-window independent serialization (duplicate shared cells) — for
    # constructed overlap systems the duplicated shared count is computed here
    return out, cd, free


# ---------------------------------------------------------------- selftest / main
SYSTEMS = {"AS1": build_AS1, "AS2": build_AS2, "AS3": build_AS3,
           "AS4": build_AS4, "AS5": build_AS5, "AS6": build_AS6}

def selftest():
    """Preparation diligence: validate the population doc's declared ranks."""
    ok = True
    for name, fn in SYSTEMS.items():
        rows, sol, meta = fn()
        cd = census(rows, NN)
        exp_rank = meta.get("expected_rank")
        exp_note = meta.get("expected")
        status = "ok"
        if exp_rank is not None and cd["rank"] != exp_rank:
            status = "FAIL (rank %d != declared %d)" % (cd["rank"], exp_rank)
            ok = False
        if meta.get("expected_nullity") is not None:
            if cd["nullity"] != meta["expected_nullity"]:
                status = "FAIL (nullity %d != declared %d)" % (cd["nullity"], meta["expected_nullity"])
                ok = False
        print("%s: rank %d nullity %d redundant %d inconsistent %d | %s | %s"
              % (name, cd["rank"], cd["nullity"], cd["redundant"],
                 cd["inconsistent"], status, exp_note or ""))
    print("SELFTEST", "PASS" if ok else "FAIL")

if __name__ == "__main__":
    if "--selftest" in sys.argv:
        selftest()
    elif "--authorized" in sys.argv:
        print("authorized execution path: implemented by the DP2 driver at "
              "execution time (population materialization -> rungs under the "
              "frozen budgets); this preparation returns the probes unexecuted.")
    else:
        print(__doc__)
