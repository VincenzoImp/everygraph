# r2-kernels: synthesis

Area r2-kernels of the review of 2026-12: in-memory kernels, primitives, frameworks and
the algorithm catalog. A proposal, not a decision (PROTOCOL.md). Files of the area:
`frontier-sheets.md` (one sheet per kernel), `primitives.md` (primitive set, one contract
with several strategies, smooth use of the budget), `portfolio.md` (ranked algorithms),
`catalogs.md` (twelve catalogs checked), `counts/` (two load-independent counts),
`cards/` (one per source), `queue.md`, `search-log.md`, `missing.md`, `references.bib`.

## 1. What is covered

- **Cards: 99** (read depth: 55 full, 32 partial, 9 abstract, 2 secondary, 1 code); see `cards/` and
  the queue's `accepted` rows. Read depth is in each card; most full reads were done by
  reader agents and their decision-relevant numbers were re-checked by the area author
  where a card says so (GPOP, PCPM, propagation blocking, GraphIt, GAP's BFS code,
  Gleich's Gauss–Seidel tables, CoroGraph's Table 5, Toggle Tree's Table 4).
- **Code read:** GPOP, PCPM, GraphIt, GAP, GBBS, Ligra, LAGraph, NetworKit, Icebug,
  PASGAL, Parallel-KCore, Parallel-SSSP, Wasp, Grazelle, GraphGrind, Gemini, CoroGraph,
  GoGraph, PRPACK, rpb (commits and licences in the cards and `search-log.md`).
- **Measured here (counts, load-independent):** `counts/png-count.md` (how well
  partition-centric PageRank aggregates on our graphs) and `counts/gs-count.md` (how
  much a deterministic block Gauss–Seidel could use fresh values).
- **Not covered:** the 2-hop citation graph (OpenAlex's anonymous budget ran out on this
  host; `citegraph/seeds.txt` is ready to re-run); DBLP venue sweeps (anti-bot page);
  ACM-only and paywalled sources (`missing.md`); any run of other projects' code (needs
  the coordinator's approval, § 5).

## 2. Answers to the area's questions

**How far is each kernel from the best implementation, and why?** (`frontier-sheets.md`;
same machine, official file `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`,
orkut, 16 threads)

| Kernel | Ours vs best on this machine | Main cause found | Frontier moved since the earlier review? |
|---|---|---|---|
| PageRank, state in L3 | 1.11× GAP (0.505 vs 0.456 s, f64, 20 it.) | small; per-node work | no |
| PageRank, state ≫ L3 | unknown here; GraphIt 1.63 s/it f64 and GPOP 8.61 s/10 it on 2-socket machines vs our 3.47 s/it f32 (scale checks only) | about one cache line per entry in pull (Beamer: 0.91 lines/edge) | no; iHTL and Rebo are hybrids of the same idea |
| BFS with parents | 5.4× GAP (0.0836 vs 0.0156 s) | a third pass for the parent; GAP's bottom-up already yields our deterministic parent | yes for distances only (Toggle Tree, road graphs); not for parents |
| SSSP | 1.25× GAP f64 (0.232 vs 0.185 s) | extra passes per step (earlier review G2); Δ choice fragile on natural weights | no on social graphs (Wasp ≈ GAP near 16 threads); Mind the Gap changes how to benchmark |
| WCC | 1.43× GAP Afforest, level with ConnectIt | finish phase (to measure) | no |
| SCC | unknown (no reference run); 1.09× faster than one-thread Tarjan on roadnet-ca | probably round count on high diameter (VGC) | no |
| k-core | 1.26× Parallel-KCore (0.572 vs 0.455 s) | not sampling or VGC (Liu Table 3); set and bucket structures | **yes**: Toggle Tree, about 2× over Liu's code (preprint) |
| Triangles | not built; GAP 3.03 s, GBBS 3.44 s | – | no on CPU (LOTUS helps skewed graphs only; no code) |

**Which primitives should the engine share?** One per-node state type (it also removes
cliff C1); a frontier layer above the drivers with value-carrying subsets and a direction
switch for unique-answer kernels; public edge-balanced hub splitting; a group-by-target
with a data-defined order (semisort/histogram); sorted-list intersection; bodies that
return a result (`primitives.md` § 2). Not a GraphBLAS layer: it cannot express our
deterministic parents or fixed-lane sums without extra passes (szarnyas-2021-lagraph,
davis-2023-graphblas1037).

**Should one contract have several physical strategies?** Yes, but create the slot only
with the first real second strategy. The strongest candidate is a partition-centric
PageRank that reproduces the pull's bits through lane bits stored in a derived layout
(lakhotia-2020-gpop, verified in GPOP's gather order and in our `pull`). Others with the
same answer: one-pass streamed WCC (Afforest Theorem 1), the h-index k-core for the
streamed regime (wen-2016-semicore, montresor-2013-distkcore), VGC BFS for high
diameter, Bellman–Ford rounds for streamed SSSP (`primitives.md` § 3).

**How much does adding an algorithm cost?** Today: a kernel of 300–600 lines plus tests
of 0.6–0.9× and 100–200 lines of deferred wiring (engine.txt Q8). The frameworks that
make it cheaper own the loop idioms and generate entry points (GBBS BFS: 68 + 62 lines;
Ligra: one file); see § 6 Extensibility.

**Which algorithms are worth adding, and in what order?** `portfolio.md`: expose what
exists; triangles and LCC; label propagation (CDLP); graph profile; point-to-point
paths; biconnectivity and bridges (FAST-BCC); exact diameter; partition comparison;
HyperBall (no catalog ships HyperLogLog HyperBall: `catalogs.md`); MST; generators.

## 3. Takeaways that matter for decisions

| # | Takeaway | Evidence (primary) | Where it goes |
|---|---|---|---|
| T1 | A partition-centric PageRank gathers each destination in ascending source order; with each entry's lane (position mod 4, tail to lane 0) in the derived layout it reproduces our pull's bits. A physical strategy under the existing contract. | GPOP gas.h:384–425, partition.h:182–199 (read); `pagerank.rs` `pull` | #22 (m1-08), #47; P1 |
| T2 | GPOP as coded needs about 70 GB for SNAP Friendster at 16 threads (more than this machine); a lean form about 36 GB; with source chunking any budget, without changing the bits. | GPOP pcp.h:181–199; `counts/png-count.md`; arithmetic | design of P1 |
| T3 | SNAP Friendster aggregates poorly in input order (74% of entries remain as pairs at 65,536-node parts, 50% at 262,144): the expected gain is nearer propagation blocking's (1.75× on a 2 × 8 Ivy Bridge) than PCPM's twitter result (4.1× over its own pull). | `counts/png-count.md`; beamer-2017-propagation Table III; lakhotia-2018-pcpm Table 5 | P1 expectations |
| T4 | The only third-party GPOP number on Friendster's 3.61 B edges: 8.61 s at 16 threads (2-socket Gold 6230R; about 10 iterations, inferred). Ours: 34.67 s for 10 f32 iterations. The 2-socket machine has about 6× our memory channels (inference from the processor model): a scale check, not a ratio. | zhi-2024-corograph Table 5 (re-checked); X file | P0 first |
| T5 | Our BFS gap (5.4× GAP) is not the price of determinism: GAP's bottom-up step yields the smallest parent at d−1 with sorted lists; only top-down races. Finding parents during the traversal (fetch_min top-down) keeps the answer and drops the third pass. | gapbs bfs.cc:46–89 (re-checked); `ab-bfs-parents-orkut.txt` (4.3×); blelloch-2012-internaldet (det. BFS 1.07–1.17×) | m3-22 (#240); P2 |
| T6 | k-core: Liu's techniques change orkut by ≤ 10%; Toggle Tree (hierarchical bitmaps, about 1 bit per node per set) gives about 2× over Liu's code with the same algorithm; Liu's hash bags cost ≥ 120 B per node. | liu-2025-kcore Table 3; jiang-2026-toggletree Table 4 (re-checked: orkut 0.265 vs 0.435 s) | m3-07, m3-22; P6 |
| T7 | A streamed k-core with the same unique answer exists: the h-index iteration, 8 B per node, 62–63 passes on Twitter. | wen-2016-semicore; khaouid-2015-kcore-pc; montresor-2013-distkcore | m3-03 (#46); P8 |
| T8 | WCC labels as the minimum id are canonical for any schedule, chunking or streaming order, and one streamed pass of union-find is valid; streamed WCC today reads twice. | sutton-2018-afforest Theorem 1 and invariant; engine.txt Q1 | m3-05, m3-03 |
| T9 | SSSP: Wasp gains little over GAP on social graphs near 16 threads; Δ choice is the fragile part (badly tuned Δ costs 2.7–4.9× under natural weights); a data-only default Δ = median(sampled w)/average degree exists. Benchmarks must include natural weights. | dantonio-2025-wasp; dantonio-2026-mind-the-gap Fig. 5; dantonio-2025-adamw | m3-06, m3-12, m8-11; P7 |
| T10 | Cutting PageRank iterations deterministically at damping 0.85: only fixed-order Gauss–Seidel keeps the fixed point (about 2× fewer sweeps sequentially, measured at α = 0.99). A block form keeps almost none of it on social graphs in input order (0.35% of entries on Friendster at 65,536-node blocks) but nearly all on road graphs. | gleich-2010-innerouter Tables 6.2–6.3 (re-checked); `counts/gs-count.md` | defer; only with a locality order or for road graphs |
| T11 | Determinism is cheap where it is structural (min-root 0; deterministic BFS 1.07–1.17×; write-min 1.2–2×) and expensive only as a generic runtime (2.4–4.2×). | blelloch-2012-internaldet; shun-2013-priorityupdate; nguyen-2014-detgalois | the D14 ADR rationale |
| T12 | The Galois "1.6× over GBBS, 1.9× over GAP" was on Optane memory mode at 96 threads, not DRAM. | gill-2020-optane Fig. 9 | correct sota-kernels § 2 when cited |
| T13 | No library ships HyperLogLog HyperBall; the ten most common families we lack are generators, MST, colouring, matching, biconnectivity, max-flow, topological sort, cliques, diameter and link-prediction scores. | `catalogs.md` | portfolio |
| T15 | #51 is well founded: forward + merge is the published in-RAM design (merge beats hash 1.3–2.5×), and MGT's external algorithm maps onto the same kernel as chunked passes (Θ(m/M) passes; 4–5 for Friendster at 2 GB, arithmetic). #51's acceptance counts are verified (lj 177,820,130; orkut 627,584,181; Friendster 4,173,724,142). | shun-2015-triangles Tables II–III; hu-2013-mgt; koohi-2022-lotus Table 4 | m3-08 (#51) |
| T16 | Centrality (#52): the public KADABRA, SILVAN and NetworKit samplers pick predecessors with a constant weight instead of the predecessor's path count (read in code, not run), so none can serve as an oracle; KADABRA's "100×" holds on small graphs (sample-count gain 1.79–2.05×); SILVAN's dense sums are about 200 B per node; HyperBall's venue is ICDMW 2013. A whole-graph PLL is infeasible at our scale. | kadabra-orig Sp_sampler.cpp:182 (re-checked); borassi-2016-kadabra; pellegrina-2021-silvan; akiba-2013-pll | m3-09 (#52), m7-07 (#96) corrections |
| T14 | Safe Rust costs about 1.44× at 24 threads in a faithful PBBS port; relaxed atomics are almost free, SeqCst and checks are not. | abdi-2024-fearless-rust | an ADR on memory ordering and unsafe modules |

## 4. The owner's emphasis: smooth use of the budget

`primitives.md` § 4. In this area: the partition-centric PageRank's value bins can be
produced and consumed in fixed source chunks whose number is a free function of the
budget, without changing the bits (T1–T2); the derived layout is read once per iteration
in a fixed order, so any fraction of it can stay resident and the rest stream; GPOP's
per-part cost model (bytes counted per mode) is a template for choosing that fraction.
MS-BFS's word width (3ω bits per node) and HyperBall's register count are budget knobs of
the same kind (then-2014-msbfs). None is measured here.

## 5. Experiments proposed

Costs are estimates. "Approval" means it loads the machine beyond a few minutes of one
core and needs the coordinator's approval first (brief).

| # | Experiment | Answers | Cost | Approval |
|---|---|---|---|---|
| P0 | DRAM bytes and bandwidth of the product pull on Friendster at 16 threads, against a STREAM-like roofline. Uncore UMC counters need `perf_event_paranoid` ≤ 0 (owner, sudo); core PMU DRAM-fill events work without it. | is our pull bandwidth- or latency-bound; ceiling for P1 | 30 min, 20 GB limit | yes (loads the machine) |
| P1 | Lab PageRank prototype, arms: product pull, propagation blocking with source chunks, partition-centric with lane bits (2^16 and 2^18 parts), hub-only flipped blocks (iHTL); Friendster, twitter-sym, orkut as control; f32 and f64; 16 threads; interleaved; bits compared with the pull. Abandon if < 1.3× at the better width. | #22 | about 1,000–1,500 lab lines, 1–2 agent days; runs about 1 h at a 40 GB limit | yes |
| P2 | BFS with parents found during the traversal (bottom-up as GAP, fetch_min top-down, −degree encoding), lab copy, orkut and roadnet-ca, interleaved A/B, parents bit-identical. | T5 | hours | no (small graphs) |
| P3 | Software prefetch of the contribution a fixed distance ahead in the decoded in-list (16/32/64), Friendster, 16 threads; kill under 5%. | cheap PageRank gain | hours | yes (Friendster) |
| P4 | Huge pages: THP always vs madvise on CSR and state arrays, orkut and twitter-sym BFS and PageRank. | gill-2020-optane's TLB result on our machine | under an hour | no |
| P5 | Same-machine references in the next official window: Parallel-KCore and Toggle Tree k-core, PASGAL and GBBS SCC, Wasp (int32/float32), ConnectIt and GAP on twitter-sym and Friendster. | the unknown rows of § 2 | builds of 4–5 C++ repos (minutes each, sequential), window about 2–3 h | yes |
| P6 | Hierarchical-bitmap active set and frontier in a lab copy of `kcore.rs`; orkut and twitter-sym; target below Parallel-KCore's 0.455 s on orkut. | T6 | 1 agent day | no |
| P7 | SSSP: Δ = median(sampled w)/average degree; natural weights (an OSM extract) vs uniform; leaf pruning and pull-before-push for degree ≤ 8; count rounds and relaxations (load-independent). | T9 | 1 agent day plus a dataset download | no |
| P8 | Streamed k-core (SemiCore*): pass counts, Jacobi vs fixed blocks, orkut and twitter-sym; core numbers identical to peeling. | T7, m3-03 | 1 agent day; counts only | no |

Dropped by this review's counts: a deterministic block Gauss–Seidel PageRank on social
graphs in input order (`counts/gs-count.md`).

## 6. Extensibility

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

## 7. QUESTIONS.md items that apply here

- *Competitive with the best specialized implementation?* Level on PageRank in cache and
  on WCC; behind on BFS with parents (5.4×, a fixable cause), k-core (1.26×; the frontier
  moved), SSSP (1.25×); unknown on large-graph PageRank and SCC. Ahead on memory (anon
  peaks lower than every C++ reference on orkut except GBBS's, exploratory) and alone in
  determinism across sources and budgets.
- *Does it avoid useless work?* Sampling in WCC (as ConnectIt) and k-core (as Liu) yes;
  streamed WCC reads twice where once suffices (T8); BFS reads every reached list a third
  time (T5); PageRank has no deterministic way to skip converged work at 0.85 (T10).
- *One engine or several? Cost of one contract with several strategies?* One engine;
  strategy slots per contract only when a second strategy exists; its correctness test is
  free if the determinism grid runs every strategy (`primitives.md` § 3).
- *Which shared primitives?* § 2.
- *What blocks the fully external regime per kernel?* PageRank: random reads of
  contributions, which the partition-centric layout removes (T1); k-core: the h-index
  iteration streams (T7); WCC: one pass with O(n) parents, or label propagation for
  O(diameter) passes; BFS and SSSP: random frontier updates (engine.txt Q2); SCC:
  research.
- *Derived representations?* The partition-centric layout is the first derived
  representation whose break-even is a measurable number of PageRank iterations
  (PCPM's preprocessing was 1.5 iterations on twitter); LAGraph's cached properties are
  the model for naming them.
- *Determinism at least cost?* T11.
- *The catalog against the others?* `catalogs.md`, `portfolio.md`.
- *Capability sheet per algorithm, readable by the planner?* The frontier sheets carry
  the fields (memory, regimes, determinism); a machine-readable form belongs to the
  operation registry (r11).
- Not answered here: memory arbitration (r1, r11), external representations (r5), scan
  sharing (r1, r11), the plan and releases (the coordinator).

## 8. Coverage against PROTOCOL.md

1. Gaps named by the earlier reviews: GPOP (now full + code), CoroGraph, the IPDPS'24
   bottleneck paper (abstract + slides; full text behind an anti-bot wall), Wasp (full),
   SuiteSparse 1037 (repository preprint), PKC and ParK (secondary; full texts behind
   walls), Gill (partial, decision part read), FAST-BCC (full), Liu batched (partial,
   out of scope), PKT (secondary), Fearless Rust (full). Remaining: `missing.md`.
2. Two search passes with different query families: done by six readers (frameworks,
   connectivity, SSSP, locality, convergence, gaps, triangles/centrality), each with a
   forward and backward hop from its seeds and one negative-results query. The 2-hop
   citation graph tool could not run (OpenAlex budget). **Saturation is not declared:**
   the frontier left `pending` in `queue.md` is the unexpanded part.
3. Second reader: decision-relevant numbers re-checked by the area author as listed in
   § 1; the coordinator's or the coherence pass's check is still needed.
4. QUESTIONS.md: § 7.

Anti-echo-chamber checks: seeds span seminal (Ligra, Δ-stepping, Brandes), project
(GPOP, PCPM) and recent work (Toggle Tree, Mind the Gap); adjacent communities queried
(numerical linear algebra for PageRank, relaxed priority queues, hardware architecture);
negative results queried (reproductions found: PD3, puzzlef skip-converged, Loukil 2025
closed); one group dominates the shared-memory kernel frontier (UCR/CMU/MIT: GBBS, PASGAL,
Liu, Toggle Tree, BGSS, FAST-BCC) — stated as a risk: their baselines are often their own
codes, which is why P5 runs them on our machine.

## 9. Open doubts

- The machine of GPOP's Table 3 (journal version missing).
- Whether our Friendster pull is bandwidth- or latency-bound (P0 decides; it decides
  whether P3 is worth anything).
- The iteration count behind CoroGraph's GPOP number (inferred as 10).
- Toggle Tree is a five-day-old preprint by the authors of its baselines.
- k-core on orkut differs between two official files of the same revision (0.572 s
  median-of-5 pinned vs 0.397 s best-of-5): the statistic matters for this kernel.
