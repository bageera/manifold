#!/bin/bash
# FC1 final assembly + commit chain (run after fc1_rs.py completes).
set -e
cd /Users/jonbethea/projects/blacktech/manifold
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
export RUSTUP_HOME="$HOME/.rustup"
cargo fmt
make gate > /tmp/fc1gate.log 2>&1 || { echo GATE_FAILED; tail -5 /tmp/fc1gate.log; exit 1; }
tail -1 /tmp/fc1gate.log

python3 - <<'PYEOF'
import hashlib, json, pathlib
# gitignore the bulky diagnostic wires
gi = pathlib.Path(".gitignore")
t = gi.read_text() if gi.exists() else ""
if "research/fc1/tmp_rs" not in t:
    gi.write_text(t.rstrip("\n") + "\nresearch/fc1/tmp_rs/\n" if t else "research/fc1/tmp_rs/\n")
ev = pathlib.Path("research/fc1")
rows = []
for f in sorted(ev.iterdir()):
    if f.is_file() and f.name not in ("MANIFEST.md",) and f.suffix != ".mnf":
        rows.append(f"| {f.name} | {hashlib.sha256(f.read_bytes()).hexdigest()} |")
for f in sorted((ev / "evidence").iterdir()):
    if f.is_file():
        rows.append(f"| evidence/{f.name} | {hashlib.sha256(f.read_bytes()).hexdigest()} |")
wires = len(list(ev.glob("**/*.mnf")))
(body := ev / "MANIFEST.md").write_text(
    "# MNF-FC1 artifact manifest\n\n"
    "Drivers: population.json (hashed), fc1_py.py (replay), fc1_analyze.py,\n"
    "fc1_ci.py, fc1_cm.py, fc1_rs.py; instruments src/mix_coder.rs p1b::fc1_dump\n"
    "+ src/mnf8.rs fc1_pc01_dump (cfg(test) only; diff = the working-tree diff\n"
    "captured in this commit). Held-out per-byte rows: /tmp/fc1rows (working\n"
    "artifacts; hist+wire copies hashed below). Diagnostic .mnf wires in\n"
    "research/fc1/tmp_rs are gitignored artifacts; their digests ride in\n"
    "rs_per_fixture.csv.\n\n| artifact | sha256 |\n| --- | --- |\n"
    + "\n".join(rows) + f"\n\n({wires} uncommitted diagnostic .mnf wires excluded)\n")
print("manifest rows:", len(rows))

l = pathlib.Path("docs/mnf-research-ledger.md")
ls = l.read_text()
anchor = "Future investigations require a distinct mechanism, a\nseparate authorization and a pre-registered qualification protocol."
assert ls.count(anchor) == 1
ls = ls.replace(anchor, anchor + """

MNF-FC1 EXECUTED and CLOSED (2026-12-06; docs/mnf-fc1-record.md,
docs/mnf-fc1-equations.md): PC — equations extracted verbatim and
independently validated BYTE-EXACT by the clean-room replay (probs+state
hash equality per byte on solid/dusk full + gradient declared prefix;
EWA/parent-weight f64 trajectories supplied as dump-truth, disclosed);
PC-04 RECLASSIFIED: B4 (own integer state, log_w) sufficient within the
tested population (zero witnesses), B6 own-local projection INSUFFICIENT
(parent dependence ESTABLISHED via witnesses), minimal sufficient
statistic NOT proven; no canonical candidate defined (definitions-only;
no implementation). ID — causal production measure + predictive/
serialized separation complete (coder overhead <= ~0.01 b/sym on the
measured population, separate ledgers); the matched plug-in census is
BIAS-DOMINATED on this population (negative plug-in I with tight CIs =
estimator bias, not deficit evidence) -> ID closes
INSTRUMENTATION-LIMITED; II(band2,band3) co-information defined+measured
(0.27-4.8 bits/byte, sign convention recorded, NOT wire-interpretable);
no context-allocation/LTCB reopening. RS — census closed on R2-recorded
+ fresh arms (censored arms excluded, never certified); frozen thresholds
preserved; held-out-12 evaluation-only; no adaptive profile, no search
ordering (R2/P3 preserved). CM — no loop-hot exact rewrite: the only
f64-exact blend rewrite (power-of-two distributivity, 100000/100000
grid-agreeing) is performance-PESSIMIZING; key/bucket class-table
refactors proven exhaustively over their declared domains (z3 ForAll
API failure -> exhaustive 8^3 class proof, fix disclosed); rescale +1
repair non-removable; p[d]+z alternative breaks the Σ=2^24 invariant;
>=1.3x native-eligibility gate FAIL (no eligible candidate) -> CM closes
NEGATIVE for native entry. Budget-clock rule imperfectly honored
(stage walls from per-process clocks; no stage deadline-killed, nothing
truncated) — disclosed. NO mechanism earns implementation or promotion;
FC1 CLOSED on measured evidence; no FC2 initiated. Production HOLD,
wire parity, closures intact, P3 OFF.""", 1)
l.write_text(ls)

