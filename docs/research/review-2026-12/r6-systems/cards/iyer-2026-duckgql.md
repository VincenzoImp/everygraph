---
id: iyer-2026-duckgql
title: DuckGQL (duckdb-gql), ISO GQL subset and CSR algorithms for DuckDB
authors: Rahul Iyer
year: 2026
venue: software
code: https://github.com/rahul-iyer/duckdb-gql (MIT; not cloned; commit not recorded)
fulltext: https://github.com/rahul-iyer/duckdb-gql (README, fetched 2026-11-30)
record: none (software)
read: abstract
read_parts: [README via a fetch tool]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
**Problem and contract.** An experimental DuckDB 2.0 extension: a GQL subset plus a CSR
layer. Algorithms: BFS, DFS, SSSP, shortest-path length, PageRank, WCC, SCC, Louvain,
degree, closeness, LCC, triangles.

**How it works.** Algorithms build and cache the smallest projection they need; concurrent
builders coalesce. Snapshots are immutable and version-checked; `gql_build_csr` saves
them in DuckDB tables, paged on demand through DuckDB's buffer manager and evictable
under memory pressure. Inserts go to a small delta read beside the snapshot; updates and
deletes invalidate the snapshot. No budget beyond DuckDB's; weighted SSSP tie parents may
change across reloads.

**Results.** README: LDBC SNB SF10 projection (30 M nodes, 179 M edges), 4 threads, 8 GB:
16 Interactive reads match SQL; summed latency 7.2× slower than SQL. Hardware not stated.

**Takeaways.** The same design as ArcadeDB's GAV, inside DuckDB, with the CSR pages under
DuckDB's buffer manager: a cached derived representation that pages under pressure. This
is the closest public example of "partial residency for a derived CSR" (owner's emphasis
1). Read the code before citing it (queue: pending).

**Safe claims and do-not-claim.** Safe: "DuckGQL caches CSR projections in DuckDB tables
and invalidates them on update or delete (README)". Do not claim it as a mature system.

**Citation leads.** DuckPGQ (CIDR 2023); onager (DuckDB community extension on Graphina).

**Decision proposed.** monitor; code read pending.
