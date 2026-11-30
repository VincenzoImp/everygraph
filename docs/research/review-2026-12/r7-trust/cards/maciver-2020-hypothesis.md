---
id: maciver-2020-hypothesis
title: "Test-Case Reduction via Test-Case Generation: Insights from the Hypothesis Reducer"
authors: David R. MacIver, Alastair F. Donaldson
year: 2020
venue: ECOOP 2020 (LIPIcs 166, tool insights paper)
doi: 10.4230/LIPIcs.ECOOP.2020.13
record: crossref:10.4230/LIPIcs.ECOOP.2020.13
fulltext: https://drops.dagstuhl.de/storage/00lipics/lipics-vol166-ecoop2020/LIPIcs.ECOOP.2020.13/LIPIcs.ECOOP.2020.13.pdf
local: /home/tux/graphlab/papers/r7-trust/2020-maciver-hypothesis-reducer.pdf sha256:3147fe9b6161c05c8fc52bad87a1790798b24393e24db02f80ce2f921a4aabe4
read: partial
read_parts: [abstract, §1, §2 (choice sequences), §4 research questions, §4.1 Csmith results (Fig. 8–9), §7]
retrieved: 2026-11-30
area: r7-trust
cites: [claessen-2000-quickcheck]
cited_by: []
---
**Problem and contract.** Random test generators produce large, messy failing inputs.
External reducers (delta debugging, C-Reduce) need a domain-specific reducer and can
produce invalid inputs. Hypothesis reduces **internally**: it records the sequence of
random choices the generator made and shrinks that sequence (delete, zero, sort, lower
blocks), re-running the generator each time. Every reduced case is one the generator could
have produced, so validity holds by construction.

**How it works.** The generator reads from a byte/choice stream; reduction passes edit the
stream with a shortlex order (shorter, then lexicographically smaller), keeping an edit if
the property still fails (§ 2–3).

**Results, with their conditions.** On Csmith programs that crash old gcc/clang versions,
C-Reduce and Picire reduce to substantially smaller programs than Hypothesis (Fig. 8, 95%
bootstrap CIs; permutation test p < 10^-5 for C-Reduce vs each other reducer, as stated);
Hypothesis's output keeps Csmith's validity guarantee, and its minimum is bounded by the
smallest program the generator can make (Fig. 9). The authors claim "good enough to be
useful", not better than external reducers (§ 4).

**Limits.** Reduction quality depends on how the generator uses the stream (bad generator
layout reduces badly). Not compared with proptest-style value-tree shrinking.

**Takeaways for Everygraph.**
1. Our property tests use proptest (value-tree shrinking); our fuzz targets use
   `arbitrary` over bytes (`crates/everygraph-format/fuzz`). A graph generator driven by an
   `arbitrary::Unstructured` byte stream gives Hypothesis-style internal reduction for free
   through libFuzzer's `-minimize_crash` or a byte-stream shrinker, and every shrunk graph
   stays valid (sorted lists, no ids ≥ n). Where: the oracle's generators
   (`crates/everygraph-oracle/src/generators.rs`) could accept a byte stream as their source
   of choices, so one generator serves proptest, fuzzing and memtest's search. Cost: an
   adapter, ~100 lines; risk: low. Alternative: keep proptest and write shrinkers by hand.
   Cheapest test: re-find one seeded bug of `toy.rs` both ways and compare the size of the
   shrunk graph (nodes + edges).
2. For memtest's searched patterns (m3-10, "findings committed as patterns"), a choice
   stream is also a compact, replayable record of a finding.

**Safe claims and do-not-claim.** Safe: "internal reduction keeps generated cases valid and
needs no domain reducer." Do not claim it yields smaller cases than C-Reduce or delta
debugging; the paper shows the opposite on Csmith.

**Citation leads.** QuickCheck (Claessen–Hughes 2000); SmartCheck (Pike 2014); Regehr et al.
C-Reduce (PLDI 2012); Zeller–Hildebrandt delta debugging (TSE 2002); Rust: `arbtest`,
`bolero` (byte-stream PBT; docs only).

**Decision proposed.** experiment — one shared byte-driven graph generator; measure shrunk
sizes on the seeded bugs before replacing anything.
