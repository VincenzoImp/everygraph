---
id: falkordb-2026
title: FalkorDB (graph database on GraphBLAS; algorithm procedures)
authors: FalkorDB Ltd.
year: 2026
venue: software
code: https://github.com/FalkorDB/FalkorDB @ da6fc1691eb5a4ffd5085a6cc708286a6aa942ca (2026-11-30) (SSPL-1.0 or AGPL-3.0-only)
local: /home/tux/graphlab/scratch/competitors/falkordb (shallow clone)
record: GitHub API (repos/FalkorDB/FalkorDB: pushed 2026-11-30, about 10.6k stars, language Rust)
read: code
read_parts: [README.md, LICENSE, graph/src/runtime/functions/algo_procedures.rs l. 1-60, 759-860, 1300-1385, 2180-2195]
retrieved: 2026-11-30
area: r6-systems
cites: [szarnyas-2021-lagraph]
cited_by: []
---
**Problem and contract.** An in-memory property-graph database (a Redis/Valkey module,
now with a Rust runtime) with OpenCypher. Graph algorithms are Cypher procedures backed by
LAGraph and SuiteSparse:GraphBLAS (algo_procedures.rs l. 1-50).

**How it works.** Each call builds a boolean GraphBLAS adjacency matrix from the stored
tensors, compacts node ids to 0..n-1 when a label filter applies, caches the transpose
and out-degrees, calls LAGraph, and maps ids back (l. 1-35, 800-845). Catalog: PageRank,
WCC, betweenness, BFS, CDLP (`maxIterations`), minimum spanning forest, Dijkstra paths in
Rust, harmonic centrality, max flow (l. 759-772). PageRank is called with damping 0.85,
tolerance 1e-4 and at most 100 iterations, hard-coded (l. 846-855). Path searches poll a
query deadline and a memory cap every 1,024 steps and abort (l. 2186-2190).

**Results.** No published analytics benchmark read.

**Limits.** No Louvain or Leiden; an adjacency copy per call; in RAM only; licence
SSPL/AGPL; determinism across threads not stated (GraphBLAS float reductions are not
deterministic, see `szarnyas-2021-lagraph`).

**Takeaways for Everygraph.** A second database (after LadybugDB) that bolts a library
onto a query engine and copies the graph into the library's format per call. The pattern
we avoid. Catalog row only. The memory cap that aborts a query is the same "refuse" style
as Memgraph. No change.

**Safe claims and do-not-claim.** Safe: "FalkorDB's algorithm procedures call LAGraph on
an adjacency matrix built per call (algo_procedures.rs)". Do not claim speed: not measured.

**Citation leads.** LAGraph `LAGr_PageRank`, `LAGraph_cdlp`.

**Decision proposed.** monitor (landscape row).
