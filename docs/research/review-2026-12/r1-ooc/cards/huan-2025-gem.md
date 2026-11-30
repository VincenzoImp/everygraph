---
id: huan-2025-gem
title: "Gem: Scalable Monotonic Graph Processing Beyond Billion-Scale on a Single Machine"
authors: Chengying Huan, Zhengyi Yang, Haoshen Yang, Shaonan Ma, Rong Gu, Fang Xi, Yongchao Liu, Guihai Chen, Chen Tian
year: 2025
venue: PACMMOD 3(6), art. 330 (SIGMOD 2026)
doi: 10.1145/3769795
fulltext: https://dl.acm.org/doi/pdf/10.1145/3769795 (downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/huan-2025-gem.pdf sha256:59539728b265803ebf80e28af4c0607f4f611399ceac653eeb62abc1a3aa4c0a
code: none found (GitHub search "Gem monotonic graph out-of-core", 2026-11-30)
record: S2:3ea5ace731716afa31702f40cdd87865c3caa7ca (DBLP journals/pacmmod/HuanYYMGXLCT25)
read: full
read_parts: [all 30 pages: §§ 1–9, Tables 1–5 (Table 5 values are not in the text layer; speed-ups quoted from the text only), Figs. 1–27]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [vora-2019-lumos, zhu-2015-gridgraph, kim-2022-blaze]
cited_by: []
---
**Problem and contract.** **Point-to-point** monotonic queries `src → dest` (shortest path,
widest path, reachability, BFS with unit weights, kNN, MCST) on graphs larger than memory.
Every pruning rule needs both a source and a destination (§ 3, Table 3): `LB(src → v) +
LB(v → dest) ≥ UB(src → dest)`.

**How it works.** Offline: 10 iterations of PageRank (out of core, with LUMOS), then an edge
score `min(R(u), R(v)) ⊕ w` and a top-k selection of edges into an in-memory **graph
sketch** (§ 5.1). A **graph abstraction** (GA) adds one abstract vertex per partition and
"bound-aware virtual edges" weighted by each partition's minimum edge weight; Dijkstra on
the small GA gives lower bounds F[v] and B[v] (§§ 5.2–5.3). Online: partitions are loaded by
priority `F + B`; vertex-level and partition-level pruning skip edges that cannot lie on a
shorter path (§ 5.4). I/O through `mmap` (`MAP_PRIVATE`, `MADV_WILLNEED`) (§ 6). 3 k lines of
C++.

**Results, with their conditions.** 2 × Xeon E5-2640 v2 (16 threads), 256 GB, one SATA SSD
(650 MB/s), memory limited by cgroups to 1/2, 1/4, 1/8 of the graph; 20 random query pairs;
"Gem produces the same outputs as all baselines" (§ 7.1). Up to 12.58× over Wonderland,
135.40× over GridGraph, 14.90× over Blaze, 44.21× over LUMOS (Twitter shortest path,
Fig. 13). Bound estimation is 0.58–12.51% of query time. Friendster: about 400 s of
preprocessing against about 10 s per query, so it pays off after 2–3 queries against
GridGraph (§ 7.14). Sketch size best at 10–40% of the graph (Fig. 19): **the memory budget
is spent on a resident sketch**, and a larger budget gives tighter bounds (§ 7.2). NVMe
(2.88 GB/s): 1.68–10.90× over Wonderland only.

**Limits.** Point-to-point only: no bound exists for single-source-to-all BFS or SSSP, or for
whole-graph WCC labels. Baselines are whole-graph engines run for one pair. SATA SSD; NVMe
only against Wonderland. No code.

**Takeaways for Everygraph.**
- **Changes a decision:** #46's open item "bound-based pruning" does not apply to the 0.1 or
  Graphalytics kernels (BFS, SSSP, WCC to all nodes). Gem's technique belongs to m7-03
  (out-of-core point queries) only. Pruning is exact there (valid lower bounds; identical
  outputs reported), so it would be D14-safe.
- A second form of partial residency: spend the budget on a **query-guiding sketch** (a
  chosen subset of edges kept in RAM) rather than on a cache of whole blocks. Worth noting
  for m7-03, not for whole-graph kernels.

**Safe claims and do-not-claim.**
- Safe: Gem prunes point-to-point monotonic queries out of core with lower bounds from an
  in-memory sketch, and reports outputs identical to its baselines.
- Do not claim: that Gem speeds up whole-graph BFS, SSSP or WCC; any number on NVMe against
  Blaze or GridGraph.

**Citation leads.** Wonderland (sketch); SGraph, Tripoline, RisGraph (in-memory pruning);
KickStarter; GraphQ (abstraction-guided point queries).

**Decision proposed.** reject for #46; route to m7-03 (point queries), with Wonderland and
GraphQ.
