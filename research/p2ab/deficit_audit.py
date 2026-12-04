#!/usr/bin/env python3
"""MNF17-P2 — conditional-deficit audit over native production streams.

Protocol: docs/mnf17-p2ab-entry-protocol.md (pre-registered). Population =
research/results/hp1-native-traces (30-file corpus; production pick replays;
control=1 = backend-7 statistical-family replay under a generic-zstd pick —
reported separately, never attributed as production).

Stages
  1. mirror   : validate the Python recomputation of the production mix
                context (bctx/ctx) against the in-crate dump
                (mnf17_p2ab::p2ab_ctx_dump) — agreement must be exactly 1.0.
  2. ledger   : cross-check per-file Σ(24 − log2 py) == a0_ideal_bits and
                the control=0 sum against the mix model-cost anchor.
  3. oracle   : in-sample regrouping census (UPPER BOUND; promotion-
                ineligible) — entropy of candidate partitions vs production
                ideal bits on the same rows.
  4. causal   : prequential corrector census — online Laplace tables built
                from the file's own past only, mixed over the production P0
                at λ ∈ {0.05, 0.1, 0.2, 0.4}; per-family NET gain
                (wire-honest) and positive-only bound.
  5. attribute: each row's positive causal gain to exactly ONE family
                (argmax); table sums land exactly.

Outputs -> research/results/p2ab/ (CSV + this console summary).
"""
import gzip
import os
import numpy as np
import pandas as pd

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TRACES = os.path.join(ROOT, "research", "results", "hp1-native-traces")
OUT = os.path.join(ROOT, "research", "results", "p2ab")
MIRROR = OUT
ALPHA = 1.0
LAMBDAS = [0.05, 0.1, 0.2, 0.4]
ANCHOR_MIX_MODEL_COST_BYTES = 583366.1  # X1L L0 corpus anchor


def bucket(v):
    """mix_ctx_bucket: magnitude bands of the coded byte (hostile: 97+ = 7)."""
    v = int(v)
    if v == 0:
        return 0
    if v <= 2:
        return 1
    if v <= 5:
        return 2
    if v <= 11:
        return 3
    if v <= 24:
        return 4
    if v <= 48:
        return 5
    if v <= 96:
        return 6
    return 7


def mix_ctx_key(nctx, refine_heavy, prev, prev2, prev3):
    """Port of src/mix_coder.rs mix_ctx_key (validated by the in-crate mirror)."""
    pb = bucket(prev)
    if nctx == 8:
        return pb
    band2 = 1 if bucket(prev2) >= 3 else 0
    base = pb | (band2 << 3)
    if refine_heavy and nctx >= 20 and pb == 7:
        band3 = 1 if bucket(prev3) >= 3 else 0
        return 16 + band3 if band2 == 0 else 18 + band3
    return base


def load_trace(stem):
    df = pd.read_csv(os.path.join(TRACES, stem + ".csv.gz"), low_memory=False)
    # hex-formatted columns: lane uses 'ff' for framing rows, mode is hex
    df["lane"] = pd.to_numeric(df["lane"], errors="coerce").fillna(255).astype(np.int64)
    df["mode"] = pd.to_numeric(df["mode"], errors="coerce").fillna(0).astype(np.int64)
    for c in ("pos", "y", "cls", "pix", "l1", "u1", "dg", "pa", "pb", "vi", "vu"):
        df[c] = df[c].astype(np.int64)
    df["p0"] = df["py"] / float(2 ** 24)
    df["bits_prod"] = -np.log2(df["p0"])
    return df


