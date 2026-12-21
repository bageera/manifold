#!/usr/bin/env python3
"""MNF-DP1 MANIFEST builder: SHA-256 over committed artifacts + fixture digests."""
import hashlib, json, time
from pathlib import Path
import dp1_harness as h

D = Path(__file__).resolve().parent
REPO = Path("/Users/jbilla/projects/blacktech/manifold")

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def build():
    lines = ["# MNF-DP1 SHA-256 MANIFEST", "",
             "Frozen at execution close (population.json fixture digests are the",
             "authoritative fixture hashes; the .bin files are regenerable from the",
             "committed harness and excluded from git).", ""]
    items = []
    for rel in ["dp1_harness.py", "dp1_run.py", "baseline.py", "lane_m.py", "lane_s.py",
                "lane_a.py", "lane_r.py", "lane_e.py", "lane_c.py", "summary.py",
                "manifest.py", "population.json", ".clock.json"]:
        p = D / rel
        if p.exists():
            items.append((rel, sha(p)))
    ev = D / "evidence"
    for sub in ("", "raw"):
        d = ev / sub if sub else ev
        if not d.exists():
            continue
        for p in sorted(d.glob("*.csv")) if sub == "" else []:
            items.append(("evidence/" + sub + "/" + p.name, sha(p)))
    for p in sorted((ev / "raw").glob("*.json")):
        items.append(("evidence/raw/" + p.name, sha(p)))
    for p in sorted((D / "summary").glob("*")):
        if p.is_file() and p.name != "MANIFEST.md":
            items.append(("summary/" + p.name, sha(p)))
    for rel in ["docs/mnf-dp1-protocol.md", "docs/mnf-dp1-distinctness.md",
                "docs/mnf-dp1-population.md", "docs/mnf-dp1-record.md",
                "docs/mnf-research-ledger.md", "CHANGELOG.md"]:
        p = REPO / rel
        if p.exists():
            items.append((rel, sha(p)))
    lines += ["| artifact | sha256 |", "| --- | --- |"]
    for name, s in items:
        lines.append("| %s | %s |" % (name, s))
    lines += ["", "Generated %s (utc)" % time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())]
    (D / "MANIFEST.md").write_text("\n".join(lines) + "\n")
    return len(items)
