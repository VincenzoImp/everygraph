---
id: neo4j-gds-2026
title: Neo4j Graph Data Science (open-source core)
authors: Neo4j, Inc.
year: 2026
venue: software; Neo4j GDS configuration guide (vendor PDF)
code: https://github.com/neo4j/graph-data-science @ 76a1681e4b48523e5bd2f656bc6226dc4727cf4b (2026-10-20, gdsVersion 2026.11.0, GPL-3.0 for the open part, LICENSE.txt checked by me)
local: /home/tux/graphlab/papers/r6-systems/neo4j-config-guide/Neo4j-Graph-Data-Science-Configuration-Guide-EN-A4.pdf sha256:2b15a378aa52ec9480da49973b8ec1a51f526dcf0bf5606ccf197dc3e8689f13
record: none (software)
read: code
read_parts: [subagent: compression-varlong DeltaVarLongCompressor.java:155-212, CompressedAdjacencyList.java:50-106, compression-packed AdjacencyPacking.java, core AdjacencyListBehavior.java:57-60, algo leiden RefinementPhase.java:130-150, LeidenParameters.java:40-50, doc pages on algorithm tiers, enterprise features, system requirements, determinism; config guide pp. 7-8. Myself: ConcurrencyConfig.java:33 and GraphProjectConfig.java:102, LICENSE.txt, module list, algo/ package list, pagerank/PageRankMemoryEstimateDefinition.java, pregel/ file list]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
**Problem and contract.** Graph algorithms over named in-memory projections of a Neo4j
database (the graph catalog). Projections are snapshots; they change only through
`mutate` procedures. JVM heap, one machine, no out-of-core, no GPU.

**How it works.**
- *Projection storage:* the default adjacency codec is sort, delta, varlong, with
  optional aggregation of parallel edges, into pages from a bump allocator
  (DeltaVarLongCompressor.java:194-209; AdjacencyListBehavior.java:60). A packed variant
  bit-packs blocks of 64 values (AdjacencyPacking.java). Per node: an `int` degree and a
  `long` offset.
- *Memory estimation:* every algorithm has an estimate definition. PageRank's comes from
  its Pregel schema (one double per node) through the Pregel framework
  (PageRankMemoryEstimateDefinition.java). The adjacency estimate is a range from a best
  case (delta 1) and a worst case (delta n/avgDegree) (CompressedAdjacencyList.java:
  64-106). The `.estimate` procedures return [min … max]; runs above the free heap are
  refused unless `sudo: true` (earlier review, sota-ingest-query § 2.5).
- *Concurrency cap:* the community edition caps concurrency at 4
  (ConcurrencyConfig.java:33, validated at GraphProjectConfig.java:102 and
  ConcurrencyConfig.java:58).
- *Catalog:* about 60 production-tier algorithms: centrality, paths (Dijkstra, A*, Yen,
  delta-stepping, max-flow), components (WCC, SCC, k-core), community (Louvain, Leiden,
  LPA, SLLPA, modularity optimization, triangle count, LCC, k-means, HDBSCAN), similarity
  (node similarity, KNN), embeddings (FastRP, HashGNN, Node2Vec; GraphSAGE beta).
- *Determinism:* stated per algorithm only for some. "Deterministic only with
  concurrency=1 and a fixed seed" for approximate max k-cut, filtered node similarity and
  KNN; WCC ids "may differ" because node order is not guaranteed; LPA ties broken
  "arbitrarily but deterministically" (subagent, doc pages). Leiden's local moves are
  parallel with atomics.

**Memory use (owner's emphasis 1).** Fixed JVM heap. A pre-run estimate (range) decides
run or refuse. No partial residency.

**Code structure (owner's emphasis 2).** Many small Gradle modules (`algo`, `algo-common`,
`pregel`, `compression-*`, `memory-estimation`, `projection`, `procedures`, …). An
algorithm is a package under `algo/` (for PageRank: computation, variants, result, memory
estimate definition) plus a procedure facade. A Pregel framework gives the estimate and
the parallel loop to algorithms written as vertex programs. The estimate is part of the
algorithm's definition, so adding an algorithm without one is not possible.

**Results, with their conditions.** Config guide pp. 7-8: GDS 1.5.0 EE on Neo4j 4.0.6,
AWS r5d.16xlarge (64 vCPU, 512 GB, 400 GB heap), LDBC SNB SF100 (317 M nodes, 2.15 B
relationships): projection 91 s and 7.7 GB (EE) against 12.5 GB (CE); PageRank
8.28 min and 110 GB; WCC 36 s and 58 GB; Louvain 12.27 min and 119 GB. Old version;
concurrency and PageRank iterations not stated. Our lab F2 (5.26, lj, warm): PageRank
10.0 s plus 5 s projection (FINDINGS § F2).

**Limits.** Heap only; 4 threads in the community edition; Arrow import and backup only in
the enterprise edition; determinism only partly stated.

**Takeaways for Everygraph.**
1. *The estimate belongs to the algorithm's definition* (Pregel schema → estimate). Our
   planner already estimates; making the estimate a required part of each operation's
   registration is the architecture point for r11. Test: a new kernel without an
   estimate must fail to register.
2. *Benchmark caveat:* any comparison with GDS Community runs at 4 threads at most; say
   so next to the number.
3. *Delta-varlong with parallel-edge aggregation* is GDS's default storage. It is the
   codec family our census (m1-16) already covers; nothing new.

**Safe claims and do-not-claim.** Safe: "GDS Community limits concurrency to 4
(ConcurrencyConfig.java:33)"; "GDS refuses runs whose estimate exceeds the heap". Do not
claim: "GDS is non-deterministic" in general; it states determinism for some algorithms.

**Citation leads.** GDS docs "memory estimation"; Neo4j Aura Graph Analytics (serverless,
2025); the Pregel framework design.

**Decision proposed.** monitor. A competitor for users inside Neo4j; its memory
estimation is the model to beat, and our exact accounting already goes further.
