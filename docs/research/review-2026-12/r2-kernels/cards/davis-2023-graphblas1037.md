---
id: davis-2023-graphblas1037
title: Algorithm 1037: SuiteSparse:GraphBLAS: Parallel Graph Algorithms in the Language of Sparse Linear Algebra
authors: Timothy A. Davis
year: 2023
venue: ACM TOMS 49(3)
doi: 10.1145/3577195
record: crossref:10.1145/3577195
fulltext: author preprint in the official repository: https://raw.githubusercontent.com/DrTimothyAldenDavis/GraphBLAS/6354c96afd60aea20aa2d803f5ba0673079180fb/Doc/papers/toms_parallel_grb2.pdf
local: /home/tux/graphlab/papers/r2-kernels/2023-davis-graphblas1037.pdf sha256:3b03d613241fb8e5f42fe9d7c4d4db0fe7ed77ccb73050d6a443e425403240b3
code: https://github.com/DrTimothyAldenDavis/GraphBLAS @ 6354c96 (Apache-2.0); LAGraph @ 7543de1 (BSD-2)
read: partial
read_parts: [abstract, §1, §4.1, §4.2, §4.4, §9, §10 with Tables 5–6, §12; User Guide GrB_jit.tex first 80 lines; LAGraph LG_BreadthFirstSearch_SSGrB_template.c] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, szarnyas-2021-lagraph]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** A meta-algorithm maps every mxm/mxv/vxm to saxpy (push), dot (pull), scaling or transpose, with cost estimates; masked dot computes only entries in the mask; complemented masks exclude visited vertices; the "any" monoid returns any operand (benign race); terminal monoids stop early. LAGraph BFS: α = 8, β1 = 8, β2 = 512; parents by ANY_SECONDI: "Running the method twice can give a different, yet valid, BFS tree. If a deterministic result is desired, the min or max monoids can be used instead." The JIT (v8.0) came later and mainly targets user-defined types.

**Results, with their conditions.** Table 6, 1 × Xeon E5-2698 v4, 20 cores / 40 threads, GraphBLAS 7.1.2 + LAGraph 0.9.29 vs GAP, seconds GAP vs SuiteSparse: Twitter BFS 0.22 vs 0.40, PR 15.16 vs 17.07, CC 0.23 vs 1.43, SSSP 2.02 vs 7.50, TC 79.6 vs 225; Road BFS 0.25 vs 3.15, SSSP 0.21 vs 30.80. BC faster than GAP on Kron, Urand, Twitter. Davis attributes the BFS gap to no fusion of mxv + assign and to 64-bit indices.

**Limits.** One older machine; LAGraph was a draft then.

**Takeaways for Everygraph.** Not a speed frontier for any of our kernels. It states our design point exactly: a deterministic BFS parent is the min monoid (the smallest parent); "any" is the free nondeterministic choice. Usable as a correctness oracle (Apache-2.0).

**Safe claims and do-not-claim.** Safe: "SuiteSparse:GraphBLAS was 1.1–147× slower than GAP across the GAP kernels except BC (TOMS 2023, Table 6, 20 cores)." Do not claim the JIT changes this (not measured here).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** no change; stays rejected as an engine; cite the any-vs-min text in the D14 rationale.
