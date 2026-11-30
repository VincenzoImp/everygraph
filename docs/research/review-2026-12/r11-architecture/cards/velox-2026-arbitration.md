---
id: velox-2026-arbitration
title: Velox SharedArbitrator, memory pool hierarchy and operator reclaim
authors: Velox contributors
year: 2026
venue: software
code: https://github.com/facebookincubator/velox @ c0bcd46019cb186706b03e095280bd7da6ec18e7 (Apache-2.0)
record: https://github.com/facebookincubator/velox @ c0bcd46019cb186706b03e095280bd7da6ec18e7
read: code
read_parts: [velox/common/memory/SharedArbitrator.h:1-716, SharedArbitrator.cpp:453-500, 528-766, 767-1117, 1227-1532, ArbitrationParticipant.cpp:125-340, MemoryArbitrator.cpp:234-300, exec/OrderBy.cpp:79-97, exec/HashAggregation.cpp:623-680, exec/HashBuild.cpp:1349-1420, common/memory/MemoryAllocator.cpp:215-240, common/caching/AsyncDataCache.h:860-882, docs/develop/memory.rst:1-700]
retrieved: 2026-11-30
area: r11-architecture
cites: [pedreira-2022-velox (r1-ooc, io-memory)]
cited_by: []
---
Read by a helper agent of this area; the coordinator of the area spot-checked
`SharedArbitrator.cpp:1227-1242`.

**Problem and contract.** Many queries share one process. Each query's root pool has a
capacity and a maximum capacity; the sum of capacities stays within the arbitrator's
capacity (`SharedArbitrator.h:45-51`). When a pool needs more, the arbitrator grows it
from free capacity, takes back unused capacity from others, makes others spill, or
aborts a query. Spilling is lossless; an abort fails the query.

**How it works.**
- Two numbers per query: capacity (granted) and used (reserved within it). Unused
  capacity above a kept headroom of `min(0.25 × capacity, 128 MB)` is reclaimable without
  any data movement (`ArbitrationParticipant.cpp:171-186`).
- Growth is demand-driven, not fair: a request asks for `max(request, capacity)` while
  `2 × capacity ≤ 512 MB`, then `max(request, 0.25 × capacity)`
  (`ArbitrationParticipant.cpp:192-213`). Older queries are served first when others
  wait (`SharedArbitrator.cpp:736-742`).
- On refusal (`SharedArbitrator.cpp:846-936`): grow from free capacity; then take back
  unused capacity of every pool, the cheap path (`:1227-1242`, verified); then, with
  global arbitration, queue the request and spill victims in parallel, grouped by size,
  ordered by priority and reclaimable bytes (`:541-591`, `:1255-1344`); after half the
  maximum arbitration time (default 5 min) switch to abort, youngest query first
  (`:641-708`, `:1042-1052`).
- Operators reclaim coarsely: `OrderBy::reclaim` and `HashAggregation::reclaim` spill
  their whole state and ignore the target (`OrderBy.cpp:79-97`,
  `HashAggregation.cpp:623-680`).
- The file cache lives in the slack: the query limit is set below the allocator limit,
  and a failed allocation evicts cache pages and retries (`MemoryAllocator.cpp:225-233`,
  `AsyncDataCache.h:868-877`).
- Every decision is made at run time.

**Results, with their conditions.** None in code or docs.

**Limits.** The developer documentation is partly stale (memory.rst:577-628 describes a
`handleOOM` that the code no longer has). Victim choice depends on timing and wall-clock
thresholds. Reclaim is all-or-nothing per operator. About 4,700 lines of C++ for
multi-tenant servers.

**Takeaways for Everygraph.**
- Split a holder's entry into "granted" and "in use", and take back granted-but-unused
  bytes first, with no callback. Then ask reclaimable holders (cache, raw copy, resident
  adjacency) to drop bytes; for us dropping means freeing bytes that can be read again,
  not writing to disk. Where: `everygraph-core` `Budget`, a `Reclaim` hook on holders.
  Risk: reclaim during a parallel phase needs a safe point (Velox's non-reclaimable
  sections, memory.rst:676-685).
- A cache in the slack, evicted on any refused reservation, uses leftover memory without
  a regime change.
- Velox shows that timing-dependent victim choice is acceptable only because reclaim is
  lossless. Everygraph must keep the same rule: reclaim changes time, never the bytes a
  kernel sees. Prefer a fixed victim order for reproducible times.
- Cheapest falsifiable test: force reclaims of the cache or raw copy at random safe
  points during PageRank and BFS, compare result hashes (must be identical).

**Safe claims and do-not-claim.**
- Safe: "Velox arbitrates query capacity at run time: unused capacity first, then
  spilling, then abort of the youngest low-priority query (code @ c0bcd46)."
- Do not claim that Velox divides memory fairly (the docs say so; the code does not), or
  that it aborts the largest query (stale docs). Do not quote any performance number.

**Citation leads.** Pedreira et al., "Velox: Meta's unified execution engine", PVLDB 15
(2022), local copy `/home/tux/graphlab/papers/io-memory/2022-pedreira-velox.pdf`;
Prestissimo and Gluten use this arbitrator.

**Decision proposed.** reject a port (multi-query, heavy). experiment with two ideas:
granted/used split with free-first reclaim, and a cache in the slack evicted on refusal.
