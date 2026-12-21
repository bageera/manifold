#!/usr/bin/env python3
"""MNF-DP2 manifest builder. Preparation manifest covers docs + probes only
(no fixtures, no clock, no evidence — those join the post-execution
manifest)."""
import hashlib, time
from pathlib import Path

D = Path(__file__).resolve().parent
REPO = Path("/Users/jbilla/projects/blacktech/manifold")

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def build(post_exec=False):
    lines = ["# MNF-DP2 SHA-256 MANIFEST", "",
             "Preparation manifest (pre-execution): covers the frozen docs and the",
             "probe module. Evidence/, population.json and .clock.json join at the",
             "post-execution manifest.", ""]
    items = []
    for rel in ["dp2_probes.py", "manifest.py"]:
        p = D / rel
        if p.exists():
            items.append(("research/dp2/" + rel, sha(p)))
    for rel in ["docs/mnf-dp2-protocol.md", "docs/mnf-dp2-distinctness.md",
                "docs/mnf-dp2-population.md"]:
        p = REPO / rel
        if p.exists():
            items.append((rel, sha(p)))
    lines += ["| artifact | sha256 |", "| --- | --- |"]
    for name, s in items:
        lines.append("| %s | %s |" % (name, s))
    lines += ["", "Generated %s (utc)%s" % (
        time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        " — POST-EXECUTION manifest" if post_exec else " — PRE-EXECUTION manifest")]
    (D / "MANIFEST.md").write_text("\n".join(lines) + "\n")
    return len(items)

if __name__ == "__main__":
    print("manifest entries:", build())
