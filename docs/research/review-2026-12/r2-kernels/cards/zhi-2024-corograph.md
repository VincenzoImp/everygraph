---
id: zhi-2024-corograph
title: CoroGraph: Bridging Cache Efficiency and Work Efficiency for Graph Algorithm Execution
authors: Xiangyu Zhi, Xiao Yan, Bo Tang, Ziyao Yin, Yanchao Zhu, Minqi Zhou
year: 2023
venue: PVLDB 17(4), 891–903
doi: 10.14778/3636218.3636240
record: crossref:10.14778/3636218.3636240
fulltext: https://www.vldb.org/pvldb/vol17/p891-zhi.pdf
local: /home/tux/graphlab/papers/r2-kernels/2024-zhi-corograph.pdf sha256:ab4d3e31b595effbbe57d5de6927d7d6b28e240fcdbe07359fc9988322813453
code: https://github.com/DBGroup-SUSTech/corograph @ 220e0d30b6de9c367478da20ed4e8fdc07d26258 (Apache-2.0; Galois-based)
read: full
read_parts: [§1–7, Tables 1–5, Figs. 10–11; code app/pr/crg-pr.cpp 1–208, libcoro Executor_EdgeMap.h 1–110, Partition_Graph.h 180–205] (delegated; Table 5 re-checked by the area author)
retrieved: 2026-11-30
area: r2-kernels
cites: [lakhotia-2020-gpop, zhang-2018-graphit, nguyen-2013-galois, zhu-2016-gemini]
cited_by: []
---
**Problem and contract.** Combine priority-ordered (work-efficient) frontiers with cache-efficient scatter/gather, plus coroutine software prefetching.

**How it works.** Messages scattered into L2-sized blocks (2^18 vertices) through per-thread buffers; one thread gathers a block; C++20 coroutines (2 per thread, groups of 64–128 vertices) issue prefetches that switch off after a block has served about n_b vertices; 64 B offset entries per node with inline edges.

**Results, with their conditions.** Server B: Xeon Gold 6230R, 2 sockets (NUMA scheduling is described in §6), 640 GB. Table 2: Friendster 125 M vertices, 3,612 M edges (the SNAP edges with sparse ids). Table 5, Friendster, PageRank seconds at 16 / 32 threads: Galois 6.99 / 3.86 (racy, see below), GPOP 8.61 / 7.66, CoroGraph 7.52 / 6.43. Table 4, orkut, 8 threads, server A (Gold 5122, 4 cores): GPOP 738 ms, CoroGraph 680, GraphIt 1173, Gemini 1208. §7.2: CoroGraph only matches GPOP on PageRank. The iteration count is not stated in the table; the reader infers 10 vanilla iterations from Table 4's edge counts (inference). SSSP baselines use Bellman–Ford for Ligra, Gemini and GPOP (confirms the earlier note).

**Limits.** The public PageRank code is broken as read (not run): `scatterFunc` returns `curpr[src]/deg[src]` as uint32 (crg-pr.cpp:43), which is 0, so the frontier empties after one pass. The paper's numbers came from other code. Sockets and memory channels are not given. The text and Table 4 disagree on which systems ran PageRank-delta.

**Takeaways for Everygraph.** Two things. (1) **The only third-party GPOP number on SNAP Friendster's 3.61 B adjacencies: 8.61 s at 16 threads on a 2-socket Gold 6230R (Table 5).** Ours: 34.67 s for 10 f32 iterations at 16 threads (X file). A 2-socket Cascade Lake has about 12 DDR4-2933 channels against our 2 DDR5 channels (inference from the processor model; the paper does not say), so the 4× is mostly a different memory system: a scale check, not a ratio. (2) Coroutine prefetch targets latency; if our pull is bandwidth-bound it helps little. Plain software prefetch of rank[u] a fixed distance ahead in the decoded in-list is the cheap, deterministic form.

**Safe claims and do-not-claim.** Safe: "CoroGraph reports GPOP at 8.61 s and itself at 7.52 s for PageRank on Friendster (3.61 B edges) at 16 threads on a 2-socket Xeon Gold 6230R (Table 5)." Do not claim the iteration count or a ratio against our time.

**Citation leads.** Galois PageRank-delta; Syze (TPDS'23, built on GPOP, claims up to 2.81× over GPOP; not obtained).

**Decision proposed.** reject CoroGraph; experiment with plain prefetch (T1 of the locality reader, P4 in synthesis).
