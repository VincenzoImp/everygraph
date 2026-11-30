---
id: gan-2025-graphcsr
title: "GraphCSR: A Degree-Equalized CSR Format for Large-Scale Graph Processing"
authors: Xinbiao Gan, Tiejun Li, Chunye Gong, Dongsheng Li, Dezun Dong, Jie Liu, Kai Lu
year: 2025
venue: PVLDB 18(11):4255–4268
doi: 10.14778/3749646.3749691
record: openalex:W4413978139; crossref:10.14778/3749646.3749691
fulltext: https://www.vldb.org/pvldb/vol18/p4255-gan.pdf (CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/r5-storage/2025-gan-graphcsr.pdf sha256:eed07221c0bbc6d252b6058372ccc8c10806b2cefa616c50e6be3b9c229c96bc
code: https://anonymous.4open.science/r/GraphCSR-450E (not fetched)
read: partial
read_parts: [abstract, §1, §3.1–3.3 with Algorithms 2–3, Table 1, §5.1 text, §5.5–5.6, §6]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** A CSR variant that drops per-vertex row pointers for low-degree
vertices. Exact; no compression of the column array (`COL is identical for all CSRs`,
§5.1 footnote 2).

**How it works.** Vertices must be sorted by descending degree first (§3.3). Vertices with
degree > Thr keep a normal row-pointer array. Vertices with degree ≤ Thr are grouped by
degree; a group stores one start offset, and a vertex's list is found by arithmetic. Pairs
of complementary degrees (1+4, 2+3 for Thr = 4) are "fused" into synthetic vertices, with a
`fusion_count` array (§3.1–3.2). Thr ≈ 9 on Kronecker graphs (§4.3).

**Results, with their conditions.** Memory and GTEPS on Tianhe-Exa (up to 79,024 nodes,
Phytium 16-core) and a 512-node HG2 system; Graph500 BFS 1.6× the June 2023 top entry
(abstract, Table 2). Preprocessing (the degree sort) "only 2.07 seconds" at 512 nodes
(§5.6), graph and thread count not stated in that sentence. No single-machine kernel gains
against the input order; baselines are other formats (CSR, DCSR, CSCSR, BCSR, CSR5, CSB),
not other orders.

**Limits.** The saving is on the offsets array only. The required degree-descending order
destroys the input order's gap locality (m1-09: random-like orders cost 5–31% of our bits;
degree sort was not measured there, DBG was). Distributed HPC setting; no
determinism or memory-budget discussion.

**Takeaways for Everygraph.** None to adopt. Our offsets are already two Elias–Fano
sequences (0.23–0.76 bits per entry with index on m1-09 graphs, `m1-09 results/README.md`,
locality table note); GraphCSR's gain is on that part only, and it costs a degree order.
Its "implicit degree from group" idea is weaker than Elias–Fano for our access pattern.

**Safe claims and do-not-claim.** Citable: GraphCSR removes row pointers of
low-degree vertices by grouping vertices of equal degree, which requires a degree-descending
order; the column array is unchanged (§3, §5.1 footnote 2). Graph500 BFS results are on
Tianhe-Exa and HG2 clusters (Table 2). Do not claim: any single-machine gain, any gain
against an input order, or that it reduces the size of the neighbour ids.

**Citation leads.** None worth chasing for storage. Code:
anonymous.4open.science/r/GraphCSR-450E (not fetched).

**Decision proposed.** reject (for storage); read: partial is enough because it cannot
change a decision.