def add_ctx(df, replay_params):
    """Recompute the production context per row from the coded history."""
    y = df["y"].to_numpy(np.int64)
    n = len(df)
    prev = np.zeros(n, np.int64)
    prev2_ = np.zeros(n, np.int64)
    prev3_ = np.zeros(n, np.int64)
    prev[1:] = y[:-1]
    prev2_[2:] = y[:-2]
    prev3_[3:] = y[:-3]
    # replay params 7 = backend-7 family (also the statistical-family control)
    nctx = {4: 8, 5: 16, 6: 20, 7: 40}[replay_params]
    refine = replay_params in (6, 7)
    keys = np.empty(n, np.int64)
    if nctx == 8:
        keys = np.array([bucket(p) for p in prev], np.int64)
    else:
        pb = np.array([bucket(p) for p in prev], np.int64)
        band2 = (pb >= 0) * 0  # placeholder replaced below
        band2 = np.array([1 if bucket(p) >= 3 else 0 for p in prev2_], np.int64)
        base = pb | (band2 << 3)
        if refine:
            heavy = pb == 7
            band3 = np.array([1 if bucket(p) >= 3 else 0 for p in prev3_], np.int64)
            base = np.where(heavy & (band2 == 0), 16 + band3, base)
            base = np.where(heavy & (band2 == 1), 18 + band3, base)
        keys = base
    cls = df["cls"].to_numpy(np.int64)
    ctx = np.where((replay_params == 7) & (cls == 1), keys + 20, keys)
    df["bctx"] = keys
    df["ctx"] = ctx
    return df


def check_mirror(stem, df):
    """The exactness gate: Python ctx vs the in-crate dump (must be 1.0)."""
    path = os.path.join(MIRROR, f"{stem}-ctx.csv.gz")
    if not os.path.exists(path):
        return None
    m = pd.read_csv(path)
    if len(m) != len(df):
        raise SystemExit(f"mirror {stem}: rows {len(m)} != trace {len(df)}")
    yeq = (m["y"].to_numpy(np.int64) == df["y"].to_numpy(np.int64)).all()
    if not yeq:
        raise SystemExit(f"mirror {stem}: symbol sequence mismatch")
    ok = (m["bctx"].to_numpy(np.int64) == df["bctx"].to_numpy(np.int64)) & (
        m["ctx"].to_numpy(np.int64) == df["ctx"].to_numpy(np.int64))
    return float(ok.mean())


def oracle_census(df):
    """In-sample regrouping entropies vs production ideal bits (UPPER BOUND)."""
    rows = []
    by = df["y"].to_numpy(np.int64)
    bp = df["bits_prod"].to_numpy(np.float64)
    parts = {
        "ctx": df["ctx"],                              # production partition
        "bctx_cls": (df["bctx"], df["cls"]),           # class composition
        "bctx_cls_lane": (df["bctx"], df["cls"], df["lane"]),
        "bctx_cls_run": (df["bctx"], df["cls"], df["run"]),
        "ctx_mode": (df["ctx"], df["mode"]),
        "ctx_flat": (df["ctx"], df["flat"]),
        "ctx_paeq": (df["ctx"], df["paeq"]),
        "bctx_cls_lane_run": (df["bctx"], df["cls"], df["lane"], df["run"]),
    }
    for name, cols in parts.items():
        if isinstance(cols, pd.Series):
            keys = cols.to_numpy()
        else:
            keys = cols[0].to_numpy()
            for c in cols[1:]:
                keys = keys * 1024 + c.to_numpy(np.int64)
        # oracle bits for the observed symbols: -log2(count/total), vectorized
        jk = keys * 512 + by
        jk_u, inv = np.unique(jk, return_inverse=True)
        counts = np.bincount(inv).astype(np.float64)
        cnt = counts[inv]
        bins_u = jk_u // 512
        ub, uidx = np.unique(bins_u, return_inverse=True)
        bintot = np.bincount(uidx, weights=counts)
        tot_v = bintot[uidx][inv]
        bits_o = -np.log2(cnt / tot_v)
        bits_o = np.where(np.isfinite(bits_o), bits_o, 8.0)
        net = (bp - bits_o).sum() / 8.0        # bytes
        pos = np.clip(bp - bits_o, 0, None).sum() / 8.0
        rows.append({
            "family": f"O_{name}", "bins": len(ub),
            "oracle_net_b": round(net, 2), "oracle_pos_b": round(pos, 2),
        })
    return pd.DataFrame(rows)


