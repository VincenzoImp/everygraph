# r2-kernels: synthesis (draft at checkpoint 1)

**Status.** Work in progress. The frontier sheets (`frontier-sheets.md`), the primitive
proposal (`primitives.md`), the verified catalog matrix (`catalogs.md`), the PNG count
(`counts/png-count.md`) and the first cards are in. Reader agents are still reading the
frameworks, connectivity, SSSP, GraphBLAS, triangles and centrality literature; the
portfolio and the answers to QUESTIONS.md come at the next checkpoint.

## Takeaways so far

| # | Takeaway | Evidence | Changes |
|---|---|---|---|
| T1 | A partition-centric PageRank (GPOP/PCPM) adds each destination's contributions in ascending source order. With the lane of each entry stored in the derived layout, it reproduces our pull's bits exactly. It is a physical strategy under the existing contract. | gas.h:384–425 and partition.h:182–199 of GPOP; `pagerank.rs` `pull` | #22 (m1-08), #47; primitives.md § 3 |
| T2 | GPOP as coded needs about 70 GB for SNAP Friendster at 16 threads (12 B per edge of bins + PNG + CSR); a lean form about 36 GB; with source chunking, any budget. | pcp.h:181–199 and counts; arithmetic | the design of the #22 prototype |
| T3 | SNAP Friendster in input order aggregates poorly: 74% of entries remain as (source, part) pairs at 65,536-node parts, 50% at 262,144. Twitter-sym 28%, orkut 23% at 65,536. | `counts/png-count.md` | expected gain on Friendster is closer to propagation blocking's than to PCPM's twitter result |
| T4 | Our BFS with parents is 5.4× GAP on orkut because of a third pass for the deterministic parent; the same parent can be found during the traversal (first frontier neighbour in a sorted bottom-up scan; `fetch_min` in top-down). | R file; `ab-bfs-parents-orkut.txt` (4.3×) | m3-22 (#240) |
| T5 | The only deterministic way found to cut PageRank iterations at damping 0.85 without changing the fixed point is Gauss–Seidel in a fixed order (sequential: about 2× fewer sweeps at α = 0.99 on web graphs; no published number for blocks or for 0.85). Extrapolation, Arnoldi, inner-outer, adaptive and delta methods fail on gain, memory, fixed point or determinism. | gleich-2010-innerouter Tables 6.2–6.3; greif-2011-sor; the convergence cards | a block Gauss–Seidel experiment |
| T6 | No library ships HyperLogLog HyperBall (NetworKit's is ANF); the ten most common families we lack are generators, MST, colouring, matching, biconnectivity, max-flow, topological sort, cliques, diameter and link-prediction scores. | `catalogs.md` | the portfolio (next checkpoint) |

## Extensibility

How the frameworks read in this area make adding an algorithm cheap, with file
references (commits in `search-log.md`). For the r11-architecture area.

| Framework | Unit of an algorithm | Extension points | What a new algorithm costs | What it pays for that |
|---|---|---|---|---|
| **GBBS** (MIT) | one directory per problem and variant, `benchmarks/<Problem>/<Variant>/{X.h, X.cc, BUILD}`: the algorithm is a header template over `Graph`; the `.cc` is a runner that parses options and calls `generate_main(runner, mutates)` (gbbs/benchmark.h:103), which builds one binary for every graph kind (symmetric, asymmetric, compressed, weighted, mmap) | `edgeMap` with a functor of `update`/`updateAtomic`/`cond` (benchmarks/BFS/NonDeterministicBFS/BFS.h: the whole BFS is 40 lines); `vertexSubset(Data)`; `edgeMapData`; `edgeMapCount` (histogram); `buckets`; `filterEdges`/`packEdges`; `intersect`; graph templates in gbbs/graph.h:51–738 | small: BFS 68 + 62 lines; k-core (Julienne) 254 lines | no memory model, no planner, no result format, no API beyond a binary per algorithm; correctness by unit tests per benchmark |
| **Ligra** (MIT) | one file per application, `apps/X.C`, defining `Compute(graph<vertex>&, commandLine)` (apps/BFS.C:41); `ligra.h` supplies `main` | `edgeMap` with the sparse/dense switch at `|U| + Σdeg > m/20` (ligra/ligra.h:236–271); `vertexMap`; codecs swapped by compile flag (ligra/byte.h, byteRLE.h, nibble.h) | smallest of all: one file | the same limits as GBBS; one representation per build |
| **GraphIt** (MIT, inactive since 2021) | an algorithm in the `.gt` language plus a schedule (apps/pagerank.gt; test/input_with_schedules/pagerank_benchmark_cache.gt) | the scheduling language: direction, frontier form, segments (`configApplyNumSSG`), NUMA; lowering passes in src/midend/*.cpp; runtime in src/runtime_lib (segmentgraph.h) | an algorithm is short; a new optimization is a compiler pass | a compiler to maintain; schedules tuned per graph by hand (Table 8 of the paper) |
| **LAGraph** (BSD-2) | one C function per algorithm, `src/algorithm/LAGr_*.c` (stable) or `experimental/algorithm/*.c` (57 files) | the `LAGraph_Graph` object with cached properties (`G->AT`, degrees, symmetry, self-edge count) computed on request by `LAGraph_Cached_*`; Basic methods compute what they need, Advanced methods (`LAGr_*`) refuse with `LAGRAPH_NOT_CACHED` (include/LAGraph.h:185–215, 645–680); `LAGRAPH_TRY`/`GRB_TRY` error macros; maturity tiers by directory | an algorithm is a sequence of GraphBLAS calls; the library does push/pull and sparse/dense | the semiring model does not express union-find, peeling or early exit well; float order not fixed |
| **NetworKit** (MIT) | a class per algorithm deriving from `Algorithm` (`run()`, `hasFinished()`, include/networkit/base/Algorithm.hpp), grouped by module directories (`include/networkit/<module>/`); families share a base (`Centrality`: `scores()`, `ranking()`, include/networkit/centrality/Centrality.hpp:20–98); Python through one Cython file per module (networkit/centrality.pyx:2384 for PageRank) | `Graph` iterators (`forNodes`, `parallelForNodes`, `forNeighborsOf`, …) | low: a class, a Cython wrapper, a test | one in-memory representation; no budget; results as `std::vector<double>` |
| **Icebug** (MIT, NetworKit fork) | as NetworKit | `Graph` is `ReferenceGraph`, a `std::variant` over a mutable adjacency graph, a read-only Arrow CSR (`GraphR`, u64 ids) and induced-subgraph views of both, dispatched by `std::visit` (include/networkit/graph/Graph.hpp:33, ReferenceGraph.hpp:45–269) | as NetworKit; algorithms see one `Graph` type | a closed set of representations; u64 ids in the CSR (8 B per entry) |
| **Everygraph** (for comparison, engine.txt Q8) | a kernel file generic over `S: Source`, then wiring in run.rs `Operation`, planner cost arms, CLI, Python | `Source` (6 impls), drivers, `Buckets`, `Reduce` | kernel 300–600 lines, tests 0.6–0.9× of it, bench +15–25 %, plus 100–200 lines of deferred wiring (#305) | budget, determinism across sources and threads, the planner |

What transfers:
1. **A one-file algorithm needs a framework that owns the loop idioms.** GBBS's BFS is 40
   lines because `edgeMap` owns the frontier, the direction and the parallel loop. Ours
   repeat the frontier loop, the atomic arrays and the error capture in each kernel
   (engine.txt Q2, "duplication across kernels"). The frontier layer of `primitives.md`
   § 2 item 2 is the GBBS answer.
2. **Generated entry points remove wiring.** GBBS's `generate_main` and Ligra's
   `Compute` give every algorithm the same driver for free. Our equivalent is the
   operation registry of engine.txt Q8 (one trait per operation: name, version,
   parameters, memory cost, time constants, run). It removes the per-operation arms in
   run.rs and cost.rs.
3. **Named derived representations with preconditions** (LAGraph cached properties) are
   the clean model for the raw copy, the transpose, the undirected projection and the
   partition-centric layout. Each operation would declare the ones it needs; the planner
   decides whether to build them under the budget.
4. **Maturity tiers by directory** (LAGraph `src/` against `experimental/`) let an
   algorithm land without the full quality gate and be promoted later. Our `lab/` plays
   that role for prototypes only; a tier for product algorithms that are not yet "done"
   (CLAUDE.md § 6 gates) is worth a decision.
5. **A closed set of representations** can be an enum (Icebug's `std::variant`) or
   generics (GBBS templates, our `Source`). Icebug claims its visit dispatch costs
   nothing in the inner loop because each arm is compiled separately (Graph.hpp comment);
   that is the same trade as our monomorphization, with a smaller public surface. It is
   relevant to the open decision to seal the `Source` trait (engine.txt Q9).
