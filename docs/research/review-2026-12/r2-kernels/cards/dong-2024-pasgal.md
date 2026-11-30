---
id: dong-2024-pasgal
title: PASGAL: Parallel And Scalable Graph Algorithm Library
authors: Xiaojun Dong, Yan Gu, Yihan Sun, Letong Wang
year: 2024
venue: SPAA 2024 (brief announcement)
doi: 10.1145/3626183.3660258
arxiv: 2404.17101
record: openalex:W4396812314
fulltext: https://arxiv.org/abs/2404.17101v1
local: /home/tux/graphlab/sota-2026-11-26/papers/kernels/2404.17101.pdf sha256:73361eaa0c98ef75e41a1121ead60b659160355e90d5f37c3c1ea223027b7f80
code: https://github.com/ucrparlay/PASGAL, snapshot without .git at sota-2026-11-26/papers/kernels/code/ucrparlay_PASGAL (MIT); commit to pin
read: full
read_parts: [§1–4, App. Tables 2–5, Figs. 1–2; src/BFS/bfs.h:1–223, src/hashbag.h:1–152, src/graph.h:24–75] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [dhulipala-2018-gbbs, beamer-2015-gap, beamer-2012-dobfs, blelloch-2020-parlaylib]
cited_by: [wen-2025-practicalbfs]
---
**Problem and contract.** BFS, SCC, BCC and SSSP (k-core later) for large-diameter graphs, where O(D) synchronized rounds dominate.

**How it works.** Vertical granularity control: a task runs a local search of up to 128 nodes over several hops; frontiers in hash bags (geometric chains of open-addressing chunks); distances by `write_min` (a node may be visited more than once); frontier i holds distances in (2^(i−1), 2^i], 9 bags; the local queue switches off when the frontier grows more than 10×; sparse or dense by a sampled size estimate; dense mode pulls with early break.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads. BFS (Table 5), PASGAL / GBBS / GAP: orkut 0.012 / 0.007 / 0.011 s; twitter 0.136 / 0.077 / 0.116; road AF 0.05 / 0.7 / 0.2; NA 0.31 / 5.4 / 1.4. SCC on roads 1.40–3.34 s against GBBS 24.6–129 s (Table 4). SSSP results are not shown.

**Limits.** BFS returns distances, not parents (bfs.h:217). Up to 2× slower than the best baseline on social graphs. Memory: nine bags, each with a pool of at least 2n entries, so 85–160 B of BFS state per node (inference from bfs.h:41–44, hashbag.h:29–40). Bag order depends on CAS timing (the set is deterministic, the order is not).

**Takeaways for Everygraph.** VGC keeps BFS distances unique, so a VGC mode for high-diameter graphs fits D14 (our parents come from the distances). Under our budget it needs one shared bag or a bounded block pool. Our official orkut comparison with PASGAL (0.0247 s, distances) is a different contract from our BFS with parents. Test: an OSM road graph at 16 threads, ours vs GAP vs PASGAL, with peak RSS.

**Safe claims and do-not-claim.** Safe: "PASGAL's VGC BFS was 4–7× faster than GAP on OSM roads on 192 hyper-threads (Table 5)." Do not claim it computes parents or is low-memory.

**Citation leads.** Wang et al. SCC (SIGMOD'23); Dong et al. SPAA'21; Orionet PPSP (SPAA'25); Hyb-Stepping (FCPC'25).

**Decision proposed.** experiment: a bounded-memory VGC mode for high-diameter BFS and SSSP, chosen by a sampling rule.
