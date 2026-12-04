# MNF-XM-2 Protocol — Generative Complexity and Structural Recognizability

Pre-registered 2026-12-04 as a bounded Frontier B/C mathematical gauntlet
under the XM-2 proposal authorization. **Return-only status: this document is
the deliverable — no fixture build, no discovery search and no measurement
take place until a separate execution authorization is granted.** The
commit that carries this file is the pre-registration record; any later
protocol change requires a new amendment commit before execution.

## 0. Scope and preserved dispositions

Mathematical exploration only — not a Manifold product direction. Preserved
unchanged: v1.17.2 + wire compatibility, production HOLD, P3's separate
promotion gate, LTCB closure, XM-0/XM-1 evidence + provenance separation,
all prior negative dispositions, the separate-authorization rule for codec
experiments. No Rust migration, no production integration, no wire-format
changes, no release authorization, no automatic successor gauntlet.
Research-only artifacts under `research/xm2/`, excluded from crate contents
by the existing `Cargo.toml` excludes.

Central question: the relationship between OBSERVED complexity, GENERATIVE
complexity and DISCOVERABILITY — under what conditions does a structured
observation admit an economical generating description, and can that
description be recovered from the observations alone?

Evidence classes (mandatory separation in every record):
- KNOWN-GENERATOR: rule handed to the encoder (canonical encoding).
- DISCOVERED-GENERATOR: rule recovered from observations by bounded search.
- EQUIVALENT-GENERATOR: a different rule proven to generate the identical
  observation up to deterministic relabeling/view recomposition.
- FINITE-RECONSTRUCTION: byte-exact decode of the transmitted description
  only (no rule claim).
No measured description length is claimed to equal Kolmogorov complexity or
any unrestricted minimum generative complexity. "Minimum" claims are
strictly bounded claims over the enumerated candidate families.

## 1. Frozen fixture populations (before execution)

Base population: XM-1's 14 XM-0-reuse fixtures, XM-1 generated fixtures
(tm2d, tm2d-ph, chair, chair-jit, rs-view/hp, pf-view/ho, dust3/dust-ho,
peano3, tm1d-view, fib/fib-strong/fib-ho, sadic/periodic), and the six
references via xm0's verified loader (per-URL digests in xm0_results.json).

NEW XM2 fixtures — generators and rules pinned exactly here:

| fixture | generator (exact) | class |
| --- | --- | --- |
| u2-a | rule {0:(0,1,1,0), 1:(1,1,0,0)}, 7 doublings, seed 0, palette {0:0x18,1:0xE4} | unseen uniform |
| u2-b | rule {0:(1,0,0,1), 1:(1,1,1,0)}, 7 doublings, seed 0, palette {0:0x37,1:0xC9} | unseen uniform |
| u2-c | s=8, 1 level: rule[0] = 64-cell matrix M, rule[1] = complement of M, where M = 3-level expansion of rule {0:(0,1,1,0), 1:(1,1,0,0)} (consistent by construction), seed 0, palette {0:0x2E,1:0xD6} | unseen uniform (non-checker top matrix) |
| nu-a | morphism {0→"001", 1→"10"}, seed [0], 11 iterations (len ≤ 4096), view (1,2,0), palette {0:0x00,1:0xFF} | unseen nonuniform |
| nu-b | morphism {0→"01", 1→"101"}, seed [0], 9 iterations, view (2,1,0), palette {0:0x18,1:0xFF} | unseen nonuniform |
| num4 | base-4 digit predicate: any base-4 digit of x or y == 1 → 0x00 else 0xFF | unseen numeration |
| num5 | base-5 pair table T[25] = [0x00,0xFF,0x18,0x37,0xC9, 0xFF,0x2E,0xD6,0x08,0x77, 0x18,0x2E,0x51,0x66,0x84, 0x37,0xD6,0x66,0x1A,0x93, 0xC9,0x08,0x84,0x93,0xFF]; value = T[(x%5)*5 + (y%5)] | unseen numeration |
| sad-a | two-stage: top = TM2D rule {0:(0,1,1,0),1:(1,0,0,1)} 3 levels; bottom = {0:(1,1,1,0), 1:(2,2,2,1)} 4 levels; total 2^7 = 128², seed 0, palette {0:0x40,1:0xA0,2:0x00} | unseen S-adic |
| amb | tmo (XM-1 thue-morse) with 2% salt, Random(0xB2), deltas (1,2,77,99,200) | ambiguous control |
| shuf-r | each row of tmo independently shuffled, Random(0xB3) | control |
| lcgrand | random.Random(0xB4).randbytes(N) | pseudorandom control |
| shuf-chair | each row of chair independently shuffled, Random(0xB5) | control |

