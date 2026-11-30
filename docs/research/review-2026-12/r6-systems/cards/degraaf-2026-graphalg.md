---
id: degraaf-2026-graphalg
title: Algorithm Support for Graph Databases, Done Right
authors: Daan de Graaf, Robert Brijder, Soham Chakraborty, George Fletcher, Bram van de Wall, Nikolay Yakovets
year: 2026
venue: arXiv preprint
arxiv: 2601.06705
doi: 10.48550/arxiv.2601.06705
fulltext: https://arxiv.org/abs/2601.06705
local: /home/tux/graphlab/papers/r6-systems/round3/graphalg-2601.06705.pdf sha256:bdc8f0eb196fdf87e59e8cd05f4978a26b6d13be82a66720ff09c0688b90dd83
code: https://github.com/wildarch/graphalg (not cloned)
record: OpenAlex W7123777695
read: full
read_parts: [§1-7, Table 1, Table 2, Figs. 1-12]
retrieved: 2026-11-30
area: r6-systems
cites: [neo4j-gds-2026]
cited_by: []
---
**Problem and contract.** Graph query languages cannot express PageRank; libraries are
closed sets, Pregel APIs are slow, recursive CTEs are hard (Table 1, §2.1). GraphAlg is a
linear-algebra DSL (formal base: MATLANG) with bounded loops and no recursion, so every
program terminates; it compiles to an extended relational algebra inside the AvantGraph
query engine (§3-4).

**How it works.** A matrix is a relation (row, column, value); sparsity analysis keeps it
sparse; loop-invariant code motion hoists preprocessing; in-place aggregation updates one
result hash table across iterations instead of building a new table per iteration (§5).
Query-side filters (for example "no duplicate edges") are passed into the algorithm and
optimized with it (§6, Figs. 11-12).

**Results, with their conditions.** Laptop i7-11800H, 8 cores/16 threads, 32 GB, NVMe;
processing time only (load excluded); Graphalytics driver; datasets up to class S
(Table 2). PageRank on graph500-22: AvantGraph 15.37 s, DuckDB 1.4 22.53 s, Neo4j
Pregel 18.71 s. WCC on datagen-7_9-fb: 3.96 / 11.61 / 33.85 s. BFS: DuckDB ahead on the
datagen-7_7 and 7_8 graphs (3.35 against 14.84 s). CDLP: AvantGraph slowest (229 s on
datagen-7_9-fb, DuckDB 48.8 s): its hash aggregation is slow. Neo4j's Pregel ran out of
memory on 13 M-vertex graphs. LCC omitted. PostgreSQL "consistently and significantly
slower" (numbers not shown).

**Limits.** Class S only; one laptop; Neo4j measured through its Pregel API, not its GDS
library; DuckDB SQL written by the authors; no memory figures; no determinism statement.

**Takeaways for Everygraph.**
- An order-of-magnitude reference [E]: algorithms run as relational plans take about 15 s
  for 20+ PageRank iterations on graph500-22 (about 64 M edges) on 8 cores. Our PageRank on
  orkut (117 M undirected edges, 16 threads) took 0.504 s [R]. Different machines and
  graphs, so not a comparison; it says the query-engine route is not a kernel competitor.
  Where: r6 matrix, README positioning.
- The "pass the filter into the algorithm" idea (Figs. 11-12) is what our views and masks
  (m7-04) give a kernel without a query optimizer: a mask applied during the pass. No
  change.

**Safe claims and do-not-claim.** Safe: "on Graphalytics class S, GraphAlg/AvantGraph beat
DuckDB and Neo4j Pregel on PR, SSSP and WCC, and lost on CDLP (de Graaf et al. 2026,
Table 2)". Do not compare its seconds with ours as a speedup: different hardware and graphs.

**Citation leads.** MATLANG (Brijder et al.); AvantGraph (Leeuwen et al.); the Umbra
Graphalytics platform (github ldbc_graphalytics_platforms_umbra).

**Decision proposed.** monitor.
