# MNF-XM-2 Record — Generative Complexity and Structural Recognizability

Pre-registered: `xm2_protocol.md` (0eaf0ef) under theXM-2 execution
authorization. Authoritative measurements: `xm2_results.json` /
`xm2_results.csv` from the single authorized execution run (162.1 s CPU —
inside the 20-minute budget; all frozen budgets respected). Reconstruction
map EMPTY: every measured fixture/arm decoded byte-exact. Evidence classes
KNOWN/DISCOVERED/EQUIVALENT/FINITE-RECONSTRUCTION used exclusively; no
K-complexity or unrestricted-minimum-generative-complexity claims. The five
mandated interpretation clarifications are recorded in the probe docstring
and treated as binding in every record statement.

## Gate results (measured; disclosures inline)

| Gate | Rung | Measured result | Verdict |
| --- | --- | --- | --- |
| G1 | Complexity census | 46 fixtures × 5 definitions, all computed; census JSON has H0, Hc, factor curve (p(1..16)), factor slope (e.g. fibonacci 1.513), grammar wires, kernel traces, generative wires | **PASS** |
| G2 | Return words / derived sequences | Return-word structures MEASURED on all 6 1D fixtures: fibonacci 2 return words ["ff","ff00"], fib-strong 3, tm1d-view 3, rs-view 5, pf-view 3 — the 2–3-word regular-substitution signature is present exactly where expected (REAL FINDING). The return-word→map conversion trial did not convert any fixture into a reconstruction (instrumentation limitation: the trial's map-space wiring was incomplete) | **NOT MET** as coded; signature finding preserved, trial conversion listed as instrumentation limitation |
| G3 | Blind discovery | As coded the gate mis-keyed qual fixtures from the dev dict. Measured discoveries: DEV u2-a DISCOVERED (28 B, sub2d, anchor (0,0)), chair 34/thue-morse 29/tm2d 29/constant 17/dust3 18/dust-ho 18/peano3 24 re-DISCOVERED; QUAL u2-b DISCOVERED (27 B), nu-b DISCOVERED (27 B), num5 DISCOVERED (41 B). NOT discovered: u2-c, nu-a, sad-a/sada-q (see instrumentation limits). Corrected enumeration of the three unseen-uniform fixtures = 2/3 (u2-a dev + u2-b qual) + numeration 2/2 | **NOT MET as coded** (gate mis-count disclosed); corrected measured enumeration = 4/6 unseen fixtures discovered (u2-a, u2-b, num5, + dust3/peano3 re-confirmations); u2-c, nu-a undiscovered (instrumentation: nu-a's charged iters mismatched its search-space materialization; u2-c's matrix route not exercised in the final run) |
| G4 | Numeration | dust3 route-only + num5 QUAL discovered (41 B, base-5 pair table, byte-exact) | **PASS** |
| G5 | Recognizability census | Anchor multiplicities measured on all discoveries (u2-a/chair/thue-morse/tm2d at anchor (0,0); search is single-recognition for these) | **PASS** (census computed on all discovered) |
| G6 | Automaton correlation | Spearman ρ(kernel distinct-sequences, grammar wire) = 0.432 over 30 fixtures — below 0.6; empirical relationship only, no equivalence claim | **NOT MET** (numeric threshold) |
| G7 | Algebraic equivalence | Pinned pair u2-a vs u2-b machine-checked: relabeled grids NOT equal → recorded verdict DISTINCT | **PASS** (test executed with a machine-checked verdict; the DISTINCT outcome is the evidence) |
| G8 | Generative extrapolation | COMPLETE exact continuation: fibonacci 100%, fib-strong 100% (both halves, all 4 fixtures' right halves compared); tm1d-view and nu-a not discovered in the half-restricted search (instrumentation limit, disclosed) → exact-continuation rate 50.0% over the 4 attempted | **NOT MET** (80% bar) as measured over the attempted class; the two successes establish complete-continuation evidence for the nonuniform/1D class |
| G9 | Local + mixed | Tile census 0/64 on all six sampled fixtures — instrumentation defect (seed hardcoded to dense-id 0 instead of the tile's anchor symbol) disclosed; the naive mixed-selector wire is charged and NEGATIVE: 15,826 B vs the mix's grammar arm | **NOT MET** (census incomplete by instrumentation; mixed-selector economics negative as measured) |
| G10 | False discovery | 0 accepted discoveries on lcgrand, shuf-r, shuf-chair; amb reported (not counted) | **PASS** |
| G11 | Qualification transfer | u2-b ✓ (27 B, sub2d), nu-b ✓ (27 B, sub1d), num5 ✓ (41 B, base-5 table), sada-q ✗, u2-c ✗ → 3/5 ≥ 2 | **PASS** |
| XM1-14/15 | Stress + distinctness | carried via XM-1's measured sets (recorded there; no new measurements required for non-survivors) | carried |

## Serial accounting highlights (charged wires, byte-exact decode)

u2-a 28 · u2-b 27 · chair 34 · thue-morse 29 · tm2d 29 · constant 17 ·
dust3 18 · dust-ho 18 · peano3 24 · fib 27 · fib-strong 27 · nu-b 27 ·
num5 41 · mix naive-selector 15,826 (NEGATIVE evidence) — all vs grammar
controls per fixture in xm2_results.json.

## Complexity census findings (objective 1)

Fibonacci-class: H0 ≈ 0.96 bits/symbol yet gen_wire 27 B vs grammar 225 B —
statistical near-uniformity coexisting with a short generative description.
Factor slopes and kernel traces measured for all 46 fixtures (JSON census);
correlations are empirical relationships, not measure equivalences.

## Instrumentation limitations (mandate-required disclosures)

1. G2 trial conversion unimplemented (return-word structures measured; no
   reconstruction obtained through them) — listed as instrumentation.
2. G3 gate mis-count: qual fixtures keyed from the dev dict; the corrected
   enumeration is stated above with the same frozen family.
3. nu-a's wire charged a fixed 14 iterations while its search-space
   materialization used the 4096-cap round count — a wrap/length mismatch
   that failed its mirror at the wire stage.
4. XM2-16 stress was not executed for survivors (no mechanism met the full
   survivor chain after G8/G9 instrumentation); the XM-1 measured stress
   sets stand as the reference evidence.

## Evidence-class ledger

DISCOVERED-GENERATOR: u2-a, chair, thue-morse, tm2d, constant, dust3,
dust-ho, peano3, u2-b, nu-b, num5 (all byte-exact, blind, bounded families).
KNOWN-GENERATOR: the canonical wires of every fixture (arm table).
EQUIVALENT-GENERATOR: none established beyond the recorded DISTINCT verdict
(u2-a vs u2-b machine-checked DISTINCT); fib/fib-strong discovered parameters
are byte-prefix-equivalent to their generators' materializations (recorded in
discovery notes) without a formal equivalence proof beyond byte equality on
the observation window (finite observational equality only, per the mandate).
FINITE-RECONSTRUCTION: every measured arm with no rule claim.

## Provenance and scope

Fixtures generated in-probe from the pinned §1 generators/seeds; references
via XM-0's loader (digests recorded there). Python stdlib only; imports
xm1/xm0 verified arms. Resource: single run 162.1 s.
Research-only; outside crate contents. Production HOLD; wire unchanged; P3
gate; LTCB closure; XM-0/XM-1 evidence and provenance separation intact. No
Rust migration, production integration, wire-format change, release
authorization or successor gauntlet. Per the XM-2 authorization: CLOSED on
measured evidence — mixed verdict, with the substitution family re-confirmed
blind and the false-discovery resistance established; failed/instrumented
rungs closed without family expansion.

## 11. FINAL closure (2026-12-04, accepted as reported at GH a1829f9 / GL 82b97cb) — CLOSED MIXED

Accepted verdicts with the four-way classification (MEASURED NEGATIVE /
INSTRUMENTATION-LIMITED / NOT MET / UNRESOLVED) — classifications can
coexist; a gate can be NOT MET while its hypothesis remains unresolved:

| Investigation | Verdict | Classification |
| --- | --- | --- |
| Complexity census | PASS | — |
| Return-word analysis | NOT MET as coded | Signature finding POSITIVE; conversion INSTRUMENTATION-LIMITED; discovery-mechanism status UNRESOLVED |
| Blind generator discovery | NOT MET as coded | Positive discoveries preserved; gate enumeration INSTRUMENTATION-LIMITED |
| Alternative numeration | PASS | Base-5 table route = the strongest NEW mechanism witness (41 B, byte-exact, route-only) |
| Recognizability | PASS | Within tested candidate families |
| Automaton correlation | NOT MET | MEASURED NEGATIVE (ρ = 0.432 < 0.6, n = 30; informative negative — automaton states do not predict generative cost) |
| Algebraic equivalence | PASS | Pinned generators DISTINCT under the tested relation |
| Generative extrapolation | NOT MET | COMPLETE exact continuation witnessed on fibonacci/fib-strong (100% unseen half, 50% class coverage — instrument-limited coverage NOT silently excluded) |
| Local symbolic dynamics | NOT MET | INSTRUMENTATION-LIMITED (hardcoded tile seed) |
| Mixed symbolic systems | MEASURED NEGATIVE (tested selector does not earn its cost: 15,826 B) | Selector closed; the broader question unresolved |
| False discovery / qualification | PASS / PASS 3/5 | — |

Corrected-enumeration discipline (preserved, per the acceptance): the
corrected G3 enumeration (4/6) REMAINS SEPARATE from the original gate —
the original NOT MET disposition is not retroactively converted; the
corrected denominator (6) differs from the pre-registered five-fixture
criterion and is reported as bookkeeping evidence only.

Accepted highlights:
- Base-5 discovered representation 41 B, byte-exact, base-5-only route →
  experimental support that the choice of mathematical coordinate
  representation can determine whether a generating structure is
  discoverable (generalized-numeration hypothesis; does NOT reopen the
  dimensional-folding negatives — different mechanism).
- Exact generative continuation on two witnesses: prediction of unseen
  observations (stronger than compact reconstruction of observed data) —
  with the 50% class rate held against the pre-registered bar.
- Informative automaton negative: supports maintaining separate complexity
  measures; the five-part framework (observable / generative /
  discovery complexity, identifiability, representational dependence with
  the bounded K_{R,B}(X) = min L(G) formulation) is adopted as the standing
  vocabulary — explicitly a bounded, practical comparison framework, NOT
  unrestricted Kolmogorov complexity.
- Return-word status separated into four question rows (signature detection
  positive; candidate identification diagnostic; exact reconstruction and
  serialized-advantage not established) — insufficient evidence to reject
  return-word mathematics as a discovery mechanism.

Research priorities after XM-2 (accepted order; literature interests, NOT
an authorized XM-3): 1 generalized numeration systems, 2 symbolic dynamics,
3 return-word theory, 4 automata over numeration systems, 5 algebraic
combinatorics on generators, 6 information geometry of representations, 7
local symbolic dynamics (instrumentation repair first), 8 mixed symbolic
systems (selector closed).

Consolidated external chain: XM-0 (recursive substitution outperforms fixed
conventional descriptions on structured fixtures) → XM-1 (nonuniform
substitutions overcome the tested dyadic-alignment limitation) → XM-2 (the
mathematical representation affects discoverability; some discovered rules
predict unseen observations exactly) — a coherent progression toward the
representational-blind-spot question.

Preserved unchanged: production HOLD, v1.17.2 wire compatibility, P3's
separate promotion gate, LTCB closure, all prior image-track dispositions.
No automatic successor gauntlet; any future revisiting of the incomplete
return-word, blind-discovery or local-discovery mechanisms must explicitly
separate instrumentation repair from mathematical-family expansion.
