#!/usr/bin/env python3
"""MNF-DP4 SHA-256 manifest — PRE-EXECUTION (docs + probes + selftest)."""
import hashlib
import time
from pathlib import Path

D = Path(__file__).resolve().parent
REPO = Path("/Users/jbilla/projects/blacktech/manifold")


def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def build():
    lines = ["# MNF-DP4 SHA-256 MANIFEST", "",
             "PRE-EXECUTION manifest: frozen docs + probes + selftest",
             "evidence only. population, dumps and rung evidence join at",
             "authorized execution.", ""]
    items = []
    for rel in ["dp4_arith.py", "dp4_run.py", "manifest.py"]:
        p = D / rel
        if p.exists():
            items.append(("research/dp4/" + rel, sha(p)))
    for rel in ["docs/mnf-dp4-protocol.md", "docs/mnf-dp4-distinctness.md",
                "docs/mnf-dp4-population.md"]:
        p = REPO / rel
        if p.exists():
            items.append((rel, sha(p)))
    for p in sorted((D / "evidence" / "raw").glob("d4_*.json")):
        items.append(("research/dp4/evidence/raw/" + p.name, sha(p)))
    lines += ["| artifact | sha256 |", "| --- | --- |"]
    for name, h in items:
        lines.append("| %s | `%s` |" % (name, h))
    lines += ["", "Generated %s (utc) — PRE-EXECUTION manifest" % time.strftime(
        "%Y-%m-%dT%H:%M:%SZ", time.gmtime())]
    (D / "MANIFEST.md").write_text("\n".join(lines) + "\n")
    return len(items)


if __name__ == "__main__":
    print("manifest entries:", build())
