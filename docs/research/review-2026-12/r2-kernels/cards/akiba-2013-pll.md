---
id: akiba-2013-pll
title: Fast Exact Shortest-Path Distance Queries on Large Networks by Pruned Landmark Labeling
authors: Takuya Akiba, Yoichi Iwata, Yuichi Yoshida
year: 2013
venue: SIGMOD 2013
doi: 10.1145/2463676.2465315
arxiv: 1304.4661
record: crossref:10.1145/2463676.2465315
local: /home/tux/graphlab/papers/r2-kernels/2013-akiba-pll.pdf sha256:11aa6c43bec94cbcd41395fd3c69adc8caef8187d06b66e859f523f0d828bfe7
read: full
read_parts: [§1–8, Algs. 1–3, Theorems 4.1–4.4, Tables 1, 3, 4, Fig. 2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Pruned BFS from nodes in degree order; prune when labels already give the distance; u8 distances; t bit-parallel BFSs of 64 roots first; sequential, order-dependent build.

**Results, with their conditions.** Xeon X5670, one thread (Table 3): Hollywood (1.1 M, 114 M) 15,164 s, 12 GB, 15.6 µs/query, 2,098 + 64 labels per node; Indochina (7.4 M, 194 M) 6,068 s, 22 GB; BFS 1.2–1.5 s per query on the same graphs.

**Limits.** Labels grow on dense social graphs; the index far exceeds the graph; sequential build.

**Takeaways for Everygraph.** A whole-graph index on Friendster or twitter is infeasible within a budget (hundreds of GB by extrapolation); keep #96's scope (the k-core or a quotient). The bit-parallel landmark layer is cheap and exact. A fixed order gives a canonical index.

**Safe claims and do-not-claim.** Do not claim it scales to billions of edges.

**Citation leads.** PSL (parallel PLL, SIGMOD'19); hub labeling; ALT.

**Decision proposed.** experiment, restricted to the core or a quotient (#96).
