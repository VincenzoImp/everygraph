---
id: hanauer-2022-dynamicsurvey
title: "Recent Advances in Fully Dynamic Graph Algorithms – A Quick Reference Guide"
authors: Kathrin Hanauer, Monika Henzinger, Christian Schulz
year: 2022
venue: ACM Journal of Experimental Algorithmics 27 (arXiv 2102.11169)
arxiv: 2102.11169
doi: 10.1145/3555806
record: crossref:10.1145/3555806; arxiv:2102.11169v6
fulltext: https://arxiv.org/pdf/2102.11169
local: /home/tux/graphlab/papers/r9-dynamic/2022-hanauer-dynamic-survey.pdf sha256:08b5cb464238dba853e677dd775b9fa0fb7c6282ad6fc30c23b9c5e45fb64c5e
code: none
read: partial
read_parts: [abstract, §1, list of §3 problem sections (3.1–3.13), §3.5 k-core, §3.11 graph clustering, §3.12 centralities (opening)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sariyuce-2013-streamingkcore]
cited_by: []
---
**Problem and contract.** A reference guide to theory and engineering results on fully
dynamic graph algorithms (insertions and deletions) per problem: connectivity and BFS/DFS
trees, cycle detection, matching, k-core, subgraph counting, diameter, independent set,
shortest paths, flows, clustering, centralities, partitioning (§3.1–§3.13).

**How it works.** Per problem: theory bounds, then experimental studies (§3).

**Results, with their conditions.** The authors' own diagnosis: theory results "have
received very little attention from the practical perspective. Few of the algorithms are
implemented and tested on real datasets" (abstract). For dynamic clustering (§3.11),
the engineering line is modularity-based (Louvain warm starts, Aynaud and Guillaume's
stability-driven initialisation), with stability between snapshots named as the key
problem.

**Limits.** Quick reference; per-problem depth varies.

**Takeaways for Everygraph.**
- *Negative result for the plan*: for most kernels in Everygraph's catalog, fully dynamic
  algorithms that are both practical and exact are rare; the practical ones handle
  insertions (connectivity, k-core, SSSP with non-negative weights) or are approximate.
  This supports "incremental where cheap (degrees, components, core numbers by exact
  insertion), recompute otherwise" in m9-04, and an honest "recompute" entry in each
  capability sheet.
- Stability as a goal of dynamic clustering is old (Aynaud & Guillaume); Everygraph's
  determinism is a stronger, different property (same input, same output) and does not
  give stability across appends by itself.

**Safe claims and do-not-claim.** Safe: "Few fully dynamic graph algorithms have been
implemented and evaluated on real data (Hanauer et al. 2022)." Do not cite it for
specific speed-ups.

**Citation leads.** Rossetti & Cazabet survey of dynamic community detection (ACM CSUR
2018); Aynaud & Guillaume (stable Louvain); dynamic SSSP experimental studies.

**Decision proposed.** adopt as evidence for the capability-sheet entries.
