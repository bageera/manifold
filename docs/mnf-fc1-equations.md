# MNF-FC1 PC-01 — Production probability-construction equations (extracted verbatim)

Source of truth: v1.17.2 sources `src/mix_coder.rs` (backend 4 = v1.13.0
file-format contract; backend 6 = MNF13-R9-E warm composition). Every
f64 operation is IEEE-754 double, evaluated in the written order (Rust
does no fast-math contraction). These equations are extracted, not
invented; PC-01's evidence twin (`p1b::fc1_dump`, cfg(test)) validates
this document byte-exactly via the independent Python replay
(`research/fc1/fc1_py.py`).

## 2.0 State initialization (MixCtx::new)

    fast[0..256] = 1; slow[0..256] = 1
    sf = 256; ss = 256        (maintained sums, Σfast and Σslow)
    log_w = 0.0               (f64)
    nlocal = 0; parent = NO_PARENT (0xFF) until build_parent_tree

Caps: backend 4 cap_fast = 4096, cap_slow = 65536; backends 6/7
cap_fast = 32768, cap_slow = 1048576.

## 2.1 Context probability vector (MixCtx::probs)

    tf = float(sf); ts = float(ss)
    wf = 1 / (1 + exp(−log_w))                       ← f64, libm exp
    p[i] = trunc( (wf·(fast[i]/tf) + (1−wf)·(slow[i]/ts)) · 2^24 )
           (f64 `as u64` cast: NaN→0, negative→0, saturating)
    sum = Σp;  p[0] += 2^24 − sum                    (remainder to slot 0)
    dense = first argmax of p
    zeros = #{i : p[i] = 0}
    p[dense] = max(p[dense], 1 + zeros)              (densest funds repairs)
    p[i] = 1 for every zero slot                     (frequency repair;
      every symbol decodable; Σp = 2^24 exactly, never exceeds 2^32)

First-call semantics (empty context): fast=slow=[1], sf=ss=256 ⇒
p = uniform 65536 ×256, NOT a delta vector (validated by dump).

## 2.2 Warm-parent mix (backends 6/7 only; probs_with)

Active iff warm_n0 = 12 is set AND nlocal < 256 (WARM_COLD_WINDOW)
AND parent ≠ 0xFF:

    λ = warm_n0 / (warm_n0 + nlocal)                 (f64 division)
    q[i] = trunc( (1−λ)·base[i] + λ·parent[i] )      (mix_vecs f64)
    then the SAME rebalance as §2.1 (sum → slot 0 remainder, dense
    funds 1+zeros, zero slots → 1)

Otherwise probs_with = base (backends 4/5: byte-identical plain shape).

## 2.3 Context key (mix_ctx_key; deterministic, causal)

Bucket rule (shared): b(x) = 0 (x=0); 1 (1–2); 2 (3–5); 3 (6–11);
4 (12–24); 5 (25–48); 6 (49–96); 7 (97+).

    backend 4:            key = b(prev)
    backend 5 (nctx=16):  key = b(prev) | (b(prev2) ≥ 3) << 3
    backend 6 (nctx=20):  as backend 5, except heavy band b(prev)=7:
                          key = 16 + (b(prev3)≥3) if b(prev2) < 3
                              = 18 + (b(prev3)≥3) otherwise

## 2.4 Parent tree (build_parent_tree; backends 6/7)

For k in 8..nctx: parent[k] = k & 7; then parent[16]=7, parent[17]=7;
parent[18]=15, parent[19]=15. Backend 4/5: no parents (all 0xFF).

## 2.5 Per-symbol update (step; integer + float parts)

    si = symbol
    pf = max(fast[si]/tf, 1e−9); ps = max(slow[si]/ts, 1e−9)   (f64)
    log_w ← clamp(log_w + 0.15·(ln pf − ln ps), −20, +20)      (libm ln;
      the ONLY inexact-by-reimplementation step — validated via the
      dumped f64 bit trajectory, structural checks only)
    fast[si] += 32; sf += 32; slow[si] += 32; ss += 32   (COUNT_INC=32)
    nlocal ← nlocal + 1 (saturating u64)
    if sf > cap_fast: fast[i] = (fast[i]+1) >> 1 ∀i; sf = Σfast   (half,
      ceiling: +1 before shift — exact repair of the halving remainder)
    if ss > cap_slow: slow[i] = (slow[i]+1) >> 1 ∀i; ss = Σslow

C4-A property (already proven, re-asserted by the replay): the
maintained sf/ss equal Σfast/Σslow at every transition.

### 2.5b Sharing (share_step; backend 6/7)

After the child's step, the parent ALSO takes the symbol's step (one
chain level; decode replicates the order).

## 2.6 Coding intervals

The production vector feeds
`ContiguousCategoricalEntropyModel::<u32, _, 24>::from_nonzero_fixed_
point_probabilities(p32, false)` (constriction): a 24-bit fixed-point
categorical with cumulative table cdf built from the already-sums-to-
2^24 vector; range-coder interval updates are the constriction queue
coder's exact 24-bit integer arithmetic (documented upstream; the
wire-level parity anchor is the production wire digest, byte-identical
to v1.17.2 by construction — this extraction changes nothing).

## 2.7 Validation scope (disclosed)

The Python replay consumes the dumped (log_w, wf) f64 bit patterns per
byte (libm ln/exp cannot be re-implemented bit-exactly in a second
language) and reproduces, byte-exactly: the key selection, the blend
(incl. first-call NaN handling and the exact `f64 as u64` cast
semantics), the warm mix and λ, the rebalance/repair, the integer
state transitions, rescale triggers and halving, maintained sums, and
the parent-sharing order. The EWA float update (§2.5's ln/exp) is
validated structurally (clamp bounds and update direction across the
whole dump).
