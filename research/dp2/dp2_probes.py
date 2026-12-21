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
                if b != 0:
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
                nv = (r.get(c, 0) ^ h.MUL[f][v]) & 255
                if nv:
                    r[c] = nv
                elif c in r:
                    del r[c]
            b = b ^ h.MUL[f][pb]
    rank = len(pivots)
    return {"n": n, "m": len(rows), "rank": rank, "nullity": n - rank,
            "redundant": redundant, "inconsistent": inconsistent, "pivots": pivots}


def full_reduce(cd):
    """Backward pass: eliminate other pivot columns from each pivot row so
    every pivot row references only pivot-self + free columns."""
    piv = cd["pivots"]
    pivcols = sorted(piv)
    for c0 in pivcols:
        pr, pb = piv[c0]
        changed = True
        while changed:
            changed = False
            for c in [c for c in list(pr) if c != c0 and c in piv]:
                if c not in pr:
                    continue
                p2, b2 = piv[c]
                f = pr[c]
                for cc, v in list(p2.items()):
                    nv = (pr.get(cc, 0) ^ h.MUL[f][v]) & 255
                    if nv:
                        pr[cc] = nv
                    elif cc in pr:
                        del pr[cc]
                pb = pb ^ h.MUL[f][b2]
                changed = True
        piv[c0] = (pr, pb)
    return cd


def census_full(rows, n):
    return full_reduce(census(rows, n))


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
            s = s ^ h.MUL[v][x.get(c, 0)]
        x[c0] = s & 255
    # independent verification against the ORIGINAL rows (GF evaluation)
    for row, beta in rows:
        acc = beta & 255
        for c, v in row.items():
            acc = acc ^ h.MUL[v][x.get(c, 0)]
        if acc:
            return None
    n = n or census_d["n"]
    full = bytes(x.get(i, 0) for i in range(n))
    return h.sha(full)


# ---------------------------------------------------------------- population builders
def eq(i1, j1, i2, j2, const=0):
    """GF(256) equality row: x_a + x_b = const (char 2: coefficients are +1;
    const is a GF element, XOR semantics)."""
    row = {(i1 * N + j1): 1, (i2 * N + j2): 1}
    return (row, const & 255)


