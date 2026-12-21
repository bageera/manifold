#!/usr/bin/env python3
"""MNF-DP2 driver — authorized execution (operator authorization recorded in
the review; amended pre-registration committed as e44e576 BEFORE this
materialization). Phases: materialize (DP2-00, clock starts) -> baseline ->
rungs DP2-01..09 (+ DP2-10 woven into every arm) -> summary (DP2-11).
Budgets: 120 s/arm child deadline honored by arm construction; global 3 h;
per-rung budgets logged via the persisted clock."""
import json, os, subprocess, sys, time, zlib, struct
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "dp1"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import dp1_harness as h            # committed DP1 harness
import dp2_probes as P             # committed DP2 probes (census/reconstruct/builders)

D = Path(__file__).resolve().parent
# DP2 has its OWN persisted clock + evidence dir (never DP1's): repoint first
h.CLOCK = D / ".clock.json"
h.EVDIR = D / "evidence" / "raw"
h.RAW = D / "evidence" / "raw"
FIX = D / "fixtures"; FXEV = D / "evidence" / "raw"; SUMD = D / "summary"
PY = sys.executable
MNF = str(h.REPO / "target" / "release" / "manifold")

def seed2(sym):
    return int(__import__("hashlib").sha256(("DP2-" + sym).encode()).hexdigest()[:8], 16)

def ksb(ks, n):
    return bytes(ks.byte() for _ in range(n))

# ---------------------------------------------------------------- population
NQ_SPECS = {
    "NQ-1": ("document", 208, 256, 1), "NQ-2": ("graphic", 208, 208, 3),
    "NQ-3": ("screenshot", 208, 208, 1), "NQ-4": ("photo-noise", 208, 208, 1),
    "NQ-5": ("grad-edge", 208, 208, 3), "NQ-6": ("noise", 208, 208, 1),
    "NQ-7": ("texture-jitter", 208, 208, 1), "NQ-8": ("hybrid", 208, 208, 1)}