def prequential_counts(binvals, sym):
    """Vectorized prequential Laplace probability of sym under its bin table.

    Count of (bin, symbol) pairs strictly BEFORE this row / (rows-before
    in bin + 256), alpha = 1 (Laplace, 256-way alphabet).
    """
    key = binvals * 256 + sym
    ones = pd.Series(np.ones(len(key), np.float64))
    cum = ones.groupby(key).cumsum()               # incl. current
    nbin = ones.groupby(binvals).cumsum()          # incl. current
    c_before = cum - 1
    n_before = nbin - 1
    p = (c_before + ALPHA) / (n_before + 256.0)
    return p.to_numpy(np.float64)


def causal_gains(df, fam_bins):
    """Prequential corrector census. Returns per-row gain arrays at each λ."""
    y = df["y"].to_numpy(np.int64)
    p0 = df["p0"].to_numpy(np.float64)
    out = {}
    for name, bins in fam_bins.items():
        if bins is None:
            out[name] = None
            continue
        pc = prequential_counts(bins, y)
        gains = {}
        for lam in LAMBDAS:
            pm = (1.0 - lam) * p0 + lam * pc
            bits = -np.log2(pm)
            gains[lam] = df["bits_prod"].to_numpy(np.float64) - bits
        out[name] = gains
    return out


def build_features(df, replay_params, control):
    """Decoder-accessible feature bins for the pre-registered families."""
    cls = df["cls"].to_numpy(np.int64)
    lane_raw = df["lane"].to_numpy(np.int64)          # 0,1,2 or 255 framing
    lane = np.where(lane_raw == 255, 3, lane_raw)
    mode = df["mode"].to_numpy(np.int64)
    bctx = df["bctx"].to_numpy(np.int64)
    ctx = df["ctx"].to_numpy(np.int64)
    vi = df["vi"].to_numpy(np.int64)
    vu = df["vu"].to_numpy(np.int64)
    l1 = df["l1"].to_numpy(np.int64)
    u1 = df["u1"].to_numpy(np.int64)
    dg = df["dg"].to_numpy(np.int64)
    pa = df["pa"].to_numpy(np.int64)
    ok = ((vi & 1) != 0) & ((vu & 1) != 0) & ((vi >> 6) != 0)
    df["flat"] = np.where(ok, ((np.abs(u1 - dg) <= 2) & (np.abs(l1 - dg) <= 2)).astype(np.int64), 2)
    df["paeq"] = np.where(ok, (pa == l1).astype(np.int64), 2)
    # class-run position bucket + distance since class change
    n = len(df)
    run = np.zeros(n, np.int64)
    dist = np.zeros(n, np.int64)
    last_cls = -1
    last_change = 0
    runpos = 0
    cl = cls.tolist()
    for i in range(n):
        c = cl[i]
        if c != last_cls:
            runpos = 0
            dist[i] = i - last_change if last_cls != -1 else n
            last_change = i if last_cls != -1 else 0
            last_cls = c
        else:
            runpos += 1
            dist[i] = i - last_change
        run[i] = min(runpos, 3)
    df["run"] = run
    dbuck = np.digitize(dist, [1, 2, 8, 64])   # 0:<=1 1:2 2:3-8 3:9-64 4:>64
    y = df["y"].to_numpy(np.int64)
    fam = {}
    if replay_params == 7:
        # A1 class composition: folded shared class tables (+ production term)
        fam["A1_cls_lane"] = cls * 3 + lane
        # A2 lane-child interactions (diagnostics above the 40-table budget)
        fam["A2_ctx_lanehi"] = ctx * 2 + (lane >= 2).astype(np.int64)
        fam["A2_ctx_paeq"] = ctx * 3 + df["paeq"]
        # A3 within-class transition sharing (shared run/dist tables)
        fam["A3_cls_run"] = cls * 4 + run
        fam["A3_ctx_run"] = ctx * 4 + run
        fam["A3_ctx_dist"] = ctx * 5 + dbuck
        # X cross-terms with the decoder features (HP1's surviving indicator)
        fam["X_ctx_flat"] = ctx * 3 + df["flat"]
        fam["X_ctx_mode"] = ctx * 9 + np.clip(mode, 0, 8)
        # zero-information control
        fam["Z_const"] = np.zeros(n, np.int64)
    else:
        fam["A1_cls_lane"] = cls * 3 + lane
        fam["A3_cls_run"] = cls * 4 + run
        fam["X_ctx_mode"] = ctx * 9 + np.clip(mode, 0, 8)
        fam["Z_const"] = np.zeros(n, np.int64)
    return fam


