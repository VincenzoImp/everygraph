---
id: memgraph-2026-storage
title: "Memgraph storage memory usage (docs)"
authors: Memgraph Ltd.
year: 2026
venue: vendor documentation
record: none
read: secondary
read_parts: [subagent: memgraph.com/docs/fundamentals/storage-memory-usage]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Facts.** Skip-list objects with delta pointers; an estimate of 204 B per vertex and 154 B per edge (the page's own example uses 252 and 172). Edges can be inlined with `--storage-properties-on-edges=false`. On-disk mode (experimental, RocksDB) still needs every object a transaction touches in RAM. `--memory-limit` defaults to 90% of RAM; a query past it is aborted; `QUERY MEMORY LIMIT` per query.

**Takeaways.** A per-query memory limit that aborts, not a planner that adapts. No competitor here serves queries from compressed adjacency beyond RAM.

**Safe claims and do-not-claim.** Safe: "Memgraph aborts a query past its memory limit (docs)". Do not quote its bytes per object (the page contradicts itself).

**Citation leads.** MAGE algorithm library.

**Decision proposed.** monitor.
