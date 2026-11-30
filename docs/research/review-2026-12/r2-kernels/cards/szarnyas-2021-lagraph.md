---
id: szarnyas-2021-lagraph
title: LAGraph: Linear Algebra, Network Analysis Libraries, and the Study of Graph Algorithms
authors: Gábor Szárnyas, David A. Bader, Timothy A. Davis, James Kitchen, Timothy G. Mattson, Scott McMillan, Erik Welch
year: 2021
venue: GrAPL @ IPDPSW 2021
doi: 10.1109/IPDPSW52791.2021.00046
arxiv: 2104.01661
record: crossref:10.1109/IPDPSW52791.2021.00046
local: /home/tux/graphlab/papers/kernels/2021-szarnyas-lagraph.pdf sha256:d61efa1f96b928fae8c419debdbaf3725118ed58e8968c4c1276fe79f14e5c87
code: https://github.com/GraphBLAS/LAGraph @ 7543de1f310371c540c23ff5da82705aa4e94ea0 (BSD-2-Clause)
read: full
read_parts: [§I–VII, Algs. 1–7, Tables I–IV; LG_BreadthFirstSearch_SSGrB_template.c:36–248, LAGr_PageRank.c:40–161, LAGr_SingleSourceShortestPath.c:1–60, include/LAGraph.h:645–751] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [yang-2018-graphblas-pushpull]
cited_by: [davis-2023-graphblas1037]
---
**Problem and contract.** A library of algorithms over SuiteSparse:GraphBLAS with a non-opaque Graph object and cached properties (AT, degrees, symmetric structure, self-edge count, emin/emax with VALUE/BOUND/UNKNOWN states, LAGraph.h:690–731); Advanced methods fail if a property is missing.

**How it works.** BFS: masked vxm/mxv over ANY_SECONDI; push/pull with α = 8, β1 = 8, β2 = 512. PageRank: FP32 with a PLUS monoid, sinks handled. SSSP: Δ-stepping with a user Δ and G->emin; "The parent vector is not computed".

**Results, with their conditions.** 20-core E5-2698 v4 (Table III, Feb 2021), GAP vs SuiteSparse: BFS Twitter 0.22 vs 0.33, Road 0.25 vs 3.32; SSSP Twitter 2.02 vs 8.54, Road 0.21 vs 46.79; PR Twitter 15.16 vs 17.21. Roads suffer per-call overhead over about 6,980 iterations.

**Limits.** 2021 numbers (see davis-2023-graphblas1037).

**Takeaways for Everygraph.** Cannot express without extra passes: deterministic parents (needs MIN_SECONDI or a min pass), bit-stable PageRank across thread counts (fixed lanes are outside the model), SSSP parents. Worth taking: the cached-property discipline, including emin/emax states usable to pick Δ (primitives.md § 1).

**Safe claims and do-not-claim.** Safe: "LAGraph BFS returns any valid parent; its PageRank is FP32 with unspecified reduction order." Do not call GraphBLAS slow on 2021 numbers alone.

**Citation leads.** Sridhar et al., Δ-stepping in GraphBLAS (arXiv 1911.06895); FastSV.

**Decision proposed.** adopt the cached-property idea; reject GraphBLAS as a substrate for deterministic outputs.
