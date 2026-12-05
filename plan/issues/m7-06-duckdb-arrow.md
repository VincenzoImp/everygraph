---
title: DuckDB and SQL access through Arrow
milestone: 0.2 · Queries and the live map
labels: type:feature, area:interop, P1, risk:medium, size:M, lab-evidence, later
---
**Goal.** Graph results are first-class tables in DuckDB through Arrow, without a copy, and a written go/no-go decides a native extension.

**Context.** Moved to 0.2 by the review of 2026-12 (REPORT § 9.3). Zero copy holds only for `u32` targets; LadybugDB and Icebug take u64 Arrow CSR only, so a bridge copies (about 29 GB for Friendster, arithmetic; review r6 T1, r5). Any DuckPGQ functions we expose must be bounded by the budget. DuckDB is the centre of gravity for local analytics. Rather than compete on SQL, make graph results first-class tables there. The lab's note on the alternative is out of date and must be re-run before it is used as a reason: the DuckPGQ extension did not load on DuckDB 2.0.1 in the lab, and its path queries timed out or ran out of memory on lj (FINDINGS § F2). DuckPGQ moved to DuckDB 2.0.1 on 2026-11-19 (its commit log, as read by `docs/research/sota-review-2026-11.md`).

**Design.** DuckDB's own practice: scan Arrow streams in place; table functions for what SQL cannot express.

**Scope**
- [ ] Re-run the F2 query bar with current DuckPGQ and LadybugDB versions, pinned, before this issue cites either
- [ ] Python path first: node, edge and result tables registered in DuckDB via Arrow with no copy; documented patterns for joining labels and aggregating by community
- [ ] `.eg` property and result sections readable as Arrow/Parquet-like tables without the engine (ties to {{#m2-10-property-columns}})
- [ ] A DuckDB extension exposing table functions (`eg_neighbors`, `eg_shortest_path`, `eg_communities`, `eg_pagerank`) — scoped as a prototype; the full extension is tracked after v0.1 if the Python path proves the demand
- [ ] SQL-shaped ingest: a tested recipe for `eg.read(duckdb_relation)`; the import itself is {{#m6-03-arrow-interop}}'s (any Arrow PyCapsule object)

**Acceptance criteria**
- [ ] The tutorial query "total volume per community joined with my labels" runs in DuckDB over Everygraph tables without materializing a copy
- [ ] A written go/no-go on a native DuckDB extension with an effort estimate

**Depends on** {{#m6-03-arrow-interop}}