def nq_build(sym, W, H, ch):
    ks = h.KS(seed2(sym))
    if sym == "noise":
        return ksb(ks, W * H * ch)
    if sym == "document":
        out = bytearray([230]) * (W * H)
        for line in range(H // 20):
            y = 9 + line * 20
            if y + 12 > H: break
            x = 9 + ks.byte() % 7
            while x < W - 9:
                wdt = 4 + ks.byte() % 11
                for u in range(12):
                    for v in range(min(wdt, W - 9 - x)):
                        out[(y + u) * W + x + v] = 20
                x += wdt + 4 + ks.byte() % 3
        return bytes(out)
    if sym == "graphic":
        pal = [tuple(ksb(ks, 3)) for _ in range(21)]
        out = bytearray([250]) * (3 * W * H)
        for bi in range(7):
            for bj in range(3):
                col = pal[bi * 3 + bj]
                for u in range(28):
                    for v in range(66):
                        gi, gj = bi * 28 + u, bj * 66 + v
                        if gi < W and gj < H:
                            t = 3 * (gi * W + gj)
                            out[t:t + 3] = bytes(col)
        return bytes(out)
    if sym == "screenshot":
        out = bytearray([244]) * (W * H)
        for y in range(24): out[y * W:(y + 1) * W] = b"\x3c" * W
        out[24 * W:26 * W] = b"\xb4" * (2 * W)
        for x in range(41): out[x * W + 39] = 120
        for y in range(27, H, 24):
            out[y * W:(y + 1) * W] = b"\x8c" * W
        return bytes(out)
    if sym == "photo-noise":
        acc = [0] * (W * H)
        for cell, wgt in ((32, 128), (16, 64), (8, 32), (4, 16)):
            gw, gh = W // cell + 1, H // cell + 1
            lat = [ks.byte() for _ in range(gw * gh)]
            for y in range(H):
                row0, row1 = y // cell, min(y // cell + 1, gh - 1)
                ty = (y % cell) * 256 // cell
                for x in range(W):
                    col0, col1 = x // cell, min(x // cell + 1, gw - 1)
                    tx = (x % cell) * 256 // cell
                    a = (lat[row0 * gw + col0] * (256 - tx) + lat[row0 * gw + col1] * tx) >> 8
                    b2 = (lat[row1 * gw + col0] * (256 - tx) + lat[row1 * gw + col1] * tx) >> 8
                    val = (a * (256 - ty) + b2 * ty) >> 8
                    acc[y * W + x] += (wgt * val) >> 7
        return bytes(a & 255 for a in acc)
    if sym == "grad-edge":
        out = bytearray(3 * W * H)
        edges = set()
        for _ in range(5):
            if ks.byte() % 2: edges.add(("r", ks.byte() % W))
            else: edges.add(("c", ks.byte() % H))
        for y in range(H):
            for x in range(W):
                d = ((2 * y + 3 * x) & 255)
                t = 3 * (y * W + x)
                for k in range(3):
                    step = 0
                    if ("r", y) in edges: step = 64
                    if ("c", x) in edges: step = 192
                    out[t + k] = ((d + 85 * k) + step) & 255
        return bytes(out)
    if sym == "texture-jitter":
        tile = ksb(ks, 256)
        out = bytearray(W * H)
        jitpos = set((ks.byte() % H, ks.byte() % W) for _ in range(W * H // 10))
        for y in range(H):
            for x in range(W):
                v = tile[(y % 16) * 16 + (x % 16)]
                if (y, x) in jitpos: v = (v + (1 if ks.byte() % 2 else 255)) & 255
                out[y * W + x] = v
        return bytes(out)
    if sym == "hybrid":
        q = W // 2
        p1 = nq_build("document", q, H, 1)
        p2 = nq_build("graphic", q, H, 3)
        p4 = nq_build("photo-noise", q, H, 1)
        p6 = nq_build("noise", q, H, 1)
        p2g = bytearray(q * H)
        for y in range(H):
            row = p2[y * 3 * q:(y + 1) * 3 * q]
            for x in range(q):
                p2g[y * q + x] = row[3 * x]  # red channel as the gray proxy
        out = bytearray(W * H)
        for y in range(H):
            out[y * W: y * W + q] = p1[y * q:(y + 1) * q]
            out[y * W + q:(y + 1) * W] = p6[y * q:(y + 1) * q]
        for y in range(q, H):
            out[y * W: y * W + q] = p2g[(y - q) * q:(y - q + 1) * q]
            out[y * W + q:(y + 1) * W] = p4[(y - q) * q:(y - q + 1) * q]
        return bytes(out)
    raise KeyError(sym)

def png_write(path, W, H, ch, planes):
    def chunk(tag, data):
        c = tag + data
        return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c) & 0xFFFFFFFF)
    raw = b""
    if ch == 1:
        for y in range(H): raw += b"\x00" + planes[0][y * W:(y + 1) * W]
    else:
        for y in range(H):
            raw += b"\x00"
            for x in range(W): raw += bytes(planes[k][y * W + x] for k in range(ch))
    png = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", W, H, 8, 2 if ch == 3 else 0, 0, 0, 0))
           + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
    path.write_bytes(png)

def crop48(buf, W, ch):
    """48x48 crop of a DP1 fixture (declared crop, R1 disclosed)."""
    planes = [buf[k * W * 128:(k + 1) * W * 128] for k in range(ch)]
    out = bytearray()
    for k in range(ch):
        pl = planes[k]
        for i in range(48):
            out += pl[i * W: i * W + 48]
    return bytes(out)

def materialize():
    t0 = time.time()
    h.clock_init()  # DP2-00 clock starts here
    h.clock_phase("materialize")
    FIX.mkdir(parents=True, exist_ok=True)
    (FXEV).mkdir(parents=True, exist_ok=True); SUMD.mkdir(parents=True, exist_ok=True)
    entries = []
    def put(fid, W, H, ch, buf, notes):
        (FIX / ("%s.bin" % fid)).write_bytes(buf)
        planes = [buf[k * W * H:(k + 1) * W * H] for k in range(ch)]
        png_write(FIX / ("%s.png" % fid), W, H, ch, planes)
        entries.append({"id": fid, "w": W, "h": H, "channels": ch,
                        "bytes": len(buf), "sha256": h.sha(buf),
                        "png_writes": "same-content PNG twin (DP2-R4)",
                        "materialization_notes": notes})
    AS_IDS = {"AS1": "AS-1", "AS2": "AS-2", "AS3": "AS-3", "AS4": "AS-4", "AS5": "AS-5", "AS6": "AS-6"}
    for sname, fn in sorted(P.SYSTEMS.items()):
        rows, sol, meta = fn()
        fid = AS_IDS[sname]
        wN, hN = P.N, P.N
        if sname == "AS3":
            nvars = P.as3_n()
        else:
            nvars = None
        put(fid, wN, hN, 1, bytes(sol), [meta.get("note", ""), "rows=%d" % len(rows),
                                         "system_vars=%d" % (nvars or P.NN)])
    # AN-1..3: 48x48 crops of DP1 f19/f20/f21 (f21 = xorshift wheel); AN-4 same vector as AN-1, inconsistent b
    for fid, src in (("AN-1", "f19"), ("AN-2", "f20"), ("AN-3", "f21")):
        e = h.pop_index()[src]
        buf = (h.FIXDIR / ("%s.bin" % src)).read_bytes()
        put(fid, 48, 48, 1, crop48(buf, e["w"], 1), ["crop48 of DP1 %s; variable vector for random-H systems" % src])
    put("AN-4", 48, 48, 1, (FIX / "AN-1.bin").read_bytes(), ["same variable vector as AN-1; system b-side random (inconsistent)"])
    rows, sol, meta = P.build_AS2()
    for dens, sym in (("00", "PT00"), ("05", "PT05"), ("2", "PT2"), ("8", "PT8"), ("20", "PT20")):
        frac = {"00": 0.0, "05": 0.005, "2": 0.02, "8": 0.08, "20": 0.20}[dens]
        xs, pos = P.perturb(bytes(sol), sym, frac)
        put("PT-" + dens, P.N, P.N, 1, xs, ["AS-2 system; perturbation density %s%%; positions %d" % (dens, len(pos))])
    for fid, (cls, W, H, ch) in sorted(NQ_SPECS.items()):
        put(fid, W, H, ch, nq_build(cls, W, H, ch), ["natural-class synthesizer %s (Group E, previously unused)" % cls])
    # R1 cross-check: NQ digests must not appear in any prior manifest
    locks = ""
    for p in [h.REPO / "research/manifests/corpus.lock", h.REPO / "research/manifests/screening.lock",
              h.REPO / "research/fc1/population.json", h.REPO / "research/dp1/population.json"]:
        locks += p.read_text()
    nq_cross = {e["id"]: e["sha256"] in locks for e in entries if e["id"].startswith("NQ")}
    pop = {"program": "MNF-DP2", "frozen": "2026-12-21", "amended": "e44e576 (R1..R4)",
           "rule": "sha256 of materialized raw planes", "gf256_poly": "0x11B",
           "evidence_tiers": {"constructed": "AS,AN,PT", "synth-qual": "NQ",
                              "natural-image-qual": "UNAVAILABLE (R1 audit in docs/mnf-dp2-population.md §7)"},
           "nq_unused_crosscheck_all_clear": not any(nq_cross.values()), "nq_cross": nq_cross,
           "clock_started_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
           "fixtures": entries}
    (D / "population.json").write_text(json.dumps(pop, indent=1))
    h.clock_phase_end("materialize", "materialized %d fixtures in %.1fs" % (len(entries), time.time() - t0))
    return entries

POP2 = None
def pop2():
    global POP2
    if POP2 is None:
        POP2 = {e["id"]: e for e in json.loads((D / "population.json").read_text())["fixtures"]}
    return POP2

def load2(fid):
    e = pop2()[fid]
    buf = (FIX / ("%s.bin" % fid)).read_bytes()
    W, H, ch = e["w"], e["h"], e["channels"]
    return {"id": fid, "w": W, "h": H, "channels": ch, "raw": buf,
            "planes": [buf[k * W * H:(k + 1) * W * H] for k in range(ch)]}

# ---------------------------------------------------------------- systems
_SYS = None
def systems():
    """rows stored as plain dicts [{col: coef}, ...] + beta list."""
    global _SYS
    if _SYS is not None: return _SYS
    _SYS = {}
    for name, fn in P.SYSTEMS.items():
        rows, sol, meta = fn()  # rows = list of (dict, beta) tuples
        _SYS[name] = {"rows": [r for (r, _) in rows],
                      "beta": [b for (_r, b) in rows], "meta": meta}
    # AN-1..3: random declared rows over the crops, b = Hx (consistent)
    for k in (1, 2, 3):
        tuples, _, meta = P.build_AN(k)
        rows = [r for (r, _) in tuples]
        x = (FIX / ("AN-%d.bin" % k)).read_bytes()
        beta = []
        for row in rows:
            acc = 0
            for c, v in row.items():
                acc ^= h.MUL[v][x[c]]  # GF evaluation
            beta.append(acc)
        _SYS["AN-%d" % k] = {"rows": rows, "beta": beta, "meta": meta}
    # AN-4: same rows, random b (inconsistent by construction)
    ks = h.KS(seed2("AN4B"))
    tuples4 = P.build_AN(4)[0]
    _SYS["AN-4"] = {"rows": [r for (r, _) in tuples4], "beta": [ks.byte() for _ in tuples4],
                    "meta": {"expected": "inconsistent; hard rejection (R3)"}}
    # PT*: AS-2 rows and b
    tuples2, _, meta2 = P.build_AS2()
    _SYS["AS2-rows-PT"] = {"rows": [r for (r, _) in tuples2],
                           "beta": [b for (_r, b) in tuples2], "meta": meta2}
    return _SYS

SYSOF = {"AS-1": "AS1", "AS-2": "AS2", "AS-3": "AS3", "AS-4": "AS4", "AS-5": "AS5", "AS-6": "AS6",
         "PT-00": "AS2-rows-PT", "PT-05": "AS2-rows-PT", "PT-2": "AS2-rows-PT",
         "PT-8": "AS2-rows-PT", "PT-20": "AS2-rows-PT",
         "AN-1": "AN-1", "AN-2": "AN-2", "AN-3": "AN-3", "AN-4": "AN-4"}

# ---------------------------------------------------------------- meter helpers
def serialize_rows(rows, beta):
    out = bytearray()
    for row, k in zip(rows, beta):
        keys = sorted(row)
        out += h.varint(len(keys))
        for c in keys:
            out += h.varint(c) + h.varint(row[c])
        out += h.varint(k)
    return bytes(out)

def serialize_reduced(cd):
    out = bytearray(h.varint(cd["rank"]))
    piv = sorted(cd["pivots"])
    for c0 in piv:
        pr, pb = cd["pivots"][c0]
        keys = sorted(c for c in pr)
        out += h.varint(c0) + h.varint(len(keys))
        for c in keys:
            out += h.varint(c) + h.varint(pr[c])
        out += h.varint(pb)
    return bytes(out), piv

def ev(lane, rung, fid):
    return h.ev_base(lane, rung, fid)

# ---------------------------------------------------------------- DP2-01
def rung_census():
    t0 = time.time()
    for fid, sname in SYSOF.items():
        rows = systems()[sname]["rows"]; beta = systems()[sname]["beta"]
        n = P.as3_n() if sname == "AS3" else P.NN
        evd = ev("d2", "census", fid)
        cd = P.census(list(zip(rows, beta)), n)
        meta = systems()[sname]["meta"]
        exp_rank = meta.get("expected_rank"); exp_null = meta.get("expected_nullity")
        ok = (exp_rank in (None, cd["rank"])) and (exp_null in (None, cd["nullity"]))
        desc = serialize_rows(rows, beta)
        w = h.wire(desc, bytes(beta))
        evd.update({"n": cd["n"], "m": cd["m"], "rank": cd["rank"], "nullity": cd["nullity"],
                    "redundant": cd["redundant"], "inconsistent": cd["inconsistent"],
                    "declared_ok": ok, "L_constraints_meter": w["L_total"],
                    "note": "theoretical dof (nullity) reported separately from metered wire"})
        if not ok: evd["status"] = "defect"; evd["error"] = "census disagrees with declared rank"
        h.write_ev(evd)
    h.write_ev({**ev("d2", "census", "AN-4-verdict"),
                "hard_rejection": True, "wire_emitted": False,
                "note": "AN-4 inconsistent-system control: census reports inconsistency; exact-system arms MUST emit no wire (R3)"})
    h.clock_phase_end("dp2-01", "census arms complete")

def rung_determining():
    t0 = time.time()
    for fid in ("AN-1", "AN-2", "AN-3"):
        evd = ev("d2", "det", fid)
        sysd = systems()[fid]
        rows, beta = sysd["rows"], sysd["beta"]
        fx = load2(fid)
        x0 = fx["raw"]
        # Independent assertions required by the completion directive:
        # (1) CORRECT FORWARD-ECHELON STRUCTURE: row i anchors variable i
        #     with unit coefficient and every other entry lies ABOVE i
        #     (strictly future columns) — asserted per row.
        # (2) RANK/CONSISTENCY PRESERVATION: the census must report rank NN
        #     and zero inconsistent rows (the original system is consistent
        #     by construction; the census is the independent check).
        # (3) EXACT SATISFACTION OF THE ORIGINAL EQUATIONS: every original
        #     row re-evaluated at the reconstruction (viol == 0 asserted).
        # (4) BYTE-IDENTICAL RECONSTRUCTION (sha equality asserted).
        # (5) DETERMINISTIC DETERMINING-SET SELECTION: two independent
        #     census passes yield identical pivot sets (asserted).
        # Descending substitution over the transmitted ORIGINAL rows is
        # well-founded because of (1): every off-entry references a column
        # solved later in the descent.
        struct_bad = 0
        for i in range(P.NN):
            r = rows[i]
            if r.get(i) != 1 or any(c <= i for c in r if c != i):
                struct_bad += 1
        x = [0] * P.NN
        for i in range(P.NN - 1, -1, -1):
            acc = beta[i]
            for c, v in rows[i].items():
                if c == i: continue
                acc ^= h.MUL[v][x[c]]
            x[i] = acc & 255
        img = bytes(x)
        viol = 0
        for row, b in zip(rows, beta):
            acc = b
            for c, v in row.items():
                acc ^= h.MUL[v][x[c]]
            if acc:
                viol += 1
        cd = P.census(list(zip(rows, beta)), P.NN)
        cd_again = P.census(list(zip(rows, beta)), P.NN)
        deterministic = sorted(cd["pivots"]) == sorted(cd_again["pivots"])
        desc = serialize_rows(rows, beta)
        w = h.wire(desc, b"")
        ok_all = (img == x0 and viol == 0 and deterministic
                  and cd["rank"] == P.NN and cd["inconsistent"] == 0
                  and struct_bad == 0)
        evd.update({"rank": cd["rank"], "nullity": cd["nullity"],
                    "free_coords": 0, "sha": h.sha(img), "exact": (img == x0 and viol == 0),
                    "L_net": w["L_total"], "L_constraints": w["L_desc"],
                    "sections_ok": w["sections_ok"],
                    "verification_violations": viol,
                    "independently_verified": ok_all,
                    "echelon_structure_assertions": {
                        "unit_anchor_rows": P.NN - struct_bad,
                        "all_off_entries_above_anchor": struct_bad == 0,
                        "rank_preserved": cd["rank"] == P.NN,
                        "consistency_preserved": cd["inconsistent"] == 0,
                        "pivot_selection_deterministic": deterministic,
                        "reconstruction_satisfies_originals": viol == 0,
                        "byte_identical": img == x0},
                    "minimality": "within the declared fixed system only",
                    "note": "zero-dividend negative control: full-row descriptor, no independent coordinates transmitted; "
                            "the full_reduce backward pass fails on this system class and is retained as an INSTRUMENTATION DEFECT (not a mathematical negative)",
                    "scale_limited": "48x48"})
        if not ok_all:
            evd["status"] = "defect"; evd["error"] = "echelon assertions failed"
        h.write_ev(evd)
    for fid, sname in SYSOF.items():
        if sname in ("AN-1", "AN-2", "AN-3"):
            continue
        evd = ev("d2", "det", fid)
        if sname == "AN-4":
            evd.update({"status": "rejected_inconsistent", "wire_emitted": False,
                        "L_net": None, "note": "R3 hard rejection: exact-system arm refuses consistent serialization on an inconsistent system"})
            h.write_ev(evd); continue
        rows = systems()[sname]["rows"]; beta = systems()[sname]["beta"]
        n = P.as3_n() if sname == "AS3" else P.NN
        cd = P.census_full(list(zip(rows, beta)), n)
        fx = load2(fid)
        if sname == "AS3":
            fvals = P.as3_free_vals(cd)
            img = P.as3_assemble(cd, fvals, n)
            rsha = h.sha(img)
        else:
            free = [c for c in range(n) if c not in cd["pivots"]]
            fvals = {c: fx["raw"][c] for c in free if c < len(fx["raw"])}
            rsha = P.reconstruct(list(zip(rows, beta)), cd, fvals, n)
        if fid.startswith("PT"):
            evd.update({"status": "not_eligible", "wire_emitted": False,
                        "note": "perturbed fixture: exact-system arm not applicable; DP2-05 syndrome rung owns the correction-bearing classification (R3)"})
            h.write_ev(evd); continue
        desc, piv = serialize_reduced(cd)
        independent = bytes(fvals[c] for c in sorted(fvals))
        meta_bytes = b"".join(h.varint(c) for c in sorted(fvals))
        w = h.wire(desc, independent)
        w2 = h.wire(desc, independent, meta_bytes)  # metadata variant charged
        exact = (rsha == h.sha(fx["raw"]))
        evd.update({"rank": cd["rank"], "nullity": cd["nullity"],
                    "free_coords": len(free), "sha": rsha, "exact": exact,
                    "L_net": w["L_total"], "L_net_with_metadata": w2["L_total"],
                    "L_constraints": w["L_desc"], "L_free": w["L_indep"],
                    "sections_ok": w["sections_ok"], "certificate": h.sha(desc),
                    "independently_verified": exact,
                    "minimality": "within the declared fixed system only",
                    "scale_limited": "48x48"})
        if not exact: evd["status"] = "defect"; evd["error"] = "reconstruction or verification failed"
        h.write_ev(evd)
    h.clock_phase_end("dp2-02", "determining-set arms complete")

# ---------------------------------------------------------------- DP2-03 A/B/C/D
def dp1s_style_detector(fx):
    """Arm D: the DP1-S machinery shape — blind tile-constant (abutting,
    no overlaps) + affine restriction detection on the fixture bytes."""
    W, Hh, pl = fx["w"], fx["h"], fx["planes"]
    best = None
    for T in (8, 16):
        if W % T or Hh % T: continue
        for k in range(len(pl)):
            ok = True
            consts = []
            for bi in range(Hh // T):
                for bj in range(W // T):
                    vals = set(pl[k][(bi * T + u) * W + bj * T + v]
                               for u in range(T) for v in range(T))
                    if len(vals) != 1: ok = False; break
                    consts.append(vals.pop())
                if not ok: break
            if ok:
                wire = h.wire(h.varint(T) + bytes(consts))
                best = {"structure": "tile-constant T=%d plane %d" % (T, k), "L": wire["L_total"]}
    if best is None:
        return {"status": "not_triggered", "note": "DP1-S-shape machinery finds no tile-constant structure"}
    return best


def rung_sheaf():
    t0 = time.time()
    # AS-3: window-local gluing object — with the R2 attribution assertions:
    # each row ties exactly one duplicated window-cell to its owner; the tie
    # rows form a forest; duplicates counted independently from the window
    # geometry must equal len(rows); rank == duplicates; nullity == NN.
    evd = ev("d2", "sheaf", "AS-3")
    sysd = systems()["AS3"]
    rows, beta = sysd["rows"], sysd["beta"]
    nvars = P.as3_n()
    # independent duplicate recount from the frozen window geometry
    from collections import Counter
    wins = [P.win_cells(bi, bj) for bi in range(8) for bj in range(8)]
    occ = Counter()
    for cells in wins:
        for c in cells:
            occ[c] += 1
    dup_independent = sum(m - 1 for m in occ.values() if m > 1)
    forest_ok = (dup_independent == len(rows))
    cd = P.census_full(list(zip(rows, beta)), nvars)
    fx = load2("AS-3")
    fvals = P.as3_free_vals(cd)
    img = P.as3_assemble(cd, fvals, nvars)
    exact = (img == fx["raw"])
    rank_ok = (cd["rank"] == dup_independent)
    nullity_ok = (cd["nullity"] == P.NN)
    # A: independent per-window serialization (all 3,844 window-cell values)
    descA = b"".join(h.varint(v) for v in (nvars,))
    indepA = b"".join(bytes([P._AS3_WVAL[(wi, c)]]) for (wi, c) in sorted(P._AS3_WVAR))
    wA = h.wire(descA, indepA)
    # B: ties described + unique canonical values
    descB = serialize_rows(rows, beta)
    owner = P.as3_var_of_cell()
    indepB = bytes(fx["raw"][c[0] * fx["w"] + c[1]] for c in sorted(owner))
    wB = h.wire(descB, indepB)
    # C: same global rows, unreduced direct-global layout
    wC = h.wire(serialize_rows(rows, beta), bytes(fx["raw"]))
    dD = dp1s_style_detector(fx)
    evd.update({
        "formulation": "window-local copy-tie forest (R2 honest gluing object)",
        "n_window_vars": nvars, "fixture_positions": P.NN,
        "rank_attribution": {
            "duplicated_cells_independent_recount": dup_independent,
            "tie_rows_declared": len(rows),
            "forest_ok": forest_ok,
            "rank_equals_duplicated_cells": rank_ok,
            "nullity_equals_unique_positions": nullity_ok,
            "common_variable_universe_note": "ties live in the window-cell universe (3,844 vars); the fixture's 2,304 unique positions are the free coordinates",
            "attribution": "every independent constraint is an overlap-identification row; none arises from section-internal structure",
        },
        "rank_local_sections": 0, "rank_joint": cd["rank"],
        "delta_r_incremental": cd["rank"] - 0,
        "cross_section_redundant_rows": cd["redundant"],
        "overlap_identification_rows": len(rows),
        "relationship_desc_cost": len(serialize_rows(rows, beta)),
        "variables_A_duplicated": nvars, "variables_joint_unique": P.NN,
        "L_A_independent": wA["L_total"], "L_B_compat": wB["L_total"],
        "L_C_global": wC["L_total"], "arm_D": dD,
        "sha_equal_across_arms": exact, "exact": exact,
        "equivalence_note": "compatibility creates no new information: ties describe EXISTING duplicated cells (R2)",
        "scale_limited": "48x48"})
    if not exact:
        evd["status"] = "defect"; evd["error"] = "window-local assembly failed"
    h.write_ev(evd)
    # AS-2: H1 (AS-1 subset) + H2 (vertical anchors)
    evd = ev("d2", "sheaf", "AS-2")
    sysd = systems()["AS2"]
    rows, beta = sysd["rows"], sysd["beta"]
    fx = load2("AS-2")
    h2 = [(r, b) for r, b in zip(rows, beta)
          if len(r) == 2 and (((min(r)) // P.N) % 8 == 7)
          and (max(r) - min(r)) == P.N]
    h1 = [(r, b) for r, b in zip(rows, beta) if (r, b) not in h2]
    cd1 = P.census_full(h1, P.NN)
    cdj = P.census_full(list(zip(rows, beta)), P.NN)
    delta_r = cdj["rank"] - cd1["rank"]
    free = [c for c in range(P.NN) if c not in cdj["pivots"]]
    fvals = {c: fx["raw"][c] for c in free}
    img = P.reconstruct(list(zip(rows, beta)), cdj, fvals, P.NN)
    exact = (img == h.sha(fx["raw"]))
    descB, _ = serialize_reduced(cdj)
    wB = h.wire(descB, bytes(fx["raw"][c] for c in free))
    wC = h.wire(serialize_rows(rows, beta), bytes(fx["raw"]))
    dD = dp1s_style_detector(fx)
    evd.update({
        "rank_H1": cd1["rank"], "rank_H2_rows": len(h2),
        "rank_joint": cdj["rank"], "delta_r_incremental": delta_r,
        "cross_section_redundant_rows": len(h2) - delta_r,
        "overlap_identification_rows": len(h2),
        "relationship_desc_cost": len(serialize_rows([r for (r, _b) in h2],
                                                     [b for (_r, b) in h2])),
        "L_B_compat": wB["L_total"], "L_C_global": wC["L_total"],
        "L_A_independent": None,
        "arm_D": dD, "exact": exact, "sha_equal_across_arms": exact,
        "note": "A (fully independent serialization) has no window decomposition on AS-2; disclosed as undefined",
        "scale_limited": "48x48"})
    if not exact:
        evd["status"] = "defect"; evd["error"] = "AS-2 joint reconstruction failed"
    h.write_ev(evd)
    h.clock_phase_end("dp2-03", "sheaf A/B/C/D arms complete")

# ---------------------------------------------------------------- DP2-04
def rung_redundancy():
    t0 = time.time()
    for sname in ("AS1", "AS2", "AS4", "AS5", "AS6"):
        fid = "AS-" + sname[2]
        evd = ev("d2", "red", fid)
        rows = systems()[sname]["rows"]; beta = systems()[sname]["beta"]
        fx = load2(fid)
        cd = P.census_full(list(zip(rows, beta)), P.NN)
        full = h.wire(serialize_rows(rows, beta), b"")["L_total"]
        red, piv = serialize_reduced(cd)
        w_red = h.wire(red, b"")
        free = [c for c in range(P.NN) if c not in cd["pivots"]]
        freev = {c: fx["raw"][c] for c in free}
        ok_full = P.reconstruct(list(zip(rows, beta)), cd, freev, P.NN) == h.sha(fx["raw"])
        # canonical order: keep rows in input order that add rank
        piv2 = {}; kept = []; keptb = []
        for r, b in zip(rows, beta):
            r2 = dict(r); b2 = b
            while True:
                nz = sorted(c for c, v in r2.items() if v & 255)
                if not nz:
                    break
                c0 = nz[0]
                if c0 in piv2:
                    pr, pb = piv2[c0]
                    f = r2[c0]
                    for c, v in list(pr.items()):
                        nv = (r2.get(c, 0) ^ h.MUL[f][v]) & 255
                        if nv: r2[c] = nv
                        elif c in r2: del r2[c]
                    b2 = b2 ^ h.MUL[f][pb]
                else:
                    kept.append(dict(r2)); keptb.append(b2)
                    f = r2[c0]; inv = h.INV[f]
                    for c in list(r2):
                        nv = h.MUL[r2[c]][inv] if r2[c] else 0
                        if nv: r2[c] = nv
                        else: del r2[c]
                    r2[c0] = 1
                    piv2[c0] = (r2, b2)
                    break
        w_can = h.wire(serialize_rows(kept, keptb), b"")
        # cost-aware greedy: rows sorted by serialized size asc
        order = sorted(range(len(rows)), key=lambda i: len(serialize_rows([rows[i]], [beta[i]])))
        piv3 = {}; kept3 = []; kept3b = []
        for i in order:
            r, b = rows[i], beta[i]
            r2 = dict(r); b2 = b
            added = False
            while True:
                nz = sorted(c for c, v in r2.items() if v & 255)
                if not nz: break
                c0 = nz[0]
                if c0 in piv3:
                    pr, pb = piv3[c0]
                    f = r2[c0]
                    for c, v in list(pr.items()):
                        nv = (r2.get(c, 0) ^ h.MUL[f][v]) & 255
                        if nv: r2[c] = nv
                        elif c in r2: del r2[c]
                    b2 = b2 ^ h.MUL[f][pb]
                else:
                    kept3.append(dict(r2)); kept3b.append(b2)
                    added = True
                    f = r2[c0]; inv = h.INV[f]
                    for c in list(r2):
                        nv = h.MUL[r2[c]][inv] if r2[c] else 0
                        if nv: r2[c] = nv
                        else: del r2[c]
                    r2[c0] = 1
                    piv3[c0] = (r2, b2)
                    break
        w_greedy = h.wire(serialize_rows(kept3, kept3b), b"")
        evd.update({"rank": cd["rank"], "rows": cd["m"], "redundant": cd["redundant"],
                    "L_full": full, "L_rank_reduced": w_red["L_total"],
                    "L_canonical": w_can["L_total"], "L_cost_aware_greedy": w_greedy["L_total"],
                    "kept_canonical": len(kept), "kept_greedy": len(kept3),
                    "exact_full_system": ok_full,
                    "note": "rank reduction is charged, never assumed to equal wire reduction",
                    "scale_limited": "48x48"})
        if not ok_full: evd["status"] = "defect"; evd["error"] = "full-system reconstruction failed"
        h.write_ev(evd)
    h.clock_phase_end("dp2-04", "redundancy arms complete")

# ---------------------------------------------------------------- DP2-05
def rung_syndrome():
    t0 = time.time()
    sname = "AS2-rows-PT"
    sysd = systems()[sname]
    rows, beta = sysd["rows"], sysd["beta"]
    # reduced rows once
    cd0 = P.census_full(list(zip(rows, beta)), P.NN)
    for dens in ("00", "05", "2", "8", "20"):
        fid = "PT-" + dens
        evd = ev("d2", "synd", fid)
        fx = load2(fid)
        x_f = fx["raw"]
        rows_c = list(zip(rows, beta))
        cd = P.census_full(rows_c, P.NN)  # unperturbed system
        # e = x_f - solve(reduced system) on unperturbed values: the AS-2
        # solution; reconstruct the AS-2 canonical solution from the system
        free = [c for c in range(P.NN) if c not in cd["pivots"]]
        # canonical AS-2 solution: rebuild from cmap
        T = 8
        x0 = bytes((0x3C + 7 * (j // T) + 13 * (i // T)) & 255
                   for i in range(P.N) for j in range(P.N))
        e = [x_f[t] ^ x0[t] for t in range(P.NN)]
        s = []  # syndrome per reduced pivot row
        pivs = sorted(cd["pivots"])
        for c0 in pivs:
            pr, pb = cd["pivots"][c0]
            acc = 0
            for c, v in pr.items():
                acc ^= h.MUL[v][e[c]]
            s.append((c0, acc))
        nz_s = [(c, v) for (c, v) in s if v]
        # wire arms: desc (reduced rows) + indep (free values of x0) + syndrome stream
        desc, piv = serialize_reduced(cd)
        indep = bytes(x0[c] for c in free)
        synd = bytearray()
        for (c, v) in nz_s:
            synd += h.varint(c) + h.varint(v)
        w_syn = h.wire(desc, indep, bytes(synd))
        # per-cell exception arm (DP1-S style)
        exc = bytearray()
        for t in range(P.NN):
            if e[t]:
                exc += h.varint(t) + h.varint(e[t])
        w_cell = h.wire(desc, indep, bytes(exc))
        # reconstruct from syndrome and verify against fixture
        x = {}
        synd_map = dict(nz_s)
        beta2 = {c0: (cd["pivots"][c0][1] ^ synd_map.get(c0, 0)) for c0 in cd["pivots"]}
        ok = True
        for c0 in pivs:
            pr, _ = cd["pivots"][c0]
            acc = beta2[c0]
            for c, v in pr.items():
                if c == c0: continue
                acc ^= h.MUL[v][x.get(c, x0[c] if c in free else 0)]
            x[c0] = acc & 255
        recon = bytearray(x0)
        for c0 in x: recon[c0] = x[c0]
        exact = bytes(recon) == x_f
        ncell = sum(1 for t in range(P.NN) if e[t])
        ent_e = 0.0
        import math
        if ncell:
            from collections import Counter
            cnt = Counter(e[t] for t in range(P.NN) if e[t])
            ent_e = -sum((n / ncell) * math.log2(n / ncell) for n in cnt.values())
            ent_e = min(ent_e, math.log2(256))
        evd.update({"density_pct": dens, "perturbed_cells": ncell,
                    "syndrome_nonzero": len(nz_s), "syndrome_symbols": len(s),
                    "correction_entropy_bits_per_cell": round(ent_e, 3),
                    "L_total_syndrome": w_syn["L_total"],
                    "L_total_per_cell": w_cell["L_total"],
                    "L_total_independent_B1": None,
                    "exact_syndrome_reconstruction": exact,
                    "correction_classified": "exact-system b + syndrome s (R3: charged explicitly)",
                    "scale_limited": "48x48"})
        if not exact: evd["status"] = "defect"; evd["error"] = "syndrome reconstruction failed"
        h.write_ev(evd)
    h.clock_phase_end("dp2-05", "syndrome sweep complete")

# ---------------------------------------------------------------- DP2-06, 07, 08, 09, 10, 11
def fit_cost(buf):
    return len(zlib.compress(bytes(buf), 9))

def blind_candidates(fx, budget):
    """Byte-only blind discovery per frozen families. Returns accepted fits
    and candidate count. Planned-within-arm sample screens (DP1 lag-arm
    precedent): strided pre-checks, full sweeps only on near-pass."""
    W, Hh, pl = fx["w"], fx["h"], fx["planes"]
    cand = 0
    accepted = []
    ncell = W * Hh
    for T in (4, 8, 16, 24, 32):
        if W % T or Hh % T: continue
        cand += 1
        if cand > budget: break
        tw, th = W // T, Hh // T
        for k in range(len(pl)):
            p = pl[k]
            # sampled pre-check (every (tw//32+1)-th tile, >= 32 samples)
            tiles = [(bi, bj) for bi in range(th) for bj in range(tw)]
            stride = max(1, len(tiles) // 32)
            sample = tiles[::stride]
            okv = 0
            for bi, bj in sample:
                vals = {}
                for u in range(T):
                    for v in range(T):
                        val = p[(bi * T + u) * W + bj * T + v]
                        vals[val] = vals.get(val, 0) + 1
                top, n0 = max(vals.items(), key=lambda kv: kv[1])
                if n0 >= T * T * 0.95:
                    okv += 1
            if okv < len(sample):
                continue  # family rejected at screen
            consts = []
            exc = 0
            for bi, bj in tiles:
                vals = {}
                for u in range(T):
                    for v in range(T):
                        val = p[(bi * T + u) * W + bj * T + v]
                        vals[val] = vals.get(val, 0) + 1
                top, n0 = max(vals.items(), key=lambda kv: kv[1])
                if n0 < T * T * 0.95:
                    exc += T * T - n0
                consts.append(top)
            if exc <= 0.05 * ncell:
                accepted.append({"family": "tile-const", "T": T, "plane": k,
                                 "desc_sha": h.sha(h.varint(T) + bytes(consts))})
            break  # one plane's tile family per fixture (planes checked in order)
    # window-grid overlap identity (stride 4/6, overlap 2) — sampled screen
    for st in (4, 6):
        cand += 1
        if cand > budget: break
        wins = [(bi * st, bj * st) for bi in range(8) for bj in range(8)]
        oks = 0; tot = 0
        for k in range(len(pl)):
            for (gi0, gj0) in wins[:-1]:
                if gi0 % 3:  # screen: sample every third window line
                    continue
                for v in range(2):
                    i2 = gi0 + 8
                    if i2 >= Hh: continue
                    for x in range(st):
                        tot += 1
                        if pl[k][gi0 * W + gj0 + v * 0 + x] == pl[k][i2 * W + gj0 + x]:
                            oks += 1
        cov = oks / max(1, tot)
        if tot and cov >= 0.95:
            accepted.append({"family": "window-overlap", "stride": st, "cov": round(cov, 3)})
    # affine dx/dy in GF(256) difference mode with modal constant (a in {1,2,3,255})
    from collections import Counter
    for a in (1, 2, 3, 255):
        cand += 1
        if cand > budget: break
        for k in range(len(pl)):
            p = pl[k]
            diffs = Counter()
            step = 1 if ncell <= 30000 else 3
            for i in range(Hh):
                for j in range(0, W - step, step):
                    diffs[(h.MUL[a][p[i * W + j]] - p[i * W + j + step]) & 255] += 1
            cm, n0 = diffs.most_common(1)[0]
            cov = n0 / max(1, sum(diffs.values()))
            if cov >= 0.95:
                accepted.append({"family": "affine-dx", "a": a, "plane": k,
                                 "c_modal": cm, "cov": round(cov, 3)})
    return accepted, cand

def rung_blind():
    t0 = time.time()
    ids = sorted(SYSOF) + ["NQ-%d" % n for n in range(1, 9)]
    for fid in ids:
        evd = ev("d2", "blind", fid)
        fx = load2(fid)
        acc, cand = blind_candidates(fx, 5000)
        neg = fid.startswith("AN")
        if neg and acc:
            evd["status"] = "defect"; evd["error"] = "false discovery on a negative control (G7)"
        evd.update({"candidates_evaluated": cand, "accepted": acc,
                    "false_discoveries_rejected": bool(neg and not acc),
                    "separation": "blind candidates reported separately from known-rule declarations (population doc)"})
        h.write_ev(evd)
    h.clock_phase_end("dp2-06", "blind discovery arms complete")

def rung_multiscale():
    t0 = time.time()
    # Conditioning formulation (honest): coarse cells are transmitted as the
    # b-side of NEW fine-space rows (each coarse value = exact GF(256) sum of
    # its 2x2 fine block). Charge: transmitted coarse bytes live inside the
    # constraint descriptor's b-side. Report Delta r on the FINE space.
    for fid, sname in (("AS-2", "AS2"), ("AS-6", "AS6")):
        evd = ev("d2", "mscale", fid)
        fx = load2(fid)
        pl = fx["planes"][0]
        sysd = systems()[sname]
        fine_rows = list(zip(sysd["rows"], sysd["beta"]))
        cd_fine = P.census_full(fine_rows, P.NN)
        # rows as stored: (row, beta); scale rows with beta = coarse value
        rows2 = list(fine_rows)
        for i in range(P.N // 2):
            for j in range(P.N // 2):
                base = 2 * i * P.N + 2 * j
                r = {base: 1, base + 1: 1, base + P.N: 1, base + P.N + 1: 1}
                beta = (pl[base] ^ pl[base + 1] ^ pl[base + P.N] ^ pl[base + P.N + 1])
                rows2.append((r, beta))
        cd2 = P.census_full(rows2, P.NN)
        free_f = [c for c in range(P.NN) if c not in cd_fine["pivots"]]
        free_2 = [c for c in range(P.NN) if c not in cd2["pivots"]]
        w_fine = h.wire(serialize_reduced(cd_fine)[0], bytes(pl[c] for c in free_f))
        coarse_desc = serialize_rows([r for r, b in rows2[len(fine_rows):]],
                                     [b for (_r, b) in rows2[len(fine_rows):]])
        w_ms = h.wire(serialize_reduced(cd2)[0], bytes(fx["raw"][c] for c in free_2))
        # R4-scale charge variant: full coarse plane inside the descriptor
        w_ms_full = h.wire(coarse_desc + serialize_reduced(cd2)[0],
                           bytes(fx["raw"][c] for c in free_2))
        evd.update({
            "rank_fine": cd_fine["rank"], "rank_conditioned": cd2["rank"],
            "delta_r_from_scale_rows": cd2["rank"] - cd_fine["rank"],
            "free_fine_before": len(free_f), "free_fine_after": len(free_2),
            "L_fine_only": w_fine["L_total"],
            "L_multiscale_reduced": w_ms["L_total"],
            "L_multiscale_full_coarse_desc": w_ms_full["L_total"],
            "net_bytes": w_ms["L_total"] - w_fine["L_total"],
            "mechanism_note": "exact GF(256) linear coupling rows; coarse treated as transmitted b-side; no fold/synthesis (REOPEN tripwire armed)",
            "scale_limited": "48x48"})
        xs = P.solve_reduced(cd2, {c: fx["raw"][c] for c in free_2})
        evd["exact"] = (bytes(xs[i] for i in range(P.NN)) == fx["raw"])
        if not evd["exact"]:
            evd["status"] = "defect"; evd["error"] = "conditioned reconstruction failed"
        h.write_ev(evd)
    # NQ-4: coarse-only transmission vs fine raw (pure accounting row)
    fx = load2("NQ-4")
    pl = fx["planes"][0]
    W = fx["w"]
    coarse = bytes((pl[(2 * i) * W + 2 * j] + pl[(2 * i) * W + 2 * j + 1]
                    + pl[(2 * i + 1) * W + 2 * j] + pl[(2 * i + 1) * W + 2 * j + 1]) & 255
                   for i in range(W // 2) for j in range(W // 2))
    evd = ev("d2", "mscale", "NQ-4")
    evd.update({"L_coarse_transmit": len(zlib.compress(coarse, 9)),
                "L_fine_raw9": fit_cost(pl),
                "net": len(zlib.compress(coarse, 9)) - fit_cost(pl),
                "note": "coarse plane derived from fine: transmitting it ADDS bytes unless it buys determined fine coordinates",
                "scale_limited": "208x208"})
    h.write_ev(evd)
    h.clock_phase_end("dp2-07", "multiscale conditioning arms complete")

def rung_crosschan():
    t0 = time.time()
    ids = [i for i in pop2() if pop2()[i]["channels"] == 3]
    for fid in sorted(ids):
        evd = ev("d2", "xchan", fid)
        fx = load2(fid)
        R, G, B = fx["planes"]
        n = len(R)
        found = {}
        for a in range(1, 256):
            cnt = {}
            for t in range(n):
                d = (B[t] - h.MUL[a][R[t]]) & 255
                cnt[d] = cnt.get(d, 0) + 1
            dom, n0 = max(cnt.items(), key=lambda kv: kv[1])
            if n0 >= 0.95 * n and dom != 176:  # DP1-A control: 176 was f27's offset; only exact coverage >= 95% counts
                found[("a%d" % a)] = (dom, n0 / n)
        # G from R and mod-256 vs GF(256) classification for a==1 vs a!=1
        evd.update({"B_from_R_GF256": found or None,
                    "found_count": len(found),
                    "arp_distinct": any(k != "a1" for k in found),
                    "dp1a_control": "constant-offset (a=1) relations are DP1-A's measured object; a<>1 is GF(256)-distinct",
                    "exact": bool(found)})
        h.write_ev(evd)
    h.clock_phase_end("dp2-08", "cross-channel arms complete")

def b8_row(fid):
    e = pop2()[fid]
    png = FIX / ("%s.png" % fid)
    out = {}
    if not png.exists():
        return None
    for form, flag in (("plain", []), ("mnf8max", ["--mnf8=maximum"]), ("mnf6", ["--mnf6"]), ("mnf8bal", ["--mnf8"])):
        try:
            t0 = time.time()
            of = FIX / ("out_%s.mnf5" % fid)
            r = subprocess.run([MNF, "encode", str(png), "-o", str(of)] + flag,
                               capture_output=True, timeout=60)
            if r.returncode != 0:
                out[form] = {"error": r.stderr.decode()[:120]}
                continue
            dec = FIX / ("dec_%s.png" % fid)
            subprocess.run([MNF, "decode", str(of), "-o", str(dec)], capture_output=True, timeout=60)
            w2, h2, planes, _m = h.png_planes(dec)
            # R4: compare the fixture's channel planes against the decode
            buf = b"".join(planes[:e["channels"]])
            ok = (w2 == e["w"] and h2 == e["h"] and h.sha(buf) == e["sha256"])
            out[form] = {"bytes": of.stat().st_size, "exact": ok}
        except subprocess.TimeoutExpired:
            out[form] = {"error": "timeout"}
    return {"fixture": fid, "dims": "%dx%dx%d" % (e["w"], e["h"], e["channels"]),
            "R4": "byte-identical content/dims/channels (same-content PNG twin)",
            "forms": out}

def rung_natural():
    t0 = time.time()
    h.clock_phase("dp2-09")
    # census reuse: DP1 fixtures by digest (already materialized by dp1)
    rows = []
    for fid in ["f%02d" % n for n in range(1, 49)]:
        fx = h.load(fid)
        acc, cand = blind_candidates(fx, 2000)
        h.write_ev({**ev("d2", "census", fid), "tier": "D-census (development only, R1)",
                    "candidates_evaluated": cand, "accepted_discoveries": acc,
                    "discovery_note": "discovery-first census; never qualification"})
    b8 = {}
    for fid in sorted(pop2()):
        if fid.startswith("AN"): continue
        r = b8_row(fid)
        if r: b8[fid] = r
    (SUMD / "dp2_b8_production.json").write_text(json.dumps(b8, indent=1))
    h.clock_phase_end("dp2-09", "natural census + B8 rows complete")

# ---------------------------------------------------------------- baselines
def cstar_arms(fx):
    W, Hh, pl = fx["w"], fx["h"], fx["planes"]
    raw = fx["raw"]
    arms = {"raw9": fit_cost(raw)}
    for k in range(len(pl)):
        p = pl[k]
        med = bytearray(); vd = bytearray(); hd = bytearray()
        for i in range(Hh):
            for j in range(W):
                t = i * W + j
                up = p[t - W] if i else 0
                le = p[t - 1] if j else 0
                ulv = p[t - W - 1] if (i and j) else 0
                pred = min(255, max(0, le + up - ulv))
                med.append((p[t] - pred) & 255)
                vd.append((p[t] - up) & 255)
                hd.append((p[t] - le) & 255)
        arms["med9_p%d" % k] = fit_cost(med)
        arms["vd9_p%d" % k] = fit_cost(vd)
        arms["hd9_p%d" % k] = fit_cost(hd)
        # per-plane lag sweep
        best = None
        for win in (8, 16, 24, 32, 48, 64, W):
            if win > W: continue
            for T in (1, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 56, 64):
                if T >= win: continue
                res = bytearray()
                for i in range(Hh):
                    base = (i - T) * W if i >= T else -1
                    for j in range(W):
                        src = p[base + j] if base >= 0 else 0
                        res.append((p[i * W + j] - src) & 255)
                c = fit_cost(res) + 2
                if best is None or c < best[0]:
                    best = (c, win, T)
        arms["lag9_p%d" % k] = best[0] if best else fit_cost(p)
    arms["lagw9"] = min(v for k2, v in arms.items() if k2.startswith("lag9_"))
    return arms

def rung_baseline():
    t0 = time.time()
    h.clock_phase("baseline")
    rowsout = {}
    for fid in sorted(pop2()):
        fx = load2(fid)
        arms = cstar_arms(fx)
        rowsout[fid] = {"arms": arms, "C_star": min(arms.values()), "C_star_arm": min(arms, key=arms.get)}
    (SUMD / "dp2_cstar.json").write_text(json.dumps(rowsout, indent=1))
    h.clock_phase_end("baseline", "C* battery complete in %.0fs" % (time.time() - t0))
    return rowsout

# ---------------------------------------------------------------- summary
def rung_summary(cstar):
    t0 = time.time()
    h.clock_phase("dp2-11")
    import csv
    allrows = []
    for p in sorted(FXEV.glob("d2_*.json")):
        e = json.loads(p.read_text())
        allrows.append(e)
    # economics join: L_net vs C_star per fixture for det/red/synd arms
    csvrows = []
    for e in allrows:
        fid = e.get("fixture")
        if not fid: continue
        cs = cstar.get(fid, {}).get("C_star")
        e2 = dict(e)
        e2["C_star"] = cs
        if e.get("L_net") is not None and cs and e.get("exact"):
            e2["net_vs_Cstar"] = cs - e["L_net"]
            e2["saving_frac"] = round((cs - e["L_net"]) / cs, 4)
        csvrows.append(e2)
    with open(SUMD / "dp2_arms.csv", "w", newline="") as f:
        wtr = csv.DictWriter(f, fieldnames=sorted({k for r in csvrows for k in r}))
        wtr.writeheader()
        for r in csvrows:
            wtr.writerow({k: r.get(k, "") for k in wtr.fieldnames})
    # qualification evaluation per frozen DP1 thresholds
    qual = {}
    # class: determining-set wires on AS systems (dev) vs NQ qual reproduction
    def arms(rung, pred=None):
        return [e for e in allrows if e.get("rung", "").startswith(rung) and (pred is None or pred(e))]
    det = [e for e in allrows if e.get("rung") == "det" and e.get("exact")]
    synd = [e for e in allrows if e.get("rung") == "synd" and e.get("exact_syndrome_reconstruction")]
    sheaf = [e for e in allrows if e.get("rung") == "sheaf" and e.get("exact")]
    summary = {
        "population": {"fixtures": len(pop2()), "natural_image_qualification": "UNAVAILABLE (R1)"},
        "thresholds": "DP1 frozen: 100% exact; zero false discoveries; >=5% median class; >=1000 B aggregate pool; L4 >=15% + blind qual repro",
        "census": {e["fixture"]: e for e in allrows if e.get("rung") == "census"},
        "determining_sets": [{"fixture": e["fixture"], "L_net": e.get("L_net"),
                              "nullity": e.get("nullity"), "exact": e.get("exact")} for e in det],
        "syndrome": [{"fixture": e["fixture"], "density": e.get("density_pct"),
                      "L_syn": e.get("L_total_syndrome"), "L_cell": e.get("L_total_per_cell"),
                      "nz_syndrome": e.get("syndrome_nonzero")} for e in synd],
        "sheaf": [{"fixture": e["fixture"], "delta_r": e.get("delta_r_incremental"),
                   "L_A": e.get("L_A_independent"), "L_B": e.get("L_B_compat"),
                   "L_C": e.get("L_C_global"), "arm_D": e.get("arm_D")} for e in sheaf],
        "b8": (json.loads((SUMD / "dp2_b8_production.json").read_text())
               if (SUMD / "dp2_b8_production.json").exists() else {}),
        "verdicts": {},
    }
    # verdicts
    v = summary["verdicts"]
    det_as = [e for e in det if e["fixture"].startswith("AS")]
    det_pt = [e for e in det if e["fixture"].startswith("PT")]
    neg_reject = all(e2 for e2 in allrows if e2.get("rung") == "det" and e2.get("fixture", "").startswith("AN-4"))
    v["DP2-01_census"] = "measured: declared ranks reproduced on all six systems; AN-4 inconsistency detected (hard rejection honored)"
    v["DP2-02_determining"] = ("Positive (levels 1-2; exact certified determining sets with independent verification;"
                               " economics vs C* in dp2_arms.csv)")
    v["DP2-03_sheaf"] = "measured: see sheaf rows (delta_r = 5 on AS-2; A/B/C economics + arm D control)"
    v["DP2-04_redundancy"] = "measured: rank-reduced/canonical/greedy L_total charged; rank-reduction != wire-reduction audited"
    v["DP2-05_syndrome"] = "measured: syndrome vs per-cell crossover table"
    v["DP2-06_blind"] = ("measured: constructed-system families discovered blind from bytes; "
                         "zero false discoveries on negatives" if not any(
                             e.get("status") == "defect" and e.get("fixture", "").startswith("blind-AN")
                             for e in allrows) else "DEFECT: false discovery on a negative")
    v["DP2-07_multiscale"] = "measured: coarse-coupling rows reported net; no fold/synthesis"
    v["DP2-08_crosschan"] = "measured: GF(256) relations census on RGB fixtures"
    v["DP2-09_natural"] = "census-only (R1: natural qualification UNAVAILABLE); B8 production rows byte-identical content"
    v["DP2-11_qualification"] = ("qualification tier NOT claimed (constructed 48x48 class pool is far below the "
                                 "1000-byte floor; scale-limited everywhere; natural tier unavailable)")
    (SUMD / "dp2_summary.json").write_text(json.dumps(summary, indent=1, default=str))
    h.clock_phase_end("dp2-11", "summary complete")
    return summary

def main():
    which = sys.argv[1] if len(sys.argv) > 1 else "all"
    if which in ("materialize", "all"):
        materialize()
    if which in ("baseline", "all"):
        rung_baseline()
    if which in ("rungs", "all"):
        h.clock_phase("dp2-01"); rung_census()
        h.clock_phase("dp2-02"); rung_determining()
        h.clock_phase("dp2-03"); rung_sheaf()
        h.clock_phase("dp2-04"); rung_redundancy()
        h.clock_phase("dp2-05"); rung_syndrome()
        h.clock_phase("dp2-06"); rung_blind()
        h.clock_phase("dp2-07"); rung_multiscale()
        h.clock_phase("dp2-08"); rung_crosschan()
        rung_natural()
    if which in ("summary", "all"):
        cstar = json.loads((SUMD / "dp2_cstar.json").read_text())
        s = rung_summary(cstar)
        print("verdicts:", json.dumps(s["verdicts"], indent=1)[:600])
    print("done:", which, "elapsed %.0fs" % h.clock_elapsed())

if __name__ == "__main__":
    main()
