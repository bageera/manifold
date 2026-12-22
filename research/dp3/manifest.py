#!/usr/bin/env python3
"""MNF-DP3 manifest builder. Preparation manifest: docs + probes (fixtures,
dumps, clock and evidence join at the post-execution manifest)."""
import hashlib, time
from pathlib import Path

D = Path(__file__).resolve().parent
DUMPS = D / "dumps"
REPO = Path("/Users/jbilla/projects/blacktech/manifold")

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def build():
    lines = ["# MNF-DP3 SHA-256 MANIFEST", "",
             "POST-EXECUTION manifest: frozen docs + probes + record +",
             "population.json + .clock.json + production dumps + evidence +",
             "summary.", ""]
    items = []
    for rel in ["dp3_probes.py", "dp3_run.py", "dp3_rungs.py", "manifest.py",
                "regression_checks.py"]:
        p = D / rel
        if p.exists():
            items.append(("research/dp3/" + rel, sha(p)))
    for rel in ["docs/mnf-dp3-protocol.md", "docs/mnf-dp3-distinctness.md",
                "docs/mnf-dp3-population.md", "docs/mnf-dp3-record.md"]:
        p = REPO / rel
        if p.exists():
            items.append((rel, sha(p)))
    for rel in ["research/dp3/population.json", "research/dp3/.clock.json"]:
        p = REPO / rel
        if p.exists():
            items.append((rel, sha(p)))
    for p in sorted((D / "evidence" / "raw").glob("d3_*.json")):
        items.append(("research/dp3/evidence/raw/" + p.name, sha(p)))
    for p in sorted((D / "summary").glob("*")):
        items.append(("research/dp3/summary/" + p.name, sha(p)))
    for p in sorted(DUMPS.glob("*.gz")) + sorted(DUMPS.glob("*.vec")) + \
            sorted(DUMPS.glob("ledger.csv")):
        items.append(("research/dp3/dumps/" + p.name, sha(p)))
    lines += ["| artifact | sha256 |", "| --- | --- |"]
    for name, s in items:
        lines.append("| %s | %s |" % (name, s))
    lines += ["", "Generated %s (utc) — POST-EXECUTION manifest" % time.strftime(
        "%Y-%m-%dT%H:%M:%SZ", time.gmtime())]
    (D / "MANIFEST.md").write_text("\n".join(lines) + "\n")
    return len(items)

if __name__ == "__main__":
    print("manifest entries:", build())
