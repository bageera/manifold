#!/usr/bin/env python3
"""MNF-DP1 lane E — effective operator mathematics (causal prequential census).
Baseline = frozen matched causal control (adaptive order-1 context model,
decoder-reproducible, zero transmitted model bytes) — instrument substitution
vs production P0 disclosed in the record. Correctors: frozen operator
families (scale lags 1..32, block-position B∈{8,16}, HP1b flatness
indicators), matched causal mixture, λ picked on a per-fixture 20% head then
frozen for the tail (HP1 λ-subsample precedent). FC1 estimator-invalid rule:
causal prequential only; no retrospective plug-in claims."""
import math, time
import dp1_harness as h

FEATURES = [("lag", 1), ("lag", 2), ("lag", 4), ("lag", 8), ("lag", 16), ("lag", 32),
            ("blk", 8), ("blk", 16), ("flat_lu", None), ("flat_dg", None)]
LAMBDAS = (0.0, 0.02, 0.05, 0.1, 0.2)
NEG = {"f19", "f20", "f21", "f22", "f23", "f24"}

def _feature_bin(kind, param, pl, W, H, i, j):
    """Decoder-available feature bin (strictly causal: uses only earlier
    rows for lags). Returns bin int in [0, 255] or None when undefined."""
    idx = i * W + j
    if kind == "lag":
        k = param
        if i < k:
            return None
        return pl[idx - k * W]
    if kind == "blk":
        B = param
        if W % B or H % B:
            return (i % B) * B + (j % B)
        return (i % B) * B + (j % B)
    if kind == "flat_lu":
        if i < 1 or j < 1:
            return None
        l = pl[idx - 1]       # left (same row)
        u = pl[idx - W]       # up
        return 1 if l == u else 0
    if kind == "flat_dg":
        if i < 1 or j < 1:
            return None
        u = pl[idx - W]
        dg = pl[idx - W - 1]
        return 1 if u == dg else 0
    return None

def arm_E00(fid):
    """Instrument self-test: baseline must read correlated content cheaper
    than random content (meter sanity per the standing instrument rule)."""
    t0 = time.time()
    ev = h.ev_base("e", "E00", fid)
    try:
        import collections
        def baseline_bits(stream):
            tbl = collections.defaultdict(lambda: collections.defaultdict(int))
            tot = collections.defaultdict(int)
            bits = 0.0
            prev = 0
            for y in stream:
                denom = tot[prev] + 128.0
                p = (tbl[prev][y] + 0.5) / denom
                bits -= math.log2(max(p, 1e-12))
                tbl[prev][y] += 1
                tot[prev] += 1
                prev = y
            return bits / len(stream)
        corr = bytes((37 * i + 11 * i * i) % 256 for i in range(4096))
        ks = h.KS(20261220)
        rnd = bytes(ks.byte() for _ in range(4096))
        b1 = baseline_bits(corr); b2 = baseline_bits(rnd)
        ev["exact"] = b1 < b2 - 1.0
        ev["metrics"] = {"bits_corr": round(b1, 3), "bits_rand": round(b2, 3)}
        ev["level"] = "gate"
        ev["status"] = "ok" if ev["exact"] else "defect"
        ev["notes"].append("order-1 causal control separates correlated from random (sanity)")
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

