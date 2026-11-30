---
id: dhulipala-2018-gbbs
title: Theoretically Efficient Parallel Graph Algorithms Can Be Fast and Scalable
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2018 (SPAA); 2021 (TOPC 8(1))
venue: SPAA 2018; ACM TOPC 2021
doi: 10.1145/3210377.3210414; 10.1145/3434393
arxiv: 1805.05208
record: openalex:W2802440256 (SPAA); openalex:W3161374268 (TOPC)
fulltext: https://arxiv.org/abs/1805.05208v4
local: /home/tux/graphlab/papers/kernels/2018-dhulipala-gbbs.pdf sha256:5c3d105f85bf8ce9d1b574455aa7034b7636aa8cfe542610a3fc35e7fe7cb8ea
code: https://github.com/ParAlg/gbbs @ dbd1dcad582c0a316c5ba0d5524319d596dd82da (MIT)
read: full
read_parts: [§1–8, App. A, Alg. 1–18, Tables 1–12; benchmarks/BFS/NonDeterministicBFS/BFS.h:30–68, gbbs/edge_map_data.h:45–81,137–173, flags.h:8–19, macros.h:44–74, bucket.h:25–110, benchmark.h:100–135] (delegated to the frameworks reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2013-ligra, shun-2015-ligraplus, dhulipala-2017-julienne, beamer-2015-gap]
cited_by: [dong-2024-pasgal, wheatman-2024-byo, wen-2025-practicalbfs, wang-2024-clusterbfs, dong-2023-semisort]
---
**Problem and contract.** 20 problems with PBBS-style specifications and proven work and depth bounds (Table 1), built on Ligra's edgeMap/vertexSubset and Julienne's buckets.

**How it works.** New primitives (§6): a work-efficient histogram (sampled heavy keys, then blocked buckets) that replaces fetch-and-add in k-core and densest subgraph (1.1–3.1×, 3.5× on ClueWeb k-core, Table 5); edgeMapBlocked, which packs only live neighbours per block (wBFS 1.7× on ClueWeb); hash-table multi-reachability for SCC; parallel byte-coded map, reduce, filter, pack and intersect. Code: one directory per problem and variant (`benchmarks/BFS/NonDeterministicBFS/{BFS.h,BFS.cc}`, 68 + 62 lines); `generate_main` builds one binary for every graph kind; edgeMap goes dense when |U| + Σdeg > m/20 (edge_map_data.h:141,173).

**Results, with their conditions.** 4 × 18-core E7-8867 v4, 144 hyper-threads, 1 TB, `numactl -i all`. com-Orkut (3.07 M nodes, 234 M adjacencies), Table 3: BFS 0.012 s, wBFS 0.095, connectivity 0.031, k-core 1.33, triangles 1.19, one PageRank iteration 0.018. Hyperlink2012-Sym (3.56 B nodes, 225.8 B adjacencies, about 1.5 B per edge compressed), Table 4: BFS 8.44 s, CC 25 s, k-core 184 s, triangles 1168 s. Table 8: orkut has 627,584,181 triangles, kmax 253, 5,667 peeling rounds.

**Limits.** BFS is nondeterministic. No memory model or budget. The PageRank benchmark is ambiguous (one iteration in §4.5, PageRank-Delta in §7.6). "Edges" in Table 2 are adjacency counts.

**Takeaways for Everygraph.** Determinism by code: sparse rounds race on CAS; dense rounds take the first frontier in-neighbour (`decodeBreakEarly`), our rule with sorted lists; `dense_parallel` splits hub lists and is nondeterministic. Memory: 16 B per node (`vertex_data`), 4 B per adjacency (×2 for asymmetric). The histogram is the candidate group-by primitive (primitives.md § 2 item 4), deterministic only with an n-defined split. edgeMapBlocked is a cheap win for sparse pushes whose output is much smaller than Σdeg; test: count Σdeg against live outputs in our SSSP push on orkut (> 5× → prototype). Tables 7–12 give reference values for tests (orkut triangles).

**Safe claims and do-not-claim.** Safe: "GBBS solves 20 problems with work–depth bounds and processed Hyperlink2012 at about 1.5 B per edge on one 72-core machine." Do not claim GBBS's PageRank is 20 Jacobi iterations, or any ratio against our 16-core numbers.

**Citation leads.** Shun et al. SPAA'14 (linear-work connectivity); Blelloch et al. SCC SPAA'16; GBBS GRADES-NDA'20 (10.1145/3398682.3399168); BYO.

**Decision proposed.** monitor (the reference framework); experiment: blocked sparse push for SSSP; histogram for k-core only with an n-defined split.
