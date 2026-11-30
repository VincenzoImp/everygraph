---
id: wang-2021-qbs
title: "Query-by-Sketch: Scaling Shortest Path Graph Queries on Very Large Networks"
authors: Ye Wang, Qing Wang, Henning Koehler, Yu Lin
year: 2021
venue: SIGMOD 2021
arxiv: 2104.09733
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2104.09733.pdf sha256:859e06c5c5bea32eebd7e86e51ed758445ab6c57b5488e7c31d144ef60e8c069
record: arXiv:2104.09733
read: partial
read_parts: [§1 (by me, 2026-11-30), scan of §2-5 for the labelling, meta-graph and determinism statements; subagent: § 6.1-6.2, Tables 2-3]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** Xeon W-2175, 512 GB; 20 landmarks, 20 B per node. Returns the shortest-path graph (all shortest paths). Friendster: labels 1.22 GB plus 0.01 GB meta-graph; build 416.5 s with 12 threads (2,354 s on one); query 11.97 ms against 3,600 ms for bidirectional BFS (Table 2). Twitter 164 ms; orkut 4.2 ms. In RAM.

**Takeaways.** Closest fit for m7-07 (paths, k × n bytes, Friendster measured) and for an "all shortest paths (bounded)" result in m7-02.

**Safe claims and do-not-claim.** Safe: "QbS returned all shortest paths on Friendster in about 12 ms in RAM (Table 2)".

**Citation leads.** its baselines (PLL, HL).

**Decision proposed.** experiment (m7-07), the first candidate.

**Additions, 2026-11-30 (partial read by me).** QbS answers the shortest-path-graph
query: the subgraph of all shortest paths between two vertices, without enumerating
paths (§1). That is the GQL ALL SHORTEST answer in a compact form, which GQL and GPC treat
as deterministic (`deutsch-2022-gpml`, `francis-2023-gpc`). The labelling is deterministic
for a fixed landmark set, so the parallel build is thread-count independent (§1,
contribution 2). Read depth stays partial: the proofs and §6.3-6.5 were not read.