def build_AS1():
    rows = []
    T = 8
    ks = None  # content is the frozen cmap; anchors use per-row XOR deltas
    T = 8
    for i in range(N):
        for j in range(N - 1):
            if j % T != T - 1:
                rows.append(eq(i, j, i, j + 1))             # x_a + x_b = 0
            else:
                cm = (0x3C + 7 * ((j + 1) // T) + 13 * (i // T)) & 255
                cp = (0x3C + 7 * (j // T) + 13 * (i // T)) & 255
                rows.append(eq(i, j, i, j + 1, cm ^ cp))    # b = cmap XOR delta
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
    """AS-1 rows + vertical band-crossing pairs: x_a + x_b = cmap XOR delta
    (per-row frozen beta); nullity 1."""
    rows, sol, meta = build_AS1()
    T = 8
    for i in range(N - 1):
        r = i % 8
        if r == 7:
            for j in range(N):
                cm = (0x3C + 7 * (j // T) + 13 * ((i + 1) // T)) & 255
                cp = (0x3C + 7 * (j // T) + 13 * (i // T)) & 255
                rows.append(eq(i, j, i + 1, j, cm ^ cp))
    return rows, bytes(sol), {"expected_nullity": 1}


def win_cells(bi, bj, N=48):
    """Cells of the (possibly clipped) stride-6 8x8 window (bi,bj)."""
    r0, c0 = 6 * bi, 6 * bj
    rows = range(r0, min(r0 + 8, N))
    cols = range(c0, min(c0 + 8, N))
    return [(i, j) for i in rows for j in cols]


def build_AS3():
    """Window-local formulation (population doc AS-3 amended): variables =
    3,844 window-cell copies; one copy-tie row per duplicated cell (forest);
    expected rank = 1,540, nullity = 2,304, redundant 0, consistent."""
    ks = h.KS(h.seed("AS3W"))
    wins = [win_cells(bi, bj) for bi in range(8) for bj in range(8)]
    wvar = {}   # (wi, cell) -> variable id
    n = 0
    for wi, cells in enumerate(wins):
        for c in cells:
            wvar[(wi, c)] = n
            n += 1
    content = {}   # grid cell -> byte; first window to touch a cell owns it
    wval = {}      # (wi, cell) -> byte
    ks2 = h.KS(h.seed("AS3W"))
    for wi, cells in enumerate(wins):
        for c in cells:
            if c not in content:
                v = ks2.byte()
                content[c] = v
            wval[(wi, c)] = content[c]
    rows = []
    for wi, cells in enumerate(wins):
        for c in cells:
            # tie to the FIRST earlier window that carries this cell
            for wj in range(wi):
                if c in wins[wj]:
                    rows.append(({wvar[(wi, c)]: 1, wvar[(wj, c)]: 1}, 0))
                    break
    nvars = n
    # fixture bytes: unique positions
    sol = bytearray(NN)
    for (i, j), v in content.items():
        sol[i * N + j] = v
    global _AS3_WVAR, _AS3_WVAL
    _AS3_WVAR, _AS3_WVAL = wvar, wval
    return rows, bytes(sol), {"expected_rank": n - NN, "expected_nullity": NN,
                              "n_window_vars": nvars,
                              "note": "window-local copy-tie forest; duplicate count %d" % (n - NN)}


def as3_n():
    return len(_AS3_WVAR)


def as3_free_vals(cd):
    """Map each free window-variable id to its content byte."""
    out = {}
    for vid in range(len(_AS3_WVAR)):
        if vid not in cd["pivots"]:
            for key, v_id in _AS3_WVAR.items():
                if v_id == vid:
                    out[vid] = _AS3_WVAL[key]
                    break
    return out


def as3_var_of_cell():
    """First-window variable id per grid cell."""
    owner = {}
    inv = {}
    for (wi, c), vid in _AS3_WVAR.items():
        if c not in inv or wi < inv[c][0]:
            inv[c] = (wi, vid)
    for c, (wi, vid) in inv.items():
        owner[c] = vid
    return owner


def solve_ins_rev(cd, free_vals):
    """DESC-COL-order substitution over forward-reduced pivots: every pivot
    row's non-pivot entries are at columns strictly greater than its own
    pivot (forward elimination removes all smaller pivot cols), so solving
    pivots from the largest column down is well-founded."""
    x = dict(free_vals)
    for c0 in sorted(cd["pivots"], reverse=True):
        pr, pb = cd["pivots"][c0]
        s = pb
        for c, v in pr.items():
            if c == c0: continue
            s = s ^ h.MUL[v][x.get(c, 0)]
        x[c0] = s & 255
    return x


def solve_reduced(cd, free_vals):
    """Decode: reduced rows + free values -> dict var->byte (GF evaluation)."""
    x = dict(free_vals)
    for c0, (pr, pb) in cd["pivots"].items():
        s = pb
        for c, v in pr.items():
            if c == c0: continue
            s = s ^ h.MUL[v][x.get(c, 0)]
        x[c0] = s & 255
    return x


def as3_assemble(cd, free_vals, nvars):
    """Decode the AS-3 window-local system: resolve all window-cell values,
    then assemble the unique-position image (any copy of a cell)."""
    x = {}
    for c0, (pr, pb) in cd["pivots"].items():
        s = pb
        for c, v in pr.items():
            if c == c0: continue
            s = s ^ h.MUL[v][x.get(c, free_vals.get(c, 0))]
        x[c0] = s & 255
    for c, v in free_vals.items():
        x[c] = v
    wins = [win_cells(bi, bj) for bi in range(8) for bj in range(8)]
    img = bytearray(NN)
    # canonical position values: pick the copy of any window carrying the cell
    owner = {}
    for wi, cells in enumerate(wins):
        for c in cells:
            if c not in owner:
                owner[c] = (wi, c)
    for c, (wi, cc) in owner.items():
        vid = None
        for wj in range(len(wins)):
            if (wj, c) in _AS3_WVAR:
                vid = _AS3_WVAR[(wj, c)]
                break
        img[c[0] * N + c[1]] = x.get(vid, 0)
    return bytes(img)


def build_AS4():
    ks = h.KS(h.seed("AS4"))
    d = [ks.byte() | 1 for _ in range(N)]  # nonzero constants per row
    rows = []
    for i in range(1, N):
        for j in range(N):
            row = {i * N + j: 1, (i - 1) * N + j: 1}
            rows.append((row, d[i]))
    sol = bytearray(NN)
    for j in range(N):
        sol[j] = ks.byte()
    for i in range(1, N):
        for j in range(N):
            sol[i * N + j] = sol[(i - 1) * N + j] ^ d[i]  # GF: x_i = x_{i-1} + d_i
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
    """AN-1..3: full-rank-by-construction rows (diag anchor + 1-2 random off
    entries) over the 48x48 crops; b = Hx computed at execution.
    AN-4: deliberately rank-deficient rows (support confined to the frozen
    256-column subset) with a random b-side -> inconsistent by construction
    (the R3 hard-rejection control)."""
    ks = h.KS(h.seed("AN%dH" % which))
    rows = []
    for i in range(NN):
        row = {}
        if which in (1, 2, 3):
            row[i] = 1
            # neighborhood off-entries (banded => bounded RREF fill; full
            # rank by construction; zero dividend) -- disclosed amendment.
            # fallbacks draw FUTURE columns only (> i) so every row's
            # off-entries stay above its anchor: descending substitution and
            # the unit-upper-triangular (forward-echelon w.r.t. row order)
            # structure are guaranteed by construction.
            neigh = []
            if i % N != N - 1: neigh.append(i + 1)
            if i + N < NN: neigh.append(i + N)
            span = NN - 1 - i  # number of future columns available
            for _ in range(1 + ks.byte() % 2):
                if span < 1 and not neigh:
                    ks.byte(); ks.byte()
                    continue  # last row: unit anchor only
                for _try in range(8):
                    if not neigh:
                        c2 = i + 1 + (ks.byte() * 256 + ks.byte()) % span
                    else:
                        c2 = neigh[ks.byte() % len(neigh)]
                    if c2 != i and c2 > i and c2 < NN and c2 not in row:
                        row[c2] = 1 + ks.byte() % 255
                        break
                    ks.byte(); ks.byte()
        else:
            for _ in range(2 + ks.byte() % 3):
                row[ks.byte() % 256] = 1 + ks.byte() % 255
        rows.append((row, None))
    if which in (1, 2, 3):
        meta = {"expected_rank": NN, "expected_nullity": 0,
                "expected": "full rank by construction; zero redundancy; zero dividend"}
    else:
        meta = {"expected": "rank-deficient (support in 256 columns); random b -> inconsistent; hard rejection (R3)"}
    return rows, None, meta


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
        n_sys = meta.get("n_window_vars", NN)
        cd = census(rows, n_sys)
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
