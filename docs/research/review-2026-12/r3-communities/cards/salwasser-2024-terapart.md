---
id: salwasser-2024-terapart
title: Tera-Scale Multilevel Graph Partitioning (TeraPart)
authors: Daniel Salwasser, Daniel Seemaier, Lars Gottesbüren, Peter Sanders
year: 2024
venue: arXiv (IPDPS 2025)
arxiv: 2410.19119
record: arXiv 2410.19119
fulltext: https://arxiv.org/abs/2410.19119
local: /home/tux/graphlab/papers/communities/2024-salwasser-terapart.pdf sha256:8c3f40cf33e1d2fc68e10206e59a476f1094c107526235c12caeb1e6325d69c2
code: https://github.com/KaHIP/KaMinPar (MIT; not read)
read: partial
read_parts: [abstract, §I contributions, Fig. 1–2 (memory by phase), §III-B two-phase label propagation (Algorithm 2), contraction in one pass (start)]
retrieved: 2026-11-30
cites: [akhremtsev-2014-semiexternal]
cited_by: []
area: r3-communities
---
**Problem and contract.** Multilevel partitioning (KaMinPar) of graphs up to a trillion
edges on one machine; memory, not time, is the obstacle.

**How it works.** (i) Two-phase label propagation (§III-B, Algorithm 2): all vertices are
first processed in parallel with small fixed-capacity per-thread hash tables; a vertex
whose neighbourhood touches more than T_bump clusters is "bumped"; bumped vertices are
then processed one at a time with all threads over its edges and one shared sparse array.
Memory O(n + p·T_bump) instead of O(n·p). (ii) Contraction that builds the coarse graph in
one pass and does not store it twice. (iii) A sparse gain table for FM. (iv) A compressed
input graph.

**Results, with their conditions.** Abstract: up to 16× less peak memory; a trillion-edge
graph partitioned in under 8 minutes on one machine (their 96-core host; not re-checked at
the table).

**Limits.** Partitioning; label propagation, not modularity local moving.

**Takeaways for Everygraph.** Two-phase processing is the clean fix for m4-19 (Leiden's
reserved peak grows with threads because per-worker tables keep their largest size):
cap each worker's table at a constant, bump larger rows to a second pass in the same
sub-round that uses one shared table with all threads. In deterministic mode the bumped
nodes still decide against the frozen state, so the result does not change: it is a
physical strategy under one contract. Cost: moderate; the bump pass adds one barrier per
sub-round that has bumped nodes. Test: m4-19's acceptance test (1-thread peak budget at
8 and 16 threads), plus Friendster level-0 reserved peak.

**Safe claims and do-not-claim.** Safe: "two-phase LP needs O(n + p·T_bump) memory instead
of O(n·p) (§III-B)". Do not claim TeraPart's times for Leiden.

**Citation leads.** KaMinPar (gottesbüren 2021, queue); compressed-graph LP (Salwasser
follow-ups); TeraHAC (rejected).

**Decision proposed.** experiment (m4-19 fix).
