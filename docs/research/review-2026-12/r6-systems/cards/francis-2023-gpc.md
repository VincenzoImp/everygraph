---
id: francis-2023-gpc
title: "GPC: A Pattern Calculus for Property Graphs"
authors: Nadime Francis, Amélie Gheerbrant, Paolo Guagliardo, Leonid Libkin, Victor Marsault, Wim Martens, Filip Murlak, Liat Peterfreund, Alexandra Rogova, Domagoj Vrgoč
year: 2023
venue: PODS 2023
doi: 10.1145/3584372.3588662
arxiv: 2210.16580
fulltext: https://arxiv.org/abs/2210.16580v2
local: /home/tux/graphlab/papers/r6-systems/round3/gpc-2210.16580.pdf sha256:064a44a07f5874600c1ce6ab9c720b328879d05d2a0060957eaaf97ea34ee931
record: OpenAlex W4308014576
read: partial
read_parts: [§1-3 (syntax, typing, semantics of restrictors), Theorem 10 and its proof sketch, § "Looking ahead"]
retrieved: 2026-11-30
area: r6-systems
cites: [deutsch-2022-gpml]
cited_by: []
---
**Problem and contract.** A small calculus for the pattern-matching core shared by GQL and
SQL/PGQ, with a formal semantics under set semantics.

**How it works.** Patterns: node and edge patterns, concatenation, union, conditions,
bounded and unbounded repetition. Every query pattern must carry a restrictor: `simple`,
`trail`, `shortest`, `shortest simple` or `shortest trail` (Fig. 1). `shortest` keeps,
for each pair of endpoints, all matches of minimal length. Theorem 10: every query has a
finite answer. The ANY selectors of the standard (ANY, ANY k, ANY SHORTEST) are not in the
calculus. Aggregation over paths with arithmetic makes data complexity undecidable
(Prop. 14), so GQL allows aggregates only in outputs.

**Results.** Theory: finiteness, typing, and enumeration in exponential space (polynomial
for a fixed query).

**Limits.** Set semantics, while the standard uses bags; nulls and selectors left out. Read
partially: the complexity proofs were not checked.

**Takeaways for Everygraph.** It supports T11 from the formal side: the part of the
standard with a well-defined, deterministic answer is the restrictor core, where
`shortest` means all shortest matches. The nondeterministic selectors sit outside it. A
GQL subset under D14 can promise ALL SHORTEST without a tie rule and must state a tie rule
for ANY SHORTEST. Where: m9-03 "what the language does not promise". Cost: none.

**Safe claims and do-not-claim.** Safe: "in GPC, `shortest` returns every shortest match
per endpoint pair, and every query has a finite answer (Francis et al. PODS 2023,
Theorem 10)". Do not claim GPC covers the ANY selectors.

**Citation leads.** Deutsch et al. SIGMOD 2022 (carded); GQL ISO/IEC 39075:2024.

**Decision proposed.** monitor.
