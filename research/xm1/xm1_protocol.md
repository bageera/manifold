# MNF-XM-1 Protocol — Alternative Mathematical Representations Gauntlet

Pre-registered 2026-12-04 under the XM-1 authorization ("bounded Frontier B/C
mathematical exploration"). This document precedes execution by commit order.
Three-level discipline: mathematical possibility and compression applicability
in scope; production competitiveness explicitly out of scope (requires separate
native qualification). Wire surface of Manifold v1.17.2 untouched; production
HOLD; the LTCB study closure, the separate-authorization gate and every
existing standing disposition remain in force.

## 1. Scope and rung map

Primary (XM1-00..XM1-09, substitution / symbolic dynamics / combinatorics on
words), independent secondary (XM1-10 inverse tropical, XM1-11 discrete
harmonic), conditional (XM1-12 hybrid, XM1-13..XM1-15 survivors only). Every
rung carries an entry precondition (listed per rung) and a closure gate
(numeric, below). A rung whose entry precondition fails closes SKIPPED with
the reason; a rung failing its closure gate closes NEGATIVE with its
measurements and does not authorize family expansion.

## 2. Fixture populations (frozen here, before any run)

All images 128x128, 8-bit gray, lossless. "Canon" = the fixture's known
generative rule as pinned in the probe source (xm1_probe.py, FIXTURE_CANON).
Reused from XM-0 (provenance + digests recorded there, cached under
research/xm0/fixtures/): constant, plane, tropical-minimum, tropical-maximum,
periodic, thue-morse, fibonacci, random-noise, camera, coins, text, moon,
page, grass.

New XM1 fixtures (generators + exact seeds frozen here):

| fixture | generator (exact) |
| --- | --- |
| tm2d | recursive 2x2 tensor blocks [[a,b],[b,a]], a=0xC0 b=0x3F, 7 doublings |
| chair | chair 2-substitution sym -> [[(s+1)%3,(s+1)%3],[(s+1)%3,s]], palette s -> 0x40+0x60*s, 7 doublings from seed 0 |
| chair-jit | chair then one 2x2 region (x,y in 40..41, 90..91) forced to symbol 1 |
| rs-view | Rudin-Shapiro rs(n)=(-1)^(occurrences of 11 in binary n), gray 0x40+0x40*rs, view img(x,y)=rs(x+2*y) |
| pf-view | regular paperfolding word w_{k+1}=w_k + [1] + rev(comp(w_k)) + [0], k=8, view (a,b)=(1,2) |
| dust3 | 0x00 if any base-3 digit of x or y is 2 else 0xFF (3-adic Cantor squares) |
| peano3 | symbol = PAIR9[d3(x)][d3(y)] with pre-registered 9-entry table diag gray ramp, rescaled 255*idx//8 |
| fib-strong | Fibonacci word (A->AB,B->A x12) view (a,b)=(2,1), 255 where 'A' |
| tm1d-view | Thue-Morse 1D (parity-of-popcount) view (a,b)=(1,2) |
| tm2d-ph | tm2d with phases x+13, y+7 |

Held-out population (frozen NOW, seeds pinned, never used for design or
selection; XM1-13 only): fib-ho (a,b)=(1,3) offset +5; chair-ho (levels 7,
palette rotated by 1); tm2d-ho (phases x+13,y+7); rs-ho view (3,1);
pf-ho view (2,3); dust-ho digit!=1 rule (digit 1 instead of 2).

## 3. Shared experimental conventions

- Entropy backend shared with XM-0: zlib -9 per stream, wire = [u16 w][u16 h]
  then per-arm streams; every arm serializes its FULL representation
  (rules, seeds, parameters, dims, alignment/view descriptors, palettes,
  exceptions, framing bytes) before compression.
- Exact independent decode mirrors for every arm; reconstruction asserted
  per (fixture, arm); no reconstruction, no measurement.
- Baselines: raw, horizontal, vertical, MED (XM-0 implementations, reused by
  import), the XM-0 grammar arm (enc_grammar) as the SUBSTITUTION/GSE-STYLE
  INCUMBENT, plus new conventional controls: LZ77-lite (window 4096, min
  match 4, greedy, varint tokens) and a pair-replacement grammar (iterated
  most-frequent-pair substitution, bounded 4096 pairs). Both charged in the
  same convention.
- Budgets: harmonic solver <= 1200 Jacobi iterations with one coarse-grid
  warm start; k-means <= 8 restarts x 30 iterations; rule-discovery search
  bounded to scales {2,4}, <= 6 pinned view grids, <= 512 seed-offset
  candidates; whole gauntlet <= 15 min CPU.

## 4. Numeric gates (fixed before execution)

- G1 class win (per primary rung on dev fixtures): >= 10% mean serialized
  reduction vs the XM-0 grammar incumbent on >= 3 of the rung's targeted
  fixtures.
- G2 dyadic/Fibonacci priority target: the Fibonacci-class fixtures
  (fibonacci, fib-strong, fib-ho) encoded by the 1D-morphic view arm must
  reach <= 0.5x the XM-0 grammar wire (225 B -> <= 112 B on `fibonacci`).
- G3 alignment independence: any (a,b,c) re-render of a canon-representable
  fixture must encode within canonical wire + 6 B (descriptor-only charge).
- G4 discovery (XM1-08): exact reconstruction, >= 2 fixtures discovered,
  discovered wire <= 1.3x that fixture's known-canon wire AND <= XM-0
  grammar wire.
- G5 inverse tropical (XM1-10): >= 10% reduction vs the XM-0 greedy tropical
  wire on >= 1 fixture. (The XM-0 memo's -18.18% tropical witness REMAINS
  external and unreproduced; this rung tests plane RECOVERY, not envelope
  encoding.)
- G6 discrete harmonic (XM1-11): wire <= 0.9x the best XM-0 baseline arm on
  >= 2 fixtures, with the charged nonzero source field <= 25% of N. The
  XM-0 spanning-tree mechanism stays closed; no tree is transmitted here.
- G7 held-out (XM1-13, survivors only): >= 15% mean serialized reduction vs
  the incumbent arm on the fresh-seed held-out class.
- G8 hybrid (XM1-12): executes only if >= 2 rungs qualify with DISJOINT win
  sets; must beat the better single mechanism's aggregate by >= 5%.
- Survivors continue to XM1-14 (perturbation 0.5/2/8% sweep + one 256x256
  scale test) and XM1-15 (final frozen re-verification: distinctness
  re-measured, win threshold >= 15% vs closest control). A mechanism is
  "independently qualified" only after 13-15.

## 5. Rung definitions and entry preconditions

- XM1-00 baseline census. Entry: none. Output: the incumbent table on
  dev+held-out fixtures (baselines, LZ77-lite, pair grammar, XM-0 grammar,
  per-fixture best baseline).
- XM1-01 uniform 2D substitutions (tm2d, chair, dust3, peano3, tm2d-ph).
  Wire: rule matrix + seed + levels + palette + view descriptor.
- XM1-02 nonuniform 1D-morphic views (fibonacci, fib-strong, rs-view,
  pf-view, tm1d-view). Wire: morphism words + seed length + view
  coefficients + palette. THIS RUNG CARRIES G2 and G3.
- XM1-03 alignment independence (G3): re-renders at offset, transposed and
  swapped views; measured descriptor-only growth.
- XM1-04 automatic/numeration images (dust3, peano3 as base-k digit
  predicates): wire = base + digit predicate table + view. Entry: rule table
  smaller than the rule matrix route for these fixtures.
- XM1-05 S-adic composition (tm2d composed with the Fibonacci view; chair
  composed with tm1d): wire = both morphisms + order + seed.
- XM1-06 2D morphisms with jitter (chair, chair-jit): exceptions charged.
- XM1-07 perturbation tolerance: thue-morse / chair / periodic with salt
  flips at 0.5%, 2%, 8% (frozen seeds 0xA1/0xA2/0xA3): canon + varint
  exception stream; crossover densities measured (discovery, no gate).
- XM1-08 inferred-rule discovery: bounded deterministic search (no canon
  input) per Section 3 budgets; verdict per fixture: DISCOVERED (rule, view,
  wire) or NOT-DISCOVERED. G4 applies.
- XM1-09 distinctness (G1 measured here for the surviving substitution
  arms): substitution wire vs LZ77-lite and pair-grammar on the same win
  set; mechanism-attributed advantage reported per fixture.
- XM1-10 inverse tropical (G5): discrete-normal plane recovery: quantized
  (gx,gy) clustering -> integer plane fits (median intercept), min/max
  envelope selection, residual stream. NOT the XM-0 greedy block-LS
  mechanism (unchanged reopenings are forbidden by the authorization).
- XM1-11 discrete harmonic (G6): boundary ring + nonzero Poisson sources
  (img - lap(img) quantized), 2-level coarse warm start, residual stream for
  exactness. The spanning-tree mechanism remains closed.
- XM1-12 hybrid: conditional per G8.
- XM1-13/14/15: conditional per G7.

## 6. Artifacts and records

research/xm1/: xm1_protocol.md (this file), xm1_probe.py (single stdlib-only
source; imports XM-0's verified helpers), xm1_results.csv + xm1_results.json
(per-fixture per-arm wires, verdicts, reconstruction evidence, budgets),
MANIFEST.md (SHA-256 of every artifact + fresh fixture digests), and
xm1_record.md (per-rung closure verdicts). All excluded from published crate
contents (Cargo.toml package exclude already covers research/ and docs/).
Externally reported XM-0 memo numbers remain separate; nothing here merges
with them. No production artifact changes; no release authorization; no
automatic successor gauntlet.
