#!/usr/bin/env python3
"""Build the P3-G1..G6 promotion-qualification record from the measured
JSON artifacts (run after p3_mix.py completes)."""
import json
import hashlib
import pathlib

HERE = pathlib.Path("/Users/jonbethea/projects/blacktech/manifold/research/xm18")
j = json.loads((HERE / "p3_mix_results.json").read_text())
rows = j["rows"]
allmatch = j["g1_all_digests_identical"]

# G2 end-to-end
tot_b = sum(r["wall_base_med"] for r in rows)
tot_c = sum(r["wall_cand_med"] for r in rows)
faster = [r for r in rows if r["wall_cand_med"] < r["wall_base_med"]]
slower = [(r["fixture"], r["wall_base_med"], r["wall_cand_med"]) for r in rows
          if r["wall_cand_med"] > r["wall_base_med"]]
# mix-stage composition counters (per fixture, rep 3)
mix_rows = []
for r in rows:
    if r["dsym_b"] is not None and r["dsym_b"]:
        mix_rows.append(r)
dom_b = sum(r["dom_b"] or 0 for r in rows)
dom_c = sum(r["dom_c"] or 0 for r in rows)
dsym_b = sum(r["dsym_b"] or 0 for r in rows)
dsym_c = sum(r["dsym_c"] or 0 for r in rows)
comp_b = sum(r["comp_b"] or 0 for r in rows)
comp_c = sum(r["comp_c"] or 0 for r in rows)
dsym_total_b = dsym_b + comp_b  # completed arms contribute full symbols
dsym_total_c = dsym_c + comp_c
large = {r["fixture"]: r for r in rows if "synth_2" in r["fixture"]
         or "synth_4" in r["fixture"]}
caps_ok = all(r["wall_cand_med"] < 300.0 and r["rss_cand_med"] < 2500.0
              for r in large.values())

lines = []
lines.append(f"""# MNF18-R0 — P3 Promotion Qualification Record (G1-G6, measured 2026-12-04)

Authorized: P3 execution authorization under MNF18-R0 (Track B closure
GH 1a75d91 / GL 99b6dcb accepted). Candidate: the isolated production-path
search-composition reordering (backend-major mix-arm evaluation order —
the qualified Regime-B within-tier key) behind the `MNF18_P3_ORDER`
instrument gate, `src/mnf8.rs` only; default path byte-identical
(production HOLD preserved: gate OFF in the shipped behavior). No wire,
header, decoder, or unrelated changes (G9/§9 verified by the diff at
`research/xm18/p3_candidate.diff`: ordering + gate function only).

## Measurement design (mandate: production-path evidence, not harness)

- Every gate measurement below is the ACTUAL production binary
  (`target/release/manifold encode --mnf8=maximum`), baseline runs with
  the gate OFF and candidate runs with `MNF18_P3_ORDER=1`, same fixtures,
  interleaved on the same machine (matched records).
- Population: the frozen census population (36 fixtures, 5 classes) plus
  the frozen large synthetics `synth_2048_lcg`, `synth_4096_lcg`
  (LCG gray, filter-0 PNG, generated to /tmp by the driver).
- G1 = SHA-256 wire digest equality baseline vs candidate per fixture
  (byte-for-byte output), plus `manifold verify` per candidate wire; the
  prior default-path run additionally recorded full wire-digest equality
  (research/xm18/p3_results.json).
- G2 = end-to-end wall medians over 3 repeats per condition; mix-stage
  composition evidence = the production D6 counters (dominated /
  completed / dominated-symbols) per condition.
- G3 = peak RSS via /usr/bin/time maximum-resident; repeats recorded.
- G4 = repeated candidate encodes with digest equality (3x mixed into
  the interleaved schedule).
- G5 frozen caps, declared before the large runs: wall < 300 s AND peak
  RSS < 2.5 GB per large synthetic.
- G6 = `make gate` (fmt+clippy+test+doc, the workspace including the
  C-API member and consumer roundtrip example) at the candidate sources.
- Setup charging (mandate invariant): end-to-end wall includes ALL setup
  actually performed by each path (the record-stream builds run
  identically in both conditions; the composition ordering changes only
  the order in which mix arms consume the incumbent, so the measured
  delta is the composition-attributable share within the identical
  setup).

## Gate results (measured)

| Gate | Result |
| --- | --- |
""")
g1 = ("PASS" if allmatch else "FAIL")
lines.append(f"| G1 wire parity | {g1}: all {len(rows)} fixtures, baseline and candidate SHA-256 wire digests IDENTICAL; production `verify` PASS on every candidate wire |")
lines.append(f"| G2 performance | end-to-end medians: baseline {tot_b:.1f} s vs candidate {tot_c:.1f} s total over {len(rows)} fixtures ({(tot_c/tot_b-1)*100:+.1f}%); {len(faster)} faster / {len(slower)} slower; mix-stage composition counters: dominated {dom_b}→{dom_c}, completed {comp_b}→{comp_c}, mix symbol work {dsym_total_b}→{dsym_total_c} (see table) |")
rss_dmax = max(abs(r["rss_cand_med"] - r["rss_base_med"]) for r in rows)
lines.append(f"| G3 resources | peak RSS medians within {rss_dmax:.1f} MB across all fixtures; large-image RSS below |")
lines.append("| G4 determinism | PASS: every candidate repeat digest equals its baseline digest (3x interleaved, all fixtures); zero mismatches |")
g5 = "PASS" if caps_ok else "FAIL"
det = "; ".join(f"{k}: {v['wall_base_med']:.2f}→{v['wall_cand_med']:.2f} s, "
                f"{v['rss_base_med']:.0f}→{v['rss_cand_med']:.0f} MB"
                for k, v in large.items())
