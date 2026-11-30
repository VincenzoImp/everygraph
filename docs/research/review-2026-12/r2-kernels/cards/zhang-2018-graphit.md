---
id: zhang-2018-graphit
title: "GraphIt: A High-Performance Graph DSL"
authors: Yunming Zhang, Mengjiao Yang, Riyadh Baghdadi, Shoaib Kamil, Julian Shun, Saman Amarasinghe
year: 2018
venue: OOPSLA 2018 (PACMPL 2, article 121)
arxiv: 1805.00923
fulltext: https://arxiv.org/abs/1805.00923
local: /home/tux/graphlab/papers/kernels/2018-zhang-graphit.pdf sha256:dd87f6042ce228ef4a12d15ac53426a3d78e739ca439ec06cbc59f75f298df94
code: https://github.com/GraphIt-DSL/graphit @ 2e0149719b10484ae4caf99257fa9448bc1aa9a9 (MIT; last commit 2021-02-22)
read: partial
read_parts: [§3 (cache and NUMA optimizations), §7 setup, Tables 6–7 and the PR text; code apps/pagerank.gt, test/input_with_schedules/pagerank_benchmark_cache.gt, src/runtime_lib/infra_gapbs/segmentgraph.h, graph.h buildPullSegmentedGraphs (lines 460–520); the earlier full read is delegated (sota-kernels row 11), Cagra card in the earlier review]
retrieved: 2026-11-30
record: arxiv:1805.00923 (PACMPL 2 OOPSLA, DOI 10.1145/3276491)
cites: [shun-2013-ligra, nguyen-2013-galois, zhu-2016-gemini, grossman-2018-grazelle]
cited_by: []
area: r2-kernels
---
**Problem and contract.** A DSL that separates the algorithm from the schedule (push,
pull, frontier form, cache segmenting, NUMA). For PageRank, the cache optimization is
CSR segmenting from Cagra (Zhang et al., BigData'17).

**How it works (code).** `buildPullSegmentedGraphs` cuts the sources into `numSegments`
equal ranges and builds, for each range, a sub-CSR of the in-edges whose source is in the
range: `edgeArray` (4 B per edge), `vertexArray` (8 B per destination present in the
segment) and `graphId` (4 B per such destination, the global id) (segmentgraph.h:11–71,
graph.h:460–520). The pull runs segment after segment; inside a segment, destinations
run in parallel and read only the segment's slice of `contrib`, which fits the LLC. The
schedule is `DensePull` with `configApplyNumSSG(..., "fixed-vertex-count", argv[2])`
(pagerank_benchmark_cache.gt). PageRank values are `double` (apps/pagerank.gt).
- Extra memory: a second copy of the in-adjacency (4 B per entry) plus 12 B per
  (destination, segment) pair. For an undirected graph the number of such pairs equals
  the PNG count at the same width (`counts/png-count.md`).
- Summation order: each destination sums its sources segment by segment in ascending
  order, so the order is ascending source id, the same as GPOP's gather. Deterministic
  (inference from the code: the segments run one after another).

**Results, with their conditions.** 2 × 12-core Xeon E5-2695 v3, 48 hyper-threads,
128 GB DDR3-1600, 30 MB LLC per socket, THP on (§7). Table 6: Friendster (FT) 65.6 M
vertices, 3.6 B edges (each undirected edge counted both ways: the same SNAP graph as
ours). Table 7, PageRank, 20 iterations, f64: GraphIt 32.571 s (1.63 s/iteration),
Gemini 44.60, Grazelle 54.36, Galois 117.468, Ligra 201.0. Twitter (41 M, 1,469 M):
GraphIt 8.707 s. GraphIt is "up to 54% faster than the next fastest" on PR because it
uses cache and NUMA optimizations together (§7.1). The Friendster schedule mixes
segmenting with NUMA placement on two sockets.

**Limits.** Two sockets with NUMA; four DDR channels per socket. A segmented copy of the
graph. The project has been inactive since 2021.

**Takeaways for Everygraph.**
- The only like-for-like external PageRank number on SNAP Friendster in our reading:
  1.63 s/iteration f64 on 2 × 12 Haswell cores. Ours: 34.67 s for 10 iterations f32 =
  3.47 s/iteration, 16 threads, compressed graph in the heap
  (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`, case `pr-ram`).
  Different machines, sockets and precision: this is a scale check, not a ratio. It says
  a 2× gap is plausible; it does not measure one.
- CSR segmenting is the third deterministic layout for #22, beside GPOP/PCPM and PB. Its
  segments are LLC-sized, so its pairs per entry are lower than PCPM's L2-sized parts
  (Friendster: 0.27 at 2^20 nodes against 0.74 at 2^16), but its random reads hit L3,
  not L2. On Zen 4 each CCD has its own 32 MB L3, so a segment must fit 32 MB, and both
  CCDs hold a copy.
- Cheapest falsifiable test: the same lab prototype with a "segment" arm (sources cut
  into L3-sized ranges, a segmented copy of the in-lists) against the PCPM arm, Friendster,
  16 threads, f32.

**Safe claims and do-not-claim.**
- Safe: "GraphIt ran 20 f64 PageRank iterations on SNAP Friendster in 32.6 s on a
  2 × 12-core Haswell (Table 7), the fastest of seven frameworks there."
- Do not claim: "GraphIt is 2× faster than Everygraph": different machine, sockets,
  precision and storage.

**Citation leads.** Cagra (Zhang et al., BigData'17); ordered GraphIt (CGO'20);
GraphIt GPU (CGO'20); Grazelle and Gemini (read by the locality reader); PriorityGraph.

**Decision proposed.** experiment, as one arm of the #22 prototype. Do not adopt the DSL.
