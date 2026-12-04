# MNF-XM-0 artifact manifest (independent implementation)

Artifacts generated and verified by `xm0_probe.py` in this directory.
Regenerate: `python3 research/xm0/xm0_probe.py` from the repo root
(downloads the six reference PNGs once into `fixtures/`, then runs all
arms and asserts 98/98 exact reconstruction before writing results).

| artifact | sha256 |
| --- | --- |
| xm0_probe.py | 4d8a5d41709ea536738f2ba5a47b6e25a342d9c92f18ba7e9892dc2049c58293 |
| xm0_results.csv | 42cd286f3d05ce055717ecfaae77bada03d5f001342984a9610d777e4f264dc7 |
| xm0_results.json | 91ffee03ab3c9a824a59e07facf43eb95c608b524358718d4ad330611a3a3355 |

| fixtures/ (reference PNGs, cached) | per-file digests: |
| fixtures/camera.png | b0793d2adda0fa6ae899c03989482bff9a42d3d5690fc7e3648f2795d730c23a |
| fixtures/coins.png | f8d773fc9cfa6f4d8e5942dc34d0a0788fcaed2a4fefbbed0aef5398d7ef4cba |
| fixtures/grass.png | b6b6022426b38936c43a4ac09635cd78af074e90f42ffa8227ac8b7452d39f89 |
| fixtures/moon.png | 78739619d11f7eb9c165bb5d2efd4772cee557812ec847532dbb1d92ef71f577 |
| fixtures/page.png | 341a6f0a61557662b02734a9b6e56ec33a915b2c41886b97509dedf2a43b47a3 |
| fixtures/text.png | bd84aa3a6e3c9887850d45d606c96b2e59433fbef50338570b63c319e668e6d1 |

Dependencies: Python 3 stdlib ONLY (PNG decoding, MSE-free box resize,
varints, Kruskal MST are all implemented in xm0_probe.py; no external
packages; verified on CPython 3.9.6).

Fixture provenance:
- Reference images: raw.githubusercontent.com/scikit-image/scikit-image
  at tag v0.25.0 (cached copies digested above; per-URL provenance in
  xm0_results.json -> fixture_provenance). Stdlib PNG decode; ITU-R 601 luma; deterministic
  box-average downscale to 128x128 (NOT the operator's resize method —
  implementation differences are disclosed).
- Synthetic fixtures: deterministic generators with fixed seeds —
  documented in `xm0_results.json` -> `synthetic_generators`.

Provenance separation (per the XM-0 authorization):
- `external_memo_bytes` = the operator's externally reported XM-0
  memorandum numbers; NOT reproduced here, and the original artifacts
  were never located on this machine.
- `independent_implementation_bytes` = this implementation's own
  measurements, decode-verified per arm. Divergence from the memo is
  expected (different fitting heuristics, grammar search and resize);
  qualitative dispositions are the comparison target, not byte equality.

Research-only: outside the crate package, capi crate and production
codec surface (research/ is not in the packaged crate contents).