DEVELOPMENT population (discovery development + census): the 14 XM-0 reuse
fixtures + tm2d/chair/dust3/peano3/tm1d-view/fibonacci + u2-a, nu-a, num4,
sad-a + all controls. QUALIFICATION population (unlocked only after the dev
discovery family is frozen; measured once): u2-b, u2-c, nu-b, num5, sad-a
regenerated with qualifier palette {0:0x10,1:0xF0}, shuf-r, lcgrand, amb —
seeds and rules above are frozen; no fixture seeds change between dev and
qualification.

Perturbation sets for robustness stress (survivors only): tmo/chair salted
at 0.5/2/8% (seeds 0xA1/0xA2/0xA3 — the XM-1 sets, reused).

## 2. Frozen complexity definitions (objective 1, XM2-00)

Computed per fixture, scalar or curve; all reported in JSON:

1. STATISTICAL ENTROPY: H0 = −Σ p_b log2 p_b over the byte histogram
   (bits/symbol); Hc (order-1 conditional entropy, raster order).
2. FACTOR COMPLEXITY: p(n) = number of distinct length-n factors for
   n = 1..16 over the row-major linear reading; reported as the curve plus
   the slope of ln p(n) vs ln n (finite regression over n=4..16).
3. GRAMMAR COMPLEXITY: the XM-0 grammar arm wire (enc_grammar, charged).
4. AUTOMATON COMPLEXITY: the state count of the depth-6 prefix trie of the
   1D linear reading of the byte sequence ("sequence-automaton consistency
   count" — a bounded observable, NOT an entropy or K-complexity notion),
   plus the minimal-DFA state count via active-state sets for the
   length-4096 prefix reading.
5. GENERATIVE DESCRIPTIVE LENGTH: the best charged wire over the XM-1
   canonical arms + any XM2 discovered wire for the same fixture.

Verdict rule: G1 PASS iff all five definitions are measured on ≥ 24
fixtures with byte-exact decode coverage wherever rule claims are made.
Census correlations (Spearman ρ, rank-based) are reported as discovery —
no pass threshold is pre-registered for ρ.

## 3. Rung map XM2-00..XM2-16

- XM2-00 complexity census (G1; §2 definitions; dev population).
- XM2-01 return words / derived sequences (G2): for each dev fixture's row-0
  linear sequence and the 1D morphic fixtures' materialized words: compute
  the set of return words to the letter 0 and to the length-2 factor 01,
  the Rauzy graph at order 1 and 2 (vertices = factors of length k, edges =
  right extensions), and the derived-sequence induction from the most
  frequent factor. DETECTION TRIAL: reconstruct the generating morphism from
  Rauzy-graph structure alone (weights as multiplicities), mirror-verify
  byte-exact reconstruction. G2 PASS iff ≥ 3 of the 6 1D-representable
  fixtures {fibonacci, fib-strong, tm1d-view, rs-view, pf-view, nu-a} get a
  byte-exact reconstruction whose charged wire ≤ 1.5x the canonical wire.
- XM2-02 blind discovery, uniform subs (G3a): candidate family = all 16
  canonical 2-symbol 2×2 rules with consistency verification + the two s=8
  matrix routes (M, complement). DISCOVERED fixture = exact reconstruction
  with wire ≤ 1.5x the canonical-equivalent wire (closed form pinned in the
  probe: header + rule + levels + seed + palette + sentinels, as XM-1).
- XM2-03 blind discovery, nonuniform binary morphisms (G3b): candidate
  family = binary morphisms with each map a binary word of length ≤ 3
  (≤ 16 pairs), view families pinned: (1,2),(2,1),(1,1),(3,1),(1,3),(2,3)
  with c ∈ {0, 5}. Detection = bounded enumeration with early rejection
  (first 256 indices must match before full-image verification).
- XM2-04 blind discovery, S-adic compositions (G3c): family = top(TMDB/
  chair/periodic-top) x bottom(dust/pair/identity-constant) as in XM-1's
  generic two-stage payload + the pinned sad-a; ≤ 12 composites.
- XM2-05 numeration systems (G4): bases {2,3,4,5}; routes = any-digit
  predicate (d ∈ {1,2,3,4}) and pair tables (≤ 25 charged entries); PASS
  iff ≥ 1 of {num4, num5} is discovered ONLY via the numeration route
  (raster pair-table route on base ≠ the generator's base must fail —
  recorded).
- XM2-06 recognizability census (G5): for each discovered fixture, count
  DISTINCT consistent (rule, view/anchor) recognitions found by the
  bounded search (report multiplicity: unique / k-fold); also the
  shift-equivalence census (same rule up to (dy,dx) shift). PASS iff the
  census is computable on all discovered fixtures (measurement rung; no
  uniqueness threshold pre-registered — reported discovery).
- XM2-07 automaton minimization (G6): minimal-DFA state counts (§2.4) for
  the dev population; G6 PASS iff |Spearman ρ| ≥ 0.6 between automaton
  state count and grammar complexity across ≥ 16 fixtures (numeric,
  pre-registered).
- XM2-08 algebraic equivalence (G7): within the enumerated candidate
  family, detect rule pairs generating identical sequences up to letter
  relabeling and/or view inversion (a→b,b→a with palette swap); PASS iff
  ≥ 1 equivalence pair is verified byte-exact on the pinned pair
  (u2-a vs u2-b relabeled comparison is an equivalence TEST, and the
  recorded result — equivalent or distinct — is the evidence either way).
- XM2-09 generative extrapolation (G8): for 1D-morphic fixtures, the
  generating sequence is discovered from the LEFT HALF of the image
  (x < 64) only; the RIGHT HALF is predicted by generation and compared
  byte-exact. Also the TOP/BOTTOM split. G8 PASS iff ≥ 80% of the 1D class
  extrapolates byte-exact on both splits (6 fixtures × 2 splits).
- XM2-10 local symbolic dynamics (G9): discovery-first census: tile each
  fixture into 16×16 blocks; run the bounded uniform-2D discovery per tile
  (≤ 64 tiles × the s=2 family). Report: fraction of tiles discovered, the
  distribution of discovered tile rules, and whether mixed tiles co-exist
  in one image. PASS iff the census is complete and ≥ 1 fixture has ≥ 25%
  tiles discovered WITHOUT global discovery.
- XM2-11 mixed symbolic systems (G9b): two-region composite fixtures
  (dev: TM2D left half + chair right half with a charged 12-byte seam
  descriptor; pinned seam x = 64 and rule table) — detection = the local
  census of XM2-10 run per region; measure whether the mix is discovered
  as two mechanisms with the selector charged. PASS iff both halves are
  discovered with the seam descriptor charged and reconstruction exact.
- XM2-12 false-discovery resistance (G10): shuf-r, lcgrand, amb, shuf-chair
  and random-noise pass through the SAME discovery families under the SAME
  budgets; an accepted discovery requires exact reconstruction. G10 PASS
  iff 0 discoveries are accepted on lcgrand/shuf-r/shuf-chair AND the
  ambiguous control's discovery outcome is reported with its exception
  structure (amb may legitimately rediscover with exceptions — reported,
  not counted against the pass criterion).
- XM2-13 qualification generalization (G11): the dev-frozen discovery
  family is applied once to the qualification population; PASS iff ≥ 2 of
  {u2-b, u2-c, nu-b, num5, sad-a} discovered-exact with wire ≤ 1.5x bound.
- XM2-14 serialized accounting (G12; objective 8): ONLY for mechanisms
  qualified by the completion of XM2-00..13: the full charged wire
  (rules, seeds, views, exceptions, framing) vs grammar/LZ/pairs controls
  on the same fixture, plus aggregate deltas; verdicts recorded
  positive/negative per mechanism — no automatic promotion of anything.
- XM2-15 distinctness/attribution (survivors): discovered-vs-canonical
  wire deltas; shared-template equivalence check (XM-0 grammar DAG
  comparison): report whether the discovered wire's structure is
  representable as grammar rules within +10%; measured, reported.
- XM2-16 closure synthesis + stress (survivors): perturbation 0.5/2/8%
  (XM-1 seed sets) and one 256×256 scale test for the strongest survivor;
  the closure record with all evidence classes separated and the
  false-discovery table.

Conditional execution: XM2-13..16 run only for mechanisms that survived
their gates; failed rungs close NEGATIVE without family expansion; no
automatic successor.

## 4. Budgets (frozen before execution)

Total ≤ 20 min CPU. Per-fixture discovery: uniform family ≤ 16 canonical
rules + 2 matrix routes; nonuniform ≤ 16 pairs × 6 views × 2 offsets;
numeration ≤ 4 bases × (4 predicates + 1 table route); S-adic ≤ 12
composites; local census ≤ 64 tiles × uniform family; automaton depth ≤ 6;
extrapolation splits = {left/right, top/bottom} only. Early-rejection rule:
candidate maps failing the first 256 linear indices are dropped. All
mirrors byte-exact before any wire is recorded; all streams zlib -9;
4-byte dimension header convention as XM-0/XM-1.

## 5. Numerical gates summary

G1 census completeness (≥ 24 fixtures × 5 definitions) · G2 ≥ 3/6
return-word reconstructions ≤ 1.5x · G3 ≥ 3/5 unseen generators discovered
exact ≤ 1.5x bound · G4 ≥ 1 numeration-route-only discovery · G5 census
computable on all discoveries · G6 |ρ(automaton, grammar)| ≥ 0.6 over ≥ 16
fixtures · G7 ≥ 1 verified equivalence/distinctness result on the pinned
pair · G8 ≥ 80% byte-exact extrapolation (1D class, both splits) · G9
census complete + ≥ 1 fixture with ≥ 25% locally discovered tiles without
global discovery · G10 zero accepted discoveries on pseudorandom/shuffled
controls · G11 ≥ 2/5 qualification discoveries exact ≤ 1.5x · G12
serialization verdicts recorded for every qualified mechanism (no
auto-promotion). XM2-15/16 close the gauntlet.

## 6. Artifacts, records and discipline

research/xm2/: xm2_protocol.md (this file), xm2_probe.py (single
stdlib-only source importing XM-1/XM-0 verified arms), xm2_results.csv +
xm2_results.json (per-fixture × per-arm wires + all five complexity
definitions + discovery-attribution + false-discovery table + resource
totals), MANIFEST.md (SHA-256 of every artifact; reference provenance
through xm0's recorded digests), xm2_record.md (per-rung verdicts with
KNOWN/DISCOVERED/EQUIVALENT/FINITE-RECONSTRUCTION separation). Evidence
classes are mutually exclusive per claim. Interim divergences are disclosed
in the record with changed rows listed. Research-only; outside crate
contents. Awaiting separate execution authorization: nothing under
research/xm2/ beyond this protocol file exists at pre-registration.
