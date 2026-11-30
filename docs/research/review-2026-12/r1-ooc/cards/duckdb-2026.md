---
id: duckdb-2026
title: DuckDB memory management (buffer pool, temporary memory manager, external aggregation)
authors: DuckDB Foundation and contributors
year: 2026
venue: software
doi: none
fulltext: https://github.com/duckdb/duckdb ; https://duckdb.org/2024/07/09/memory-management ; https://duckdb.org/docs/2.0/guides/troubleshooting/oom_errors.html
local: /home/tux/graphlab/scratch/competitors/duckdb
code: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67 (MIT)
record: software, no scholarly record; the papers are kuiper-2024-aggregation and kuiper-2025-hashjoin
read: code
read_parts: [src/include/duckdb/storage/temporary_memory_manager.hpp, src/storage/temporary_memory_manager.cpp l. 100–354, src/include/duckdb/storage/buffer/buffer_pool.hpp, src/storage/buffer/buffer_pool.cpp l. 300–371, src/execution/radix_partitioned_hashtable.cpp l. 125–335 (by grep), blog post 2024-07-09, OOM guide]
retrieved: 2026-11-30
area: r1-ooc
cites: [kuiper-2024-aggregation, kuiper-2025-hashjoin]
cited_by: []
---
**Problem and contract.** Run analytical queries whose intermediates may exceed memory,
under one `memory_limit` (default 80% of RAM, per the blog post), without a performance
cliff at the limit. No determinism across budgets is promised. Operators that cannot spill
still fail with an out-of-memory error mid-query (OOM guide: `string_agg`, aggregates with
`ORDER BY`, queries with many blocking operators).

**How it works.**
- *One pool for everything.* `BufferPool` holds persistent pages and temporary buffers
  under one limit. Persistent pages "are kept in memory as much as possible" and are
  evicted without a write (blog). Eviction queues are ordered by kind: block and external
  file buffers in 1 queue, managed (temporary) buffers in 6, tiny buffers in 1
  (`buffer_pool.hpp`, `MANAGED_BUFFER_QUEUE_SIZE = 6`). A buffer's
  `eviction_queue_idx` picks its queue, so an operator can mark some buffers to leave
  first (`buffer_pool.cpp` `GetEvictionQueueForBlockMemory`, l. 352–371).
- *A central split among memory-hungry operators.* Each operator registers a
  `TemporaryMemoryState` with a remaining size (what it would need to stay in memory), a
  minimum reservation and a materialization penalty. The default minimum is the smaller
  of 512 blocks per thread and 1/16 of memory (`temporary_memory_manager.hpp`).
  `UpdateState` (l. 117–158) gives a state its whole remaining size when the sum of all
  states fits; otherwise `ComputeReservation` (l. 214–323) distributes free memory
  greedily in 5n steps to the state with the lowest derivative of a cost function. The
  cost is (Σ penalty·(1 − res/size)) × (1 − geometric mean of res/size)
  (`ComputeDerivatives`, l. 186–212). Caps: at most 90% of the limit, at most 90% of the
  free memory per state, and room left for 8–32 minimum reservations of other states.
- *Operators react at their sync points.* The hash aggregate sets a reservation floor
  from its partition count; when it must go external it raises its radix bits (more,
  smaller partitions) and multiplies its minimum reservation
  (`radix_partitioned_hashtable.cpp` `SetRadixBitsToExternal`, `SetRadixBitsInternal`,
  l. 257–301). Unpinned buffers stay in memory until the pool needs the space; only
  then are they written.

**Results, with their conditions.** The code has no numbers. The papers (cards
`kuiper-2024-aggregation`, `kuiper-2025-hashjoin`) carry the evaluation.

**Limits.** Mid-query failure for non-spilling operators. The cost function is a
heuristic with no published evaluation of its own (none found in the code comments or
the blog). Re-balancing happens only when an operator calls `UpdateReservation`.

**Takeaways for Everygraph.**
- *Residency in the ledger, kept as much as possible* (synthesis § 2): replaces the page
  cache's implicit residency for the streamed regime. Where: #45, #46. Helps when the
  model's f* > 0 (slow drives, cheap kernels). Cost: a resident `Source` wrapper, about
  100–200 lines (estimate). Risk: low for results. Test: synthesis E-R2.
- *Eviction order clean before dirty* (synthesis § 3): cache frames and resident records
  before spill buckets. Where: #60, #178's cache, the planner. Test: the Leiden split
  experiment of § 3.
- *Operators state curves, a central policy splits*: the architecture shape for a
  planner-owned split (r11-architecture). Our phases are known in advance, so the split
  can be done at plan time and recorded, keeping "refuse before work".
- Licence: MIT; ideas only, no code copied.

**Safe claims and do-not-claim.**
- Safe: DuckDB keeps persistent pages and temporary buffers under one limit, evicts by
  kind, and splits memory among operators with a cost function (files and lines above).
- Do not claim: that DuckDB never fails out of memory (its own guide lists cases); that
  its split is optimal; that its behaviour is deterministic across budgets.

**Citation leads.** Kuiper'24 and Kuiper'25 (cards); DuckDB sorting (Kuiper'23, earlier
review); Umbra's variable-size pages (Neumann'20); Velox arbitration (Pedreira'22);
DataFusion `MemoryPool` and `FairSpillPool` (not read); Polars streaming engine (not read).

**Decision proposed.** adopt the principles (one limit, residency in the ledger, eviction
by kind, central split); experiment for the residency (E-R1, E-R2).
