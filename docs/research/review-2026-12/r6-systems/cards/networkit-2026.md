---
id: networkit-2026
title: NetworKit 11.3 (code), with Staudt et al. 2016 and Angriman et al. 2022
authors: Christian L. Staudt, Aleksejs Sazonovs, Henning Meyerhenke (2016); Eugenio Angriman, Alexander van der Grinten, Michael Hamann, Henning Meyerhenke, Manuel Penschuck (2022)
year: 2026
venue: software; Network Science 4(4) 2016; Massive Graph Analytics (CRC) 2022
doi: 10.1017/nws.2016.20
arxiv: 1403.3005; 2209.13355
code: https://github.com/networkit/networkit @ 0c622017978899c9e8dfc052ee16ae62d935990d (2026-11-30, MIT)
local: /home/tux/graphlab/papers/r6-systems/Staudt2016_NetworKit_arXiv1403.3005.pdf sha256:b7fba3e11ff8b91f96980d71543ccce36aaa4bb2bc194b7259e122c9294ab36d; /home/tux/graphlab/papers/r6-systems/Angriman2022_NetworKit_arXiv2209.13355.pdf sha256:beeb86d33a9e289cb3ef3154c25837d45b2d1a6b8665730b60dd50d057bc0d28
record: arXiv:1403.3005; arXiv:2209.13355
read: code
read_parts: [subagent: Graph.hpp, AdjListGraph.hpp:96-113 and 1558 and 1717, Globals.hpp, PLM.cpp, ParallelLeiden.cpp, PageRank.cpp, KadabraBetweenness.hpp:108-123, io/NetworkitBinaryGraph.hpp, NetworkitBinaryWriter.cpp:186-262, profiling/, git log; 2016 paper § 8 text, 2022 chapter text. Myself: community/PLP.cpp:55-104, auxiliary/Random.cpp:18-35; our reference results file]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: [icebug-2026]
---
Papers read by a subagent (text only; the 2016 numbers are box plots). Code partly by me.

**Problem and contract.** A C++/OpenMP network-analysis toolkit with a Python (Cython)
front end. In RAM only; no GPU; no Arrow or Parquet upstream.

**How it works.** `Graph` = `AdjListGraph<uint64, double>`: one `std::vector` of
neighbours per node, in and out, plus weight and edge-id vectors when used
(AdjListGraph.hpp:96-113). Unweighted undirected: 16 B per edge plus 24-48 B per node of
vector headers. Main is being templated on id and weight types. `fromCSR` and
`GraphFromCoo` copy into vectors. Binary format: chunked, prefix-varint absolute ids, not
deltas (NetworkitBinaryWriter.cpp:244-260). A broad catalog: centrality (exact and
approximate betweenness, KADABRA, closeness, top-k closeness, electrical closeness,
group centralities), distances (diameter, HyperANF-like neighbourhood function, PLL),
components, community (PLM, PLP, ParallelLeiden, map equation), cores, cliques, link
prediction, sparsification, generators, layout (MaxentStress, PivotMDS), flows,
matching, "network profiles" (profiling/).

**Determinism.** Per-thread seeds are `seed + omp_get_thread_num()` (Random.cpp:31, checked
by me), so random streams depend on the thread count. PLM moves asynchronously. PLP
writes a `std::vector<bool>` from many threads (PLP.cpp:61 and 100-102, checked by me):
bits share words, so this is a data race. KadabraBetweenness has a `deterministic` flag
"regardless of the number of threads" at more cost (KadabraBetweenness.hpp:113-115).

**Memory and structure.** No budget. Each algorithm is a class with `run()` under a module
directory; Python wrappers per module (`.pyx`).

**Results, with their conditions.** Ours, official, orkut, 16 cores, f64, warm, median of
5 (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`): PageRank 20
iterations 2.738 s and 6.28 GiB peak (ours 0.504 s, 1.03 GiB); WCC 0.25 s (ours 0.020);
k-core 0.585 s (ours 0.575); triangle count 13.58 s (GAP 3.04); PLM 6.07 s;
ParallelLeiden 5.58 s at 9.14 GiB. Load (GraphFromCoo) 27 s, outside the kernel time.
The record field `affinity: [0]` is the main thread's binding under OMP_PROC_BIND, not a
one-core run: user time 210 s against wall time 42 s.

**Takeaways for Everygraph.**
1. KADABRA's deterministic mode keyed by sample index is the pattern for our approximate
   betweenness (r2/r7).
2. "Network profiles" (one call, many measures, a report) is a user feature our CLI
   `info` could grow into (r10/r12).
3. Avoid: thread-id seeding; shared `vector<bool>` writes.

**Safe claims and do-not-claim.** Safe: "on orkut, 16 cores, f64, our PageRank kernel
took 0.50 s against NetworKit 11.3's 2.74 s (official run file)". Do not claim a lead
over NetworKit in general: k-core and Leiden are level, triangle counting was not
compared, and Icebug changes the storage (card `icebug-2026`).

**Citation leads.** Angriman 2022 references (KADABRA, ParallelLeiden, PLM papers);
citers of Staudt 2016 that benchmark against it.

**Decision proposed.** monitor; re-measure against Icebug (E-r6-1).
