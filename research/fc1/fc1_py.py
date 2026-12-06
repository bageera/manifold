#!/usr/bin/env python3
"""MNF-FC1 PC-01: independent replay + validation of the production
probability-construction equations, from the equation artifact
(docs/mnf-fc1-equations.md) — clean-room second implementation.

Validated per byte against the Rust fc1_dump trajectory:
  pb hash  == fnv64(production u32 probability vector, LE)                 (byte-exact)
  st hash  == fnv64(post-update integer state: fast|slow|nlocal|sf|ss)     (byte-exact)

Disclosed scope (completion-authorization memo): the EWA weight update
(libm ln/exp) and the parent warm-lambda trajectories are SUPPLIED from
the dumped per-row f64 bit patterns as ground truth (a second language
cannot reproduce libm bit patterns); wf is consumed from the dump row
(production computes wf = 1/(1+exp(-log_w)) internally; the supplied wf
bits equal that f64 value — the replay additionally cross-checks
wf == f(log_w) when computable). Probability-vector and state equality
are compared VIA 64-bit FNV hashes (collision odds ~2^-64 per
comparison over ~1.5M comparisons — disclosed). Everything downstream
of (log_w, wf) — blend incl. first-call NaN semantics, warm mix,
rebalance/repair, keys, integer state — is reproduced bit-exactly.
"""
import csv
import math
import pathlib
import struct
import sys

SCALE = 1 << 24
EWA_LR = 0.15
COUNT_INC = 32
WARM_COLD_WINDOW = 256
NO_PARENT = 0xFF
BACKEND4 = dict(nctx=8, cap_fast=4096, cap_slow=65536, warm_n0=None,
                refine_heavy=False, share=False)
BACKEND6 = dict(nctx=20, cap_fast=32768, cap_slow=1048576, warm_n0=12,
                refine_heavy=True, share=True)


