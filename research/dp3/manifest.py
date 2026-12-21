#!/usr/bin/env python3
"""MNF-DP3 manifest builder. Preparation manifest: docs + probes (fixtures,
dumps, clock and evidence join at the post-execution manifest)."""
import hashlib, time
from pathlib import Path

D = Path(__file__).resolve().parent
REPO = Path("/Users/jbilla/projects/blacktech/manifold")

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def build():
    lines = ["# MNF-DP3 SHA-256 MANIFEST", "",
             "PRE-EXECUTION manifest: frozen docs + probes only. population.json,",
             ".clock.json, dumps/, evidence/ and summary/ join at close.", ""]
    items = []
    for rel in ["dp3_probes.py", "manifest.py"]:
        p = D / rel
        if p.exists():
            items.append(("research/dp3/" + rel, sha(p)))
    for rel in ["docs/mnf-dp3-protocol.md", "docs/mnf-dp3-distinctness.md",
                "docs/mnf-dp3-population.md"]:
        p = REPO / rel
        if p.exists():
            items.append((rel, sha(p)))
    lines += ["| artifact | sha256 |", "| --- | --- |"]
    for name, s in items:
        lines.append("| %s | %s |" % (name, s))
    lines += ["", "Generated %s (utc) — PRE-EXECUTION manifest" % time.strftime(
        "%Y-%m-%dT%H:%M:%SZ", time.gmtime())]
    (D / "MANIFEST.md").write_text("\n".join(lines) + "\n")
    return len(items)

if __name__ == "__main__":
    print("manifest entries:", build())
