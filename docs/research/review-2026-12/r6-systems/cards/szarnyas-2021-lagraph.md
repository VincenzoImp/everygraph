---
id: szarnyas-2021-lagraph
title: "LAGraph: Linear Algebra, Network Analysis Libraries, and the Study of Graph Algorithms" (with SuiteSparse:GraphBLAS 10.5.4 and python-graphblas)
authors: Gábor Szárnyas, David A. Bader, Timothy A. Davis, James Kitchen, Timothy G. Mattson, Scott McMillan, Erik Welch
year: 2021
venue: IPDPS Workshops (GrAPL) 2021
arxiv: 2104.01661
code: https://github.com/GraphBLAS/LAGraph @ 7543de1f310371c540c23ff5da82705aa4e94ea0 (2026-07-21, v1.2, BSD-2-Clause); https://github.com/python-graphblas/python-graphblas @ c23dc85066f3715b1d77337b027b9c6923bbb6a7 (2026-11-29, Apache-2.0)
local: /home/tux/graphlab/papers/r6-systems/Szarnyas2021_LAGraph_arXiv2104.01661.pdf sha256:d61efa1f96b928fae8c419debdbaf3725118ed58e8968c4c1276fe79f14e5c87; /home/tux/graphlab/papers/r6-systems/GraphBLAS_UserGuide.pdf sha256:2c946d75ca8b49b9756c28cd4cd6b8afa49d25a82436946e8ad7650ceabb09b0
record: arXiv:2104.01661
read: partial
read_parts: [subagent: LAGraph paper Tables III-IV (pp. 8-9); GraphBLAS user guide on sparsity formats, the ANY monoid, AxB methods, V3 history, 32/64-bit indices, serialization; LAGraph src/algorithm and experimental listings, LG_CC_FastSV6.c, LAGraph_cdlp.c:30-36, LAGr_PageRankGX.c:2-26; python-graphblas io/]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent; not checked by me at the pages.

**Problem and contract.** Graph algorithms written in the GraphBLAS (sparse linear
algebra over semirings). SuiteSparse picks among CSR/CSC, hypersparse, bitmap and full
formats by density, with 32- or 64-bit indices since v10. OpenMP plus a JIT. In RAM.

**Determinism.** The user guide states that "round-off errors can differ with the number
of threads used, for floating-point types", and that the ANY monoid is non-deterministic
unless paired with PAIR (subagent, guide about lines 3494-3506 and 18558). Integer
results (CC labels, BFS levels, triangle counts) are exact.

**Results, with their conditions.** LAGraph paper Table III: 20-core Xeon E5-2698 v4,
40 threads, 256 GB; GAP graphs. Twitter (61.6 M nodes, 1.47 B entries): PageRank GAP
15.16 s against SuiteSparse 17.21 s; CC 0.23 against 1.47; TC 79.58 against 239.58. Road:
BFS 0.25 against 3.32 (about 6,980 levels with per-call overhead).

**Memory and structure.** No budget. Algorithms are C functions over a small `LAGraph_Graph`
object with cached properties (degrees, transpose), stable vs experimental directories.
An algorithm is one file; the matrix format is the library's choice, not the
algorithm's.

**Takeaways.**
1. Format switching by density (sparse ↔ bitmap) is one contract with several physical
   strategies, done by the library. Reference for r2/r11.
2. The road-graph lesson: per-iteration fixed cost dominates on high-diameter graphs.
   Our semi-external loop must not pay setup per level (r1).
3. LAGraph is the Graphalytics baseline the earlier review chose (S14); NeuG's table
   (card `neug-2026`) gives its Friendster numbers on a server.

**Safe claims and do-not-claim.** Safe: "SuiteSparse states that float results may change
with the thread count". Do not claim LAGraph is slow in general: it is within 15% of GAP
on PageRank in its own table.

**Citation leads.** Davis TOMS Algorithm 1000 (10.1145/3322125) and 1037
(10.1145/3577195), both in missing.md; graphblas-algorithms (NetworkX backend).

**Decision proposed.** experiment: the LAGraph Graphalytics driver as a baseline (S14,
unchanged).