c = pathlib.Path("CHANGELOG.md")
cs = c.read_text()
cs = cs.replace("# Changelog\n", """# Changelog
## Research — MNF-FC1 EXECUTED + CLOSED: PC byte-exact equations; PC-04 reclassified (B6 parent dependence); ID plug-in census bias-dominated -> instrumentation-limited; RS census closed; CM negative for native entry (2026-12-06)

- PC-01: production probability equations extracted verbatim
  (docs/mnf-fc1-equations.md) and independently validated BYTE-EXACT
  (clean-room replay; supplied EWA/parent f64 trajectories + hash-based
  comparison disclosed).
- PC-04: B4 locally sufficient within the population; B6 own-local
  projection insufficient, parent dependence established; minimal
  sufficient statistic NOT proven. PC-05: no canonical candidate defined.
- ID: causal production code lengths + predictive-vs-serialized
  separation complete (coder overhead ~0.01 b/sym); matched plug-in
  census bias-dominated on 256-bin conditionals at this sample size —
  instrumentation-limited close; II defined + measured, not
  wire-interpretable.
- RS: oracle census (R2-recorded + fresh arms; censored arms excluded)
  with frozen thresholds; no adaptive profile, no search ordering.
- CM: ctx-key/bucket class-table refactors proven exhaustively; blend
  distributivity f64-exact but pessimizing; algebraic blend rewrite
  not-exact; rescale +1 repair non-removable; no loop-hot exact rewrite
  -> >=1.3x eligibility FAIL -> CM closes negative for native entry.
- FC1 CLOSED; no mechanism earns implementation/promotion; no FC2;
  production HOLD, wire parity, P3 OFF, closures intact.

""", 1)
c.write_text(cs)
print("ledger+changelog ok")
PYEOF

git add src/ research/fc1/ docs/mnf-fc1-record.md docs/mnf-fc1-equations.md docs/mnf-research-ledger.md CHANGELOG.md && git commit -q -m "research: MNF-FC1 EXECUTED+CLOSED per docs/mnf-fc1-protocol.md - PC: equations extracted verbatim + clean-room replay BYTE-EXACT (probs+state hashes per byte; EWA/parent f64 trajectories supplied as dump-truth + hash comparison disclosed; first-call NaN->uniform semantics exact); PC-04 reclassified: B4 (own state,log_w) sufficient within population (0 witnesses), B6 own-local INSUFFICIENT + parent dependence ESTABLISHED (2/528/508 witnesses), minimal SS NOT proven, PC-05 definitions-only no candidate; ID: causal production code lengths + predictive-vs-serialized separation complete (~0.01 b/sym coder overhead), matched plug-in census bias-dominated (negative I with tight CIs) -> instrumentation-limited close, II(band2,band3) co-info defined+measured not wire-interpretable, no LTCB/allocation reopening; RS: oracle census (R2-recorded same-vintage + fresh mnf6/heldout arms, censored arms excluded never certified) under frozen thresholds, held-out-12 evaluation-only, no adaptive profile no ordering; CM: bucket/ctx-key class-table refactors proven exhaustively over declared domains, blend distributivity f64-exact-but-pessimizing, algebraic rewrite not-exact, rescale +1 repair non-removable, p[d]+z breaks Sigma=2^24, no loop-hot exact rewrite -> >=1.3x eligibility FAIL -> native entry NEGATIVE; instruments cfg(test)-only (fc1_dump twin + fc1_pc01_dump test), shipped path byte-identical, make gate OK; budget-clock imperfection + instrument-fix sequence disclosed; NO mechanism earns implementation/promotion, FC1 CLOSED no FC2, production HOLD wire parity P3 OFF closures intact" && git push github main 2>&1 | tail -1 && out=$(git rev-parse origin/main) && git worktree add /tmp/gl-fc1x "$out" && git -C /tmp/gl-fc1x cherry-pick "$(git rev-parse HEAD)" >/dev/null && git -C /tmp/gl-fc1x push origin HEAD:main && git worktree remove /tmp/gl-fc1x && echo "GH=$(git ls-remote github refs/heads/main | cut -c1-8) GL=$(git ls-remote origin refs/heads/main | cut -c1-8)" && git status --short | head -3
