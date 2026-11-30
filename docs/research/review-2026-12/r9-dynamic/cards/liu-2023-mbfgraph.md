---
id: liu-2023-mbfgraph
title: "MBFGraph: An SSD-based External Graph System for Evolving Graphs"
authors: Chun-Yi Liu, Wonil Choi, Soheil Khadirsharbiyani, Mahmut Kandemir
year: 2023
venue: SC 2023, pp. 1–13 (the PDF's own title reads "An SSD-Based Analytics System for Evolving Graphs")
doi: 10.1145/3581784.3607070
record: crossref:10.1145/3581784.3607070
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r9-dynamic/2023-liu-mbfgraph.pdf sha256:38459365f5420c0551469f1e093d2cc4f18b8d1cd61ad1aded25f2f597014969
code: not checked
read: partial
read_parts: [§1–§4, §5 overview (MBF-query, MBF-construct, MBF-sort), §6.1 setup, §6.3 static and evolving results, FPR analysis]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [yu-2024-lsmgraph, zhang-2026-dynsurvey]
---
**Problem and contract.** Fully external analytics (X-Stream model) on an SSD with a
few GB of RAM, where the edge file is not sorted because the graph keeps changing.

**How it works.** (§5.) One Bloom filter of source ids per 1–2 KB edge block — millions
of filters. In an iteration with few active vertices, the active set is tested against
every filter (SIMD) and only matching blocks are read; above a threshold of active
vertices (2.7 M) the plain full scan is used. MBF-sort groups edges by filter hash to
lower false positives without a full sort. Updates are appended to the edge file;
deletions are purged.

**Results, with their conditions.** 4-core i7-4790, one SATA SSD (Samsung 870 EVO,
≈500 MB/s), 4 GB RAM; graphs 15–475 GB (§6.1). On the 475 GB web graph, 24% less time
than GridGraph for BFS and 60% for PageRank (Fig. 9c). The false-positive rate grows with
the frontier: 0.0001% → 20% over the first six BFS iterations (12 to 945,268 active
vertices). Evolving case: 10 M insertions or deletions on two graphs.

**Limits.** SATA-class device and an X-Stream baseline; the win is in sparse iterations
only; an evolving test of 10 M edges is small against 63 B.

**Takeaways for Everygraph.**
- *A sorted run with a sparse index already gives exact block skipping*; Bloom filters
  are for data that is not sorted. Everygraph sorts every run at append time, so the
  technique has no place. It would matter only if an unsorted append log were read by
  kernels before its merge — which synthesis § 4 avoids. Where: none. Licence: idea.
- The frontier-size switch (skip-by-index below a threshold, full scan above) matches the
  direction-optimizing and r1-ooc sparse/dense rules; nothing new.

**Safe claims and do-not-claim.** Safe: "per-block Bloom filters cut BFS 24% and PageRank
60% against GridGraph on a 475 GB graph with 4 GB RAM on one SATA SSD (SC 2023)." Do not
generalise to NVMe or to sorted layouts.

**Citation leads.** GraphSSD; LUMOS (r1-ooc).

**Decision proposed.** reject.