def main():
    os.makedirs(OUT, exist_ok=True)
    ledger = pd.read_csv(os.path.join(TRACES, "ledger.csv"))
    ledger["control"] = ledger["control"].astype(str).str.lower().isin(("true", "1"))
    ledger["replay_params"] = pd.to_numeric(ledger["replay_params"], errors="coerce")
    ledger = ledger[ledger.replay_params.notna()].copy()
    ledger["replay_params"] = ledger["replay_params"].astype(np.int64)
    mix_files = ledger[(~ledger.control) & (ledger.replay_params == 7)]
    ctrl_files = ledger[ledger.control & (ledger.replay_params == 7) & (ledger.rows > 0)]
    print(f"ledger: {len(ledger)} files; mix {len(mix_files)}; controls {len(ctrl_files)}")

    # ---- stage 2: ledger cross-check
    worst = 0.0
    stems = {}
    for rec in ledger.itertuples(index=False):
        replay = int(rec.replay_params)
        if replay != 7 or int(rec.rows) == 0:
            continue
        stem = os.path.basename(rec.file).replace(".png", "")
        stems[stem] = (replay, int(rec.control), float(rec.a0_ideal_bits))
        df = load_trace(stem)
        add_ctx(df, replay)
        bits = df["bits_prod"].sum()
        if abs(bits - rec.a0_ideal_bits) > 0.02:
            print(f"  ledger drift {stem}: {bits:.2f} vs {rec.a0_ideal_bits}")
            worst = max(worst, abs(bits - rec.a0_ideal_bits))
    print(f"ledger cross-check: worst absolute drift {worst:.3f} bits (rounding-tolerant)")
    anchor = sum(a8[2] for a8 in stems.values()) / 8.0
    mix_only = sum(v[2] for v in stems.values() if v[1] == 0) / 8.0
    print(f"P2 population P0 anchor: mix {mix_only:.1f} B, +controls {anchor:.1f} B "
          f"(X1L L0 vintage reference {ANCHOR_MIX_MODEL_COST_BYTES:.1f} B — different vintage/population, context only)")

    # ---- stage 1: mirror
    mirror_rows = []
    for stem, (replay, _ctrl, _a0) in stems.items():
        df = load_trace(stem)
        add_ctx(df, replay)
        frac = check_mirror(stem, df)
        mirror_rows.append((stem, frac))
    verified = [(s, f) for s, f in mirror_rows if f is not None]
    if verified:
        print(f"mirror: {len(verified)} file(s) checked; min agreement "
              f"{min(f for _, f in verified):.6f}")
        bad = [s for s, f in verified if f != 1.0]
        if bad:
            raise SystemExit(f"mirror agreement < 1.0: {bad}")
    else:
        print("mirror: no ctx dumps found (run mnf17_p2ab::p2ab_ctx_dump)")

    # ---- stages 3-4: oracle + causal
    fam_rows, attr_rows = [], []
    pop_totals = {"mix": 0.0, "control": 0.0}
    pop_rows = {"mix": 0, "control": 0}
    per_fam_pos = {}
    per_fam_net = {}
    for prefix in ("mix", "control"):
        for stem, (replay, ctrl, _a0) in stems.items():
            if (prefix == "mix") != (ctrl == 0):
                continue
            df = load_trace(stem)
            add_ctx(df, replay)
            fam = build_features(df, replay, ctrl == 1)
            # oracle census per file (population-diagnostic)
            orc = oracle_census(df)
            orc.insert(0, "file", stem)
            orc.insert(1, "pop", prefix)
            fam_rows.append(orc.assign(kind="oracle"))
            # causal census (Z_const = zero-information control bin)
            fam_bins = {k: v for k, v in fam.items()}
            gains = causal_gains(df, fam_bins)
            pop_totals[prefix] += df["bits_prod"].sum() / 8.0
            pop_rows[prefix] += len(df)
            # per family, per lambda: net / positive
            for name, gr in gains.items():
                for lam, g in gr.items():
                    key = (prefix, name, lam)
                    per_fam_pos[key] = per_fam_pos.get(key, 0.0) + np.clip(g, 0, None).sum() / 8.0
                    per_fam_net[key] = per_fam_net.get(key, 0.0) + g.sum() / 8.0
            # argmax attribution at fixed λ=0.1 (pre-registered fixed pool)
            lam = 0.1
            fams = list(fam_bins)
            G = np.vstack([gains[n][lam] for n in fams])
            best = G.argmax(axis=0)
            bestv = G.max(axis=0)
            posidx = bestv > 1e-12
            for fi, n in enumerate(fams):
                sel = posidx & (best == fi)
                attr_rows.append({
                    "pop": prefix, "file": stem, "family": n,
                    "rows": int(sel.sum()),
                    "gain_b": round(bestv[sel].sum() / 8.0, 4),
                })
    # console summary
    print("\n== per-family cumulative (bytes; net | positive-only) ==")
    for k in sorted(per_fam_net):
        if k[2] == 0.1:
            print(f"{k[0]:8s} {k[1]:16s} net {per_fam_net[k]:12.2f}  pos {per_fam_pos[k]:12.2f}")
    att = pd.DataFrame(attr_rows)
    if len(att):
        piv = att[att.gain_b != 0].groupby(["pop", "family"], as_index=False).agg(
            rows=("rows", "sum"), gain_b=("gain_b", "sum"))
        piv["pos_share_pct"] = [
            round(100.0 * g / max(pop_totals[p], 1e-9), 4)
            for p, g in zip(piv["pop"], piv["gain_b"])]
        print("\n== attribution (λ=0.1, argmax-exclusive) ==")
        print(piv.to_string(index=False))
        att.to_csv(f"{OUT}/attribution-perfile.csv", index=False)
    pd.concat(fam_rows).to_csv(f"{OUT}/oracle-census.csv", index=False)
    res = pd.DataFrame([
        {"pop": k[0], "family": k[1], "lam": k[2], "net_b": per_fam_net[k], "pos_b": per_fam_pos[k]}
        for k in sorted(per_fam_net)])
    res.to_csv(f"{OUT}/pools.csv", index=False)
    print("\npool totals:")
    print(f"  mix model cost (P0) {pop_totals['mix']:.1f} B over {pop_rows['mix']} rows")
    print(f"  ctrl model cost     {pop_totals['control']:.1f} B over {pop_rows['control']} rows")
    mix_net = [v for (p, _f, _l), v in per_fam_net.items() if p == "mix" and _l == 0.1]
    print(f"  entry floor: causal NET pool >= 1000 B (mix, lambda=0.1) -> "
          f"{'FIRE' if max(mix_net, default=-1e9) >= 1000 else 'EMPTY'}")


if __name__ == "__main__":
    main()