def arm_E12(fid):
    t0 = time.time()
    ev = h.ev_base("e", "E12", fid)
    try:
        import collections
        fx = h.load(fid)
        W, H, ch = fx["w"], fx["h"], fx["channels"]
        pl = fx["planes"][0]
        n = W * H
        head = n // 5
        # baseline causal order-1
        tbl = collections.defaultdict(lambda: collections.defaultdict(int))
        tot = collections.defaultdict(int)
        base_bits_head = 0.0; base_bits_tail = 0.0
        pb = [0.0] * n
        prev = 0
        for idx in range(n):
            y = pl[idx]
            denom = tot[prev] + 128.0
            p = (tbl[prev][y] + 0.5) / denom
            pb[idx] = p
            b = -math.log2(max(p, 1e-12))
            if idx < head:
                base_bits_head += b
            else:
                base_bits_tail += b
            tbl[prev][y] += 1
            tot[prev] += 1
            prev = y
        gains = {}
        sc = 0
        for (kind, param) in FEATURES:
            if kind == "blk" and (W % param or H % param):
                gains["%s%s" % (kind, param)] = None
                continue
            # corrector table per (bucket, bin)
            ct = collections.defaultdict(lambda: [0] * 256)
            ctot = collections.defaultdict(int)
            # head: pick lambda
            best_lam, best_bits = 0.0, float("inf")
            for lam in LAMBDAS:
                if lam == 0.0:
                    continue
                ct.clear(); ctot.clear()
                bits = 0.0
                prev = 0
                for idx in range(head):
                    y = pl[idx]
                    i, j = divmod(idx, W)
                    fb = _feature_bin(kind, param, pl, W, H, i, j)
                    pbase = pb[idx]
                    bucket = min(15, int(-math.log2(max(pbase, 2.0 ** -16)) * 2))
                    denom = ctot[(bucket, fb)] + 128.0
                    pf = (ct[(bucket, fb)][y] + 0.5) / denom if fb is not None else 0.5 / 256
                    ptheta = (1 - lam) * pbase + lam * pf
                    bits += -math.log2(max(ptheta, 1e-12))
                    if fb is not None:
                        ct[(bucket, fb)][y] += 1
                        ctot[(bucket, fb)] += 1
                    prev = y
                sc += 1
                if bits < best_bits:
                    best_bits = bits; best_lam = lam
            lam = best_lam
            ct.clear(); ctot.clear()
            bits_tail = 0.0
            prev = head
            for idx in range(head, n):
                y = pl[idx]
                i, j = divmod(idx, W)
                fb = _feature_bin(kind, param, pl, W, H, i, j)
                pbase = pb[idx]
                bucket = min(15, int(-math.log2(max(pbase, 2.0 ** -16)) * 2))
                denom = ctot[(bucket, fb)] + 128.0
                pf = (ct[(bucket, fb)][y] + 0.5) / denom if fb is not None else 0.5 / 256
                ptheta = (1 - lam) * pbase + lam * pf
                bits_tail += -math.log2(max(ptheta, 1e-12)) - -math.log2(max(pbase, 1e-12))
                if fb is not None:
                    ct[(bucket, fb)][y] += 1
                    ctot[(bucket, fb)] += 1
                prev = y
            tail = n - head
            gains["%s%s" % (kind, param)] = {"lambda": lam,
                                             "gain_bits_tail": round(bits_tail, 1),
                                             "gain_bpsym": round(bits_tail / tail, 4),
                                             "gain_krow": round(bits_tail * 1000.0 / tail, 2)}
        ev["search_count"] = sc
        ev["metrics"] = {"baseline_bits_head": round(base_bits_head, 1),
                         "baseline_bits_tail": round(base_bits_tail, 1),
                         "tail_len": n - head,
                         "per_family": gains,
                         "null_control": "lambda=0 arm held out from candidates (gain≡0 by construction)",
                         "best_family": max(((v["gain_krow"], k2) for k2, v in gains.items()
                                             if v), default=(None, None))}
        ev["exact"] = True; ev["level"] = "census-prequential"
        if fid in NEG:
            gmax = max((v["gain_krow"] for v in gains.values() if v), default=0)
            if gmax > 5.0:
                ev["status"] = "defect"
                ev["notes"].append("G7: large causal gain on a negative control (overfit indicator)")
    except Exception as e:
        ev["status"] = "defect"; ev["notes"].append("err=%r" % e)
    return h.ev_finish(ev, t0)

DEV = ["f%02d" % n for n in range(1, 25)] + ["f%02d" % n for n in range(27, 41)]

def arms(phase):
    if phase == "dev":
        return [("E00", "f01")] + [("E12", f) for f in DEV]
    return [("E12", f) for f in ("f47", "f41", "f42")]

def run(rung, fid):
    return {"E00": arm_E00, "E12": arm_E12}[rung](fid)
