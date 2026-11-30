---
id: then-2014-msbfs
title: The More the Merrier: Efficient Multi-Source Graph Traversal
authors: Manuel Then, Moritz Kaufmann, Fernando Chirigati, Tuan-Anh Hoang-Vu, Kien Pham, Alfons Kemper, Thomas Neumann, Huy T. Vo
year: 2014
venue: PVLDB 8(4)
doi: 10.14778/2735496.2735507
record: openalex:W2394534308
local: /home/tux/graphlab/papers/kernels/2014-then-msbfs.pdf sha256:fb7544b54bbfb375e94f36f897566547f468db8fb264b184afd75025a4de1901
code: https://github.com/mtodat/ms-bfs (not cloned)
read: full
read_parts: [§1–7, Listings 1–4, Tables 1–4, Figs. 1–7] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs]
cited_by: [wang-2024-clusterbfs]
---
**Problem and contract.** Many BFSs on one graph (all-vertices closeness), sharing explorations on one core without atomics.

**How it works.** ω-bit fields seen/visit/visitNext per node (bit i = BFS i); D = visit[v] & ~seen[n]; aggregated neighbour processing in two phases (60–110% gain); direction optimization; up to 512 BFSs per cache line; grouping sources by degree. Memory P × 3 × N × ω bits.

**Results, with their conditions.** 4 × E7-4870 v2 (60 cores): LDBC 1M all-vertices closeness 2:15 h (one BFS per source) → 0:22 h (DO-BFS) → 0:02 h (MS-BFS) (Table 4); 670 GTEPS (Fig. 5).

**Limits.** Small-world graphs only; 3ω bits per node per run; baselines are single-threaded BFSs; some runs extrapolated.

**Takeaways for Everygraph.** The primitive for exact or sampled closeness and distance distributions (#52, #183 batch pairs). Deterministic by construction; ω is a budget knob; with aggregated processing it streams in node order. Our `multi_bfs` is a 64-bit form of it.

**Safe claims and do-not-claim.** Safe: "12–29× over one DO-BFS per source for closeness on 60 cores." Do not claim it for a single BFS.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment when centralities start, as the multi-source primitive.
