---
id: graphscope-2026
title: GraphScope (GRAPE analytical engine, Vineyard, Flex)
authors: Alibaba GraphScope team
year: 2026
venue: software; papers: Fan et al. SIGMOD 2017 (GRAPE), VLDB 2021 (GraphScope), arXiv 2312.12107 (Flex)
code: https://github.com/alibaba/GraphScope @ d8581c18ac92f7cf1f0ffdd2f4a739958cbdcd1c (2026-06-18, VERSION 0.31.0, Apache-2.0)
read: secondary
read_parts: [subagent read: docs/performance_and_benchmark.md (GAE part), flex/Performance.md:130-185, python/graphscope/analytical/app/__init__.py, python/graphscope/framework/graph.py:264-290, analytical_engine/core/fragment/arrow_projected_fragment.h (parts); I read none of it myself]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: []
cited_by: [neug-2026]
---
Read by a subagent only; not checked at the files by me. No decision rests on it.

**Problem and contract.** A distributed in-memory graph platform. Its analytical engine
(GAE) runs GRAPE's PIE model (partial evaluation, incremental evaluation) on edge-cut
fragments over MPI. A standalone mode is the same engine with one worker. GPU version for
small graphs. No out-of-core.

**How it works.** The property graph lives in Vineyard (shared memory, Arrow-based) and is
projected into an `ArrowProjectedFragment`: about 16 B per edge per direction with 64-bit
vertex and edge ids (not confirmed). Optional `compact_edges`: varint plus delta,
"half the memory … at most 10%~20% performance degeneration" (graph.py:286-288),
decoded in fixed batches (arrow_projected_fragment.h:228-320).

**Results.** The "6.04 s PageRank on Friendster" row is from docs/
performance_and_benchmark.md:42 (also flex/Performance.md:167): 4 × Alibaba Cloud
r6.8xlarge, 32 threads each; what is timed, the iteration count and repetitions are not
stated. A cluster of 128 threads; not comparable with one machine.

**Memory and structure.** Vineyard objects shared between engines; apps are classes with
PEval/IncEval. Not read in depth.

**Takeaways for Everygraph.** The vendor's own trade-off for delta-varint neighbour
lists (about 2× memory for 10-20% time) is a prior for r5-storage's codec Pareto, not a
measurement we can reuse. Do not quote the 6.04 s next to single-machine numbers.

**Safe claims and do-not-claim.** Safe: "GraphScope's 6.04 s Friendster PageRank is from a 4-node cluster (docs/performance_and_benchmark.md:42)". Do not claim it next to single-machine numbers.

**Citation leads.** Fan et al. SIGMOD 2017 (GRAPE, 10.1145/3035918.3035942); GraphScope VLDB 2021 (10.14778/3476311.3476369); Flex arXiv 2312.12107.

**Decision proposed.** reject as a competitor for one machine (distributed design);
monitor through NeuG, its single-machine product.
