# r2-kernels: the primitive set, and one contract with several strategies

A proposal built on the engine audit (`$EVERYGRAPH_LIBRARY/review-2026-12/engine.txt`,
Q2–Q4 and Q8) and on the code of GBBS, Ligra, GraphIt, LAGraph, NetworKit and Icebug
(commits in `search-log.md`). It is input to the architecture review (r11), not a
decision. "Inference" marks reasoning that no measurement backs.

## 1. What the engine has, against the reference frameworks

| Primitive | Everygraph (engine.txt Q3) | GBBS / Ligra | Others |
|---|---|---|---|
| Representation behind one interface | `Source` trait, 6 implementations, every kernel generic over it | `Graph` templates over vertex types (uncompressed, byte, byte-RLE compressed, weighted) and `symmetric_graph`/`asymmetric_graph` (gbbs/graph.h:51–738); Ligra+ codecs behind the same edgeMap (ligra/ligra/byte*.h) | Icebug: `Graph = ReferenceGraph`, a `std::variant` over `GraphW*`, `GraphR*` (Arrow CSR, u64) and two induced-subgraph views, dispatched with `std::visit` (icebug include/networkit/graph/Graph.hpp:33, ReferenceGraph.hpp:45–269) |
| Edge map with a frontier | drivers `scan`, `frontier`, `push_with` (crate-private), `scan_until`; the push/pull choice is inside each kernel | `edgeMap(G, U, F, threshold, flags)`: sparse or dense by `|U| + Σdeg > m/20` (ligra/ligra/ligra.h:236–271); functor with `update`, `updateAtomic`, `cond` (gbbs/benchmarks/BFS/NonDeterministicBFS/BFS.h) | GraphIt: the same choice as a schedule, compiled (src/midend/*.cpp) |
| Vertex subset | `NodeSet` (2-level bitset, automatic sparse/dense listing), `NodeList` | `vertexSubset`, `vertexSubsetData<T>` with values (gbbs/gbbs/vertex_subset.h) | – |
| Value-carrying frontier | none (each kernel keeps its own arrays) | `edgeMapData` (gbbs/gbbs/edge_map_data.h) | – |
| Group by target, histogram | none in edge_map; Leiden has its own accumulator (community table.rs) | `edgeMapCount`/histogram (gbbs/gbbs/edge_map_reduce.h:100–201) | GraphBLAS: masks and accumulators on mxv |
| Buckets | `Buckets` (buckets.rs, Liu-style hierarchical) | Julienne buckets (gbbs/gbbs/bucket.h:58–459) | GraphIt ordered: bucket fusion |
| Union-find | `NodeCells` + `components::unite` (crate-private; a copy in community) | ConnectIt's family in the GBBS tree | – |
| Intersection | none | gbbs/gbbs/intersect.h | – |
| Filter / pack of edges | none | `filterEdges`, `packEdges` (gbbs/gbbs/graph_mutation.h) | – |
| Deterministic reduction | `Reduce` over fixed blocks, `ExactSum` | none promised | – |
| Counter-based RNG | core/src/rng.rs | none promised | – |
| Per-node state type | five containers: SegVec, `Vec<Atomic>`+Reservation (4 copies), NodeCells, SCC `Pieces`, community `Column` | `parlay::sequence` | NetworKit `std::vector`, Icebug the same |
| Memory budget | everywhere (Budget, Reservation) | none | none |
| Derived representations, named and cached | the raw copy (Tier), views | none | **LAGraph** cached properties on the graph object: `G->AT`, `out_degree`, `in_degree`, `is_symmetric_structure`, `nself_edges`, computed on request (`LAGraph_Cached_*`), with the error `LAGRAPH_NOT_CACHED` when an advanced method needs one (LAGraph/include/LAGraph.h:185–215, 645–680) |

Two observations from the code reading:
- No framework read here has a memory budget or a result that is the same across
  representations. Those remain ours alone (as sota-kernels § 5 found).
- LAGraph's "cached properties" are the cleanest model found for our derived
  representations (raw copy, transpose, undirected projection, the partition-centric
  layout of §3 below): named, optional, computed on request, and listed by each method
  as preconditions. Its Basic/Advanced split (`LAGraph_*` computes what it needs,
  `LAGr_*` refuses with `LAGRAPH_NOT_CACHED`) maps onto our planner (computes and
  budgets) against a library call (refuses).

## 2. The proposed primitive set

Ordered by how many planned kernels each unblocks. Costs are estimates.

1. **One per-node state type.** Segmented (no 1 GiB single-segment rule), branded,
   reserved, in a plain and an atomic form. It replaces the five containers.
   - Unblocks: cliff C1 (no operation runs above 134,217,728 nodes, engine.txt Q7), #169,
     every new kernel.
   - Risk: the inner loops index a slice today; a segmented index must stay as cheap.
     GBBS and NetworKit use one flat array; a 2-level index with 1 GiB segments costs a
     shift and a mask per access (inference: measure on PageRank pull).
2. **A frontier layer above the drivers**: a vertex subset with values, a `for each
   round` combinator (the `list_into; clear` idiom of BFS, SCC, SSSP and k-core),
   filter/pack, and a direction switch for kernels whose answer is unique.
   - GBBS's `edgeMap` holds exactly this; Ligra's threshold `m/20` "worked well across
     all applications" (sota-kernels row 1).
   - D14 holds for BFS, WCC, k-core, SCC and SSSP distances, which have unique answers.
     It does not hold for float kernels, which keep one direction per contract
     (engine.txt Q4).
3. **Edge-balanced work and hub splitting made public** (`push_with` is crate-private
   today; community and query cannot use it). Cut points from a degree prefix sum keep
   D14 (S3 of sota-review-2026-11).
4. **Group by target with a data-defined order** (GBBS histogram / semisort). Unblocks
   label propagation (#65), aggregation in community, triangle census, degree
   distributions. Leiden's per-worker budgeted accumulator (table.rs) is the seed.
5. **Sorted-list intersection** (merge, with galloping for skewed pairs). Unblocks
   triangles and LCC (#51, a Graphalytics kernel), k-truss, Jaccard and Adamic–Adar.
6. **Bodies that return a result** (`ControlFlow<Error>`), which removes the
   `Mutex<Option<Error>>` copies in SSSP and k-core.

What not to add (agreeing with engine.txt Q8): a GraphBLAS semiring layer (it covers
neither union-find, peeling nor Leiden, and its float order is not fixed), and a generic
push/pull for float kernels.

## 3. One contract, several physical strategies

The engine already separates semantics from physical strategy for representation and
residence (one kernel body, every source, the same bits). It does not for algorithmic
strategy (engine.txt Q4). The literature read in this area gives the first strategies
that are worth a slot, because each has the same answer under the same contract:

| Operation | Strategy A (today) | Strategy B | Same bits? | When B wins | Evidence |
|---|---|---|---|---|---|
| PageRank | pull over in-lists, 4 lanes | partition-centric (GPOP/PCPM) or segmented pull (GraphIt) with lane bits in the derived layout | yes, if each entry carries its lane (position mod 4 in the in-list, tail to lane 0) | state ≫ L3 (Friendster-class) | cards lakhotia-2020-gpop, lakhotia-2018-pcpm, zhang-2018-graphit; `pagerank.rs` `pull` |
| WCC | k-out sampling + union-find | one streamed pass of union-find without sampling; label propagation for the fully external regime | yes (labels = smallest node) | streamed: one pass instead of two (engine.txt Q1: `sample: true` is always passed) | engine.txt Q1; FINDINGS rows cc-one-pass |
| k-core | peeling with buckets | h-index iteration (Montresor; Khaouid) with sequential scans | yes (core numbers unique) | streamed and fully external | engine.txt Q2 |
| BFS | direction-optimizing, level-synchronous | VGC local search (PASGAL) for high diameter | distances yes; parents yes with the post-pass rule | road and mesh graphs | PASGAL Table 5 (sota-review-2026-11) |
| SSSP | Δ*-stepping | Bellman-Ford rounds of sequential scans | yes (unique fixpoint) | streamed, few rounds | engine.txt Q4 |

What the slot costs (estimate from engine.txt Q8: a kernel is 300–600 source lines plus
tests 0.6–0.9× of it):
- a strategy is one kernel file plus a cost entry (memory, passes, time per entry);
- its correctness test is free if the determinism grid
  (`crates/everygraph-determinism`) runs every registered strategy and compares bits
  with strategy A, as it already does across sources;
- the planner needs per-strategy cost arms, which do not exist (cost.rs is per
  operation). An operation registry (engine.txt Q8, investment 1) is the place.

Recommendation: create the slot only with the first real second strategy, and make that
strategy the partition-centric PageRank if the #22 experiment passes (it is the one with
a measured-class gain and a bit-identity argument). Do not build a general registry of N
strategies before that (engine.txt Q8 says the same).

## 4. Smooth use of the budget (the owner's emphasis)

What this area found that degrades gradually with the budget instead of in steps:
- **Partition-centric PageRank under a budget.** The value bins of one iteration
  (4 B per pair in f32; Friendster 7.2–10.7 GB at 2^18–2^16 node parts, arithmetic from
  `counts/png-count.md`) can be produced and consumed in fixed source chunks: process
  source parts 0..c, gather their bins into every destination's lanes, free, continue.
  The order of addition stays ascending by source, so the bits do not change with the
  chunk count. The chunk count is a free function of the budget: more memory, fewer and
  larger sequential passes over the lanes. The lanes for all nodes (16 B per node in f32,
  1 GB on Friendster) must stay resident in this form (inference; to be designed).
- **Partial residency of the derived layout.** The layout is read once per iteration in a
  fixed order. Whatever part of it fits the leftover budget can stay in RAM and the rest
  can stream, a fraction set by the budget. This is the "keep hot data, stream the rest"
  pattern; it fits a sequential artifact better than the random-access block cache
  (inference; r1-ooc owns the cache).
- **Cost model by bytes per part** (GPOP Eq. 1, `densityCheck` in gas.h:164–168): a
  per-partition, per-iteration choice between two modes from counted bytes. It is the
  template for choosing the resident fraction above.

None of these is measured here. They are the shape of a smooth strategy for one kernel.
