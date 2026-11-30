---
id: zhang-2025-frontorder
title: "FrontOrder: Frontier-Guided Graph Reordering (ICDE 2025); POSTER: Frontier-guided Graph Reordering (PPoPP 2025)"
authors: Xinmiao Zhang, Cheng Liu, Shengwen Liang, Chenwei Xiong, Yu Zhang, Lei Zhang, Huawei Li, Xiaowei Li
year: 2025
venue: ICDE 2025 (pp. 3453–3466); PPoPP 2025 poster (pp. 542–544)
doi: 10.1109/ICDE65448.2025.00258 ; 10.1145/3710848.3710895
record: openalex:W4413360254; crossref:10.1109/ICDE65448.2025.00258; crossref:10.1145/3710848.3710895 (poster)
fulltext: none (ICDE closed; ACM PDF answers 403 to automated clients)
local: none
code: https://github.com/RecoderChris/FrontOrder @ bd20f256d9e03d5e0c89fbcf7b79b7e3dfed75da (Apache-2.0); local clone /home/tux/graphlab/sota-2026-11-26/papers/compression/code/FrontOrder
read: code
read_parts: [README.md, main.cpp, order.hpp (FrontOrder() 110–300), tools/embedding.py, system/GPOP/bfs/bfs.cpp 80–165, system/GPOP/include/pcp.h 81–90]
retrieved: 2026-11-30
area: r5-storage
cites: [balaji-2018-reordering, barik-2020-vertexreordering, boldi-2004-webgraph, chen-2022-corder]
cited_by: []
---
**Problem and contract.** A vertex order for in-memory partition-centric and vertex-centric
systems (GPOP, Ligra) and one out-of-core system (GridGraph). Goal: fewer cache misses and
better load balance in BFS-like traversals. No compression goal. The order is a permutation
of the ids; results of the kernels do not change.

**How it works.** Three separate programs. (1) Sampling: a modified GPOP BFS runs from k
random sources (`-rounds`) and logs each frontier (`pcp.h:312–324`). The sources come from
`srand(time(NULL))` (`pcp.h:83`), so two runs give different samples. (2) Embedding
(`tools/embedding.py`, Python/NumPy): the feature of vertex v is the vector of its BFS level
in each sample (unreached vertices get 0, the same value as the source). (3) Reordering
(`order.hpp:110–300`, C++/OpenMP/Boost): k-means++ (K = 20 by default, at most 100
iterations, L1 distance) on the features; `rand()` without `srand` picks the first centre
(`order.hpp:122, 140`). Then each cluster is split into hot (degree above average) and cold
vertices, and both are dealt round-robin over cache-sized partitions for load balance. The
partition size is `min(L2/4 bytes, n / (4 · threads))` rounded down to a power of two, with
`threads = omp_get_max_threads()/2` (`main.cpp:61, 86–99`); the `-t` flag is ignored.

**Results, with their conditions.** Only the README is open. BFS average over 6 graphs, 2×
Xeon Platinum 8163 (48 cores, up to 96 threads), 512 GB: Ligra 7,149 MTEPS against 5,210
for "baseline (without reordering)" and 5,807 for the best prior order (Corder); GPOP 7,262
against 5,266 (best prior: Rabbit, 5,856); GridGraph 401 against 272 (best prior: DBG, 309).
So +37% (Ligra) and +47% (GridGraph) against the input order, BFS only. Not given: PageRank,
WCC, SSSP or triangle numbers; the reordering time; the sampling and embedding time; the
thread count of each run; the graphs. The program prints only "reordering latency", which
excludes sampling, embedding, file I/O and the graph rebuild (`main.cpp:122–126`). Break-even
in kernel runs: cannot be computed from open material.

**Limits.** Paper closed; every number above is a README claim. Not deterministic: random
BFS sources seeded by the clock; the permutation also depends on the machine's thread count
through the partition size. Needs the whole graph in RAM, plus a k-by-n feature matrix as
text, plus n `Node` objects each with a heap vector. Cost per k-means iteration is
O(n·K·k) plus O(K·n) for the cluster rebuild (`order.hpp:188–200`). Effect on gap coding:
not reported; spreading each cluster over all partitions breaks the locality that gap
coding needs (inference from the code, not measured).

**Takeaways for Everygraph.** None for the codec or for D14. The co-active-in-frontier idea
is already served by the BFS order of m1-09 (BFS kernel 0.31–0.64 of input time there,
`lab/m1-09-hierarchy-order/results/README.md`, kernel table). New against the 2026-11
review: the non-determinism is in the sampling (`pcp.h:83`) and in the thread-dependent
partition size, not only in `rand()`. Cheapest test, if ever wanted: run it on lj as a
benchmark arm in GraphBrew-style harness, sampling time included. Licence allows reading.

**Safe claims and do-not-claim.** Citable from the code and README only: README
claims BFS +37% (Ligra) and +47% (GridGraph) against the input order on 6 graphs (2× Xeon
Platinum 8163); the code seeds BFS sources with the clock (`pcp.h:83`) and sizes partitions
from the thread count (`main.cpp:61, 86–99`), so the order is not deterministic. Do not
claim: per-kernel gains beyond BFS, reorder or sampling time, or anything from the closed
ICDE paper.

**Citation leads.** HisOrder and GraphBrew (queue); GPOP
(partition-centric processing) for the target system.

**Decision proposed.** reject (as an Everygraph order); monitor the ICDE paper only for its
per-kernel and preprocessing-time tables.