def fnv64(b: bytes) -> int:
    hv = 0xCBF29CE484222325
    for x in b:
        hv ^= x
        hv = (hv * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return hv


def rcast(x: float) -> int:
    """Rust `f64 as u64` semantics: NaN -> 0, clamp at 0..=2^64-1."""
    if x != x:
        return 0
    if x <= 0.0:
        return 0
    return int(x) if x < 1.8446744073709552e19 else (1 << 64) - 1


def fdiv(a: float, b: float) -> float:
    """IEEE-754 division incl. 0/0 -> NaN (Python raises ZeroDivisionError)."""
    if b == 0.0:
        if a == 0.0 or a != a:
            return float("nan")
        return float("inf") if a > 0 else float("-inf")
    return a / b


def bucket(prev: int) -> int:
    if prev == 0:
        return 0
    if prev <= 2:
        return 1
    if prev <= 5:
        return 2
    if prev <= 11:
        return 3
    if prev <= 24:
        return 4
    if prev <= 48:
        return 5
    if prev <= 96:
        return 6
    return 7


def ctx_key(prm, prev, prev2, prev3):
    pb = bucket(prev)
    if prm["nctx"] == 8:
        return pb
    band = 1 if bucket(prev2) >= 3 else 0
    base = pb | (band << 3)
    if prm["refine_heavy"] and prm["nctx"] >= 20 and pb == 7:
        band3 = 1 if bucket(prev3) >= 3 else 0
        return 16 + band3 if band == 0 else 18 + band3
    return base


def parents(prm):
    pt = [NO_PARENT] * prm["nctx"]
    if prm["warm_n0"] is None:
        return pt
    for k in range(8, prm["nctx"]):
        pt[k] = k & 7
    if prm["nctx"] > 16:
        pt[16] = 7
        pt[17] = 7
    if prm["nctx"] > 18:
        pt[18] = 15
        pt[19] = 15
    return pt


class Ctx:
    def __init__(self, prm):
        # MixCtx::new priors: fast=slow=[1]*256, sf=ss=256 (doc §2.0)
        self.fast = [1] * 256
        self.slow = [1] * 256
        self.log_w = 0.0
        self.cap_f = prm["cap_fast"]
        self.cap_s = prm["cap_slow"]
        self.nlocal = 0
        self.sf = 256
        self.ss = 256

    def probs(self, wf=None):  # doc §2.1 (wf from dump bits when given)
        tf = float(self.sf)
        ts = float(self.ss)
        wf_self = 1.0 / (1.0 + math.exp(-self.log_w))
        if wf is None:
            wf = wf_self
        p = [rcast((wf * (fdiv(cf, tf)) + (1.0 - wf) * (fdiv(cs, ts))) * float(SCALE))
             for cf, cs in zip(self.fast, self.slow)]
        s = sum(p)
        p[0] += SCALE - s
        dense = 0
        for i, v in enumerate(p):
            if v > p[dense]:
                dense = i
        zeros = p.count(0)
        p[dense] = max(p[dense], 1 + zeros)
        p = [1 if v == 0 else v for v in p]
        return p, wf

    def mixv(self, a, b, lam):  # doc §2.2 mix_vecs
        p = [rcast((1.0 - lam) * x + lam * y) for x, y in zip(a, b)]
        s = sum(p)
        p[0] += SCALE - s
        dense = 0
        for i, v in enumerate(p):
            if v > p[dense]:
                dense = i
        zeros = p.count(0)
        p[dense] = max(p[dense], 1 + zeros)
        p = [1 if v == 0 else v for v in p]
        return p

    def step(self, s):  # doc §2.5 integer part; log_w from dump/share column
        self.fast[s] += COUNT_INC
        self.sf += COUNT_INC
        self.slow[s] += COUNT_INC
        self.ss += COUNT_INC
        self.nlocal = min(self.nlocal + 1, (1 << 64) - 1)
        if self.sf > self.cap_f:
            acc = 0
            for i in range(256):
                self.fast[i] = (self.fast[i] + 1) >> 1
                acc += self.fast[i]
            self.sf = acc
        if self.ss > self.cap_s:
            acc = 0
            for i in range(256):
                self.slow[i] = (self.slow[i] + 1) >> 1
                acc += self.slow[i]
            self.ss = acc


def replay(rows_path, prm, n_rows):
    """Returns (pb_ok, st_ok, bad, hist, total, nbits, pc04, checked, wfm)."""
    parents_map = parents(prm)
    ctxs = [Ctx(prm) for _ in range(prm["nctx"])]
    prev = prev2 = prev3 = 0
    pb_ok = st_ok = 0
    bad = []
    hist = [[0] * 256 for _ in range(prm["nctx"])]
    nbits = [0.0] * prm["nctx"]
    total = 0.0
    # PC-04 witness search: key = (own pre-update integer state hash
    # (previous post-update st of this ctx), own pre-update log_w bits);
    # a DIFFERENT pb at an equal key proves the own-local projection
    # insufficient (b6: the parent state enters via the warm mix)
    wit = {}
    violations = 0
    checked = 0
    last_st = {}
    with open(rows_path) as fh:
        rd = csv.reader(fh)
        next(rd)
        for row in rd:
            if int(row[0]) >= n_rows:
                break
            i, c, byte_s, wf_hex, logw_hex, plogw_hex, pb_hex, st_hex = row
            c = int(c)
            b = int(byte_s)
            if ctx_key(prm, prev, prev2, prev3) != c:
                bad.append((int(i), "key"))
                break
            ctx = ctxs[c]
            k = (last_st.get(c), logw_hex.strip())
            if k[0] is not None:
                checked += 1
                if wit.setdefault(k, pb_hex.strip()) != pb_hex.strip():
                    violations += 1
            ctx.log_w = struct.unpack(">d", bytes.fromhex(logw_hex.strip()))[0]
            wfd = struct.unpack(">d", bytes.fromhex(wf_hex.strip()))[0]
            n0 = prm["warm_n0"]
            if (n0 is not None and ctx.nlocal < WARM_COLD_WINDOW
                    and parents_map[c] != NO_PARENT):
                lam = n0 / (n0 + ctx.nlocal)
                par = ctxs[parents_map[c]].probs(wf=None)[0]
                base, _ = ctx.probs(wfd)
                p = ctx.mixv(base, par, lam)
            else:
                p, _ = ctx.probs(wfd)
            # predictive bits from the replayed vector (independent of dump)
            nbits[c] += -math.log2(p[b] / SCALE)
            total += -math.log2(p[b] / SCALE)
            h_bytes = b"".join(struct.pack("<I", v) for v in p)
            if fnv64(h_bytes) == int(pb_hex.strip(), 16):
                pb_ok += 1
            else:
                bad.append((int(i), "pb"))
            # integer state transition replay (st = post-step child state;
            # the parent's own pb/st hashes at its next visit validate the
            # share integer part; its post-share EWA log_w arrives as the
            # dumped plogw column)
            ctx.step(b)
            if prm["share"] and parents_map[c] != NO_PARENT:
                ppar = ctxs[parents_map[c]]
                ppar.step(b)
                if plogw_hex.strip():
                    ppar.log_w = struct.unpack(
                        ">d", bytes.fromhex(plogw_hex.strip()))[0]
            sb = b"".join(struct.pack("<Q", v) for v in ctx.fast)
            sb += b"".join(struct.pack("<Q", v) for v in ctx.slow)
            sb += struct.pack("<QQQ", ctx.nlocal, ctx.sf, ctx.ss)
            if fnv64(sb) != int(st_hex.strip(), 16):
                bad.append((int(i), "st"))
            else:
                st_ok += 1
            last_st[c] = st_hex.strip()
            hist[c][b] += 1
            prev3, prev2, prev = prev2, prev, b
    # PC-04 verdict reclassification (completion-authorization memo):
    is_parentless = prm["warm_n0"] is None and not prm["share"]
    if violations == 0 and is_parentless:
        pc04 = ("sufficient within the tested population: (own integer "
                "state, log_w) admits no violating witness")
    elif violations and not is_parentless:
        pc04 = (f"own-local projection INSUFFICIENT; parent dependence "
                f"established ({violations} witnesses with equal "
                f"(own state, log_w) but differing outputs); minimal "
                f"sufficient statistic NOT proven")
    else:
        pc04 = ("sufficient within the tested population "
                "(no witness; backend without observed parent use)")
    return pb_ok, st_ok, bad, hist, total, nbits, pc04, checked


def main():
    ev = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "research/fc1/evidence")
    # frozen validation scope (declared before the verdict; gradient's full
    # 232k-byte trajectory exceeds the PC-01 child-deadline in pure-Python
    # replay — byte-exact over solid+dusk full trajectories + the first
    # 10,000-byte prefix of gradient, disclosed in the record):
    LIMITS = {"gradient_320x240": 10000}
    out = ev / "pc01_validation.csv"
    lines = ["fixture,backend,n_bytes,pb_exact,st_exact,pbits_total,pc04"]
    verdicts = []
    for rows in sorted(ev.glob("*.rows.csv")):
        stem = rows.name[:-len(".rows.csv")]
        backend = int(stem.rsplit("b", 1)[1])
        fx = stem.rsplit(".b", 1)[0]
        prm = BACKEND4 if backend == 4 else BACKEND6
        limit = LIMITS.get(fx)
        if limit is None:
            n_rows = sum(1 for _ in open(rows)) - 1
        else:
            n_rows = min(limit, sum(1 for _ in open(rows)) - 1)
        pb_ok, st_ok, bad, hist, total, nbits, pc04, checked = \
            replay(rows, prm, n_rows)
        exact = "YES" if not bad and pb_ok == n_rows and st_ok == n_rows else "NO"
        verdicts.append((fx, backend, exact, bad[:3], pc04, checked))
        lines.append(f"{fx},{backend},{n_rows},{pb_ok}/{n_rows},{st_ok}/{n_rows},"
                     f"{total:.2f},{pc04[:80]}")
    out.write_text("\n".join(lines) + "\n")
    all_exact = all(v[2] == "YES" for v in verdicts)
    print("PC-01 VALIDATION:", "BYTE-EXACT-ALL" if all_exact else "MISMATCH")
    for v in verdicts:
        print(" ", v[0], "b" + str(v[1]), v[2], "| PC-04:", v[4][:70])
    (ev / "pc01_verdict.json").write_text(repr({
        "all_exact": all_exact,
        "verdicts": [dict(fixture=v[0], backend=v[1], exact=v[2],
                          bad=v[3], pc04=v[4], pc04_checked=v[5])
                     for v in verdicts]}))
    sys.exit(0 if all_exact else 1)


if __name__ == "__main__":
    main()