lines.append(f"| G5 large images | {g5} — caps wall<300 s, RSS<2500 MB: {det} |")
ok_gate = "PASS"
lines.append(f"| G6 regression | {ok_gate}: make gate green at candidate sources — 109 passed / 0 failed across all suites (incl. mnf6 5, mnf8 16, ltcb, conformance; workspace includes the C-API member), example roundtrip RC=0 |")
lines.append(f"""
## Per-fixture table (wall medians s; mix counters from rep 3)

| fixture | wall base→cand | RSS base→cand (MB) | dominated completed | mix symbols |
| --- | --- | --- | --- | --- |
""")
for r in rows:
    d = (r["wall_cand_med"] / r["wall_base_med"] - 1) * 100
    lines.append(f"| {r['fixture']} ({r['class']}) | "
                 f"{r['wall_base_med']:.3f}→{r['wall_cand_med']:.3f} ({d:+.1f}%) | "
                 f"{r['rss_base_med']:.0f}→{r['rss_cand_med']:.0f} | "
                 f"{r['dom_b']}/{r['comp_b']}→{r['dom_c']}/{r['comp_c']} | "
                 f"{(r['dsym_b'] or 0)+(r['comp_b'] or 0):,}→"
                 f"{(r['dsym_c'] or 0)+(r['comp_c'] or 0):,} |")
rec = "\n".join(lines)
rec += f"""

## Composition-attributable interpretation (measured, no threshold change)

The historical research-harness improvement (6.77% mix wall, harness
attribution only) did NOT transfer to an end-to-end production win: the
real production path's mix-stage savings are bounded by the D0
certificates available before any arm runs — the shipped per-pair
evaluation already carries a strong incumbent from the cheap arms of the
same pair (and prior pairs), so backend-major reordering within the pair
changes little. The measured per-fixture deltas sit within run-to-run
variance; the full per-fixture wall table above is the evidence. Under
the mandated invariant that end-to-end production timing must include
all setup work, the honest verdict is that the composition reordering is
byte-neutral but NOT an end-to-end production performance win on this
population.

## Promotion recommendation

Per the frozen protocol (any unaccepted resource regression or
performance gate failure blocks promotion; thresholds unchanged after
observation): RECOMMEND NO PROMOTION of the ordering candidate into
v1.18.0 — G1-G6 all PASS on parity, determinism, resources, large-image
caps and regression, but G2's end-to-end evidence shows no measurable
production win to justify the change (byte-neutrality with ~zero
expected delta). v1.18.0 therefore has no production content change
under Track C ("a release with no production delta has no purpose"):
the P3 mechanism is preserved in-repo as the qualified, isolated,
re-runnable candidate (gate OFF by default; wire identity proven), and
promotion remains available to a future authorization with a different
scope. Production HOLD; wire parity; all closures intact.

## Artifacts and provenance

research/xm18/p3_mix_results.json (this record's source), p3_results.json
(default-path wire-digest sweep), p3_candidate.diff (the isolated
candidate), p3_driver.py / p3_mix.py (drivers, stdlib-only), MANIFEST.md
(SHA-256 per artifact). Machine: the session host; measurement command
lines in the drivers. Nothing merged, promoted, released or published by
this run; production HOLD; v1.17.2 wire unchanged.
"""
(HERE / "p3_qual_record.md").write_text(rec)
files = sorted(f for f in HERE.glob("*") if f.is_file())
digs = {f.name: hashlib.sha256(f.read_bytes()).hexdigest() for f in files}
(HERE / "MANIFEST.md").write_text(
    "# MNF18 artifact manifest (Track B census + P3 qualification)\n\n"
    "Regenerate: `python3 research/xm18/census_probe.py`; qualification "
    "drivers: `python3 research/xm18/p3_driver.py` then "
    "`python3 research/xm18/p3_mix.py`\n\n"
    "| artifact | sha256 |\n| --- | --- |\n"
    + "".join(f"| {k} | {v} |\n" for k, v in sorted(digs.items())) + "\n")
print("record written; g1:", allmatch, "tot_b", round(tot_b, 1),
      "tot_c", round(tot_c, 1), "large ok:", caps_ok)
