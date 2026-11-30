---
id: polars-2026-ooc
title: Polars polars-ooc — memory manager, memory grants and spill tokens
authors: Polars contributors
year: 2026
venue: software
code: https://github.com/pola-rs/polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2 (MIT)
record: https://github.com/pola-rs/polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2
read: code
read_parts: [crates/polars-ooc/src/lib.rs:1-49, memory_grant.rs:1-67, dirty_limit.rs:1-66, global_alloc.rs:1-103, memory_manager.rs:1-330, 400-560, spill_context/stats.rs:484-530, crates/polars-config/src/lib.rs:72-110, 425-450, 857-890, crates/polars-stream/src/nodes/joins/equi_join/build.rs:225-335, crates/polars-stream/src/nodes/joins/tuning.rs:1-185, crates/polars-python/src/c_api/allocator.rs:1-15]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Read by a helper agent of this area; the coordinator of the area verified
`memory_grant.rs:17-45` and `tuning.rs:168-180` (the helper gave a wrong path for the
latter).

**Problem and contract.** The streaming engine keeps the process under one budget:
the smaller of 0.8 × total memory and `POLARS_OOC_MEMORY_BUDGET_MB`
(`polars-config/lib.rs:83-86, 429-435`). Spilling and prefetch are lossless.

**How it works.**
1. Measured usage and spilling. Python Polars installs a counting global allocator
   (`polars-python/src/c_api/allocator.rs:7-8`; error bound 4 MiB × threads,
   `global_alloc.rs:5-20`). Operators wrap buffered data as spill tokens in a spill
   context (`lib.rs:22-38`). At safe points the manager spills while usage plus
   reservations exceed the budget (`memory_manager.rs:68-90, 122-159`); `reserve(bytes)`
   spills until the work fits (`:186-208`). Prefetch reloads spilled values while usage is
   below half the budget (`:92-101`). The victim context is chosen by Thompson sampling
   (`:400-422`; `stats.rs:484-530`).
2. Grants for unspillable work. `MemoryGrant::take(wanted, f)` grants
   `min(wanted, f × free)` of a pool of 0.75 × budget, never waits, may grant 0, and frees
   on drop (`memory_grant.rs:17-42`, verified).
- Partial residency in the hash join: the build asks for
  `min(table bytes, 2/3 × grant pool)` (`build.rs:248-254`), picks a partition count
  from the budget, and keeps resident the longest prefix of partitions, in partition
  order, whose bytes fit the grant (`tuning.rs:168-180`, verified); the rest is stored.
- Sizes are chosen at run time, when the build side is complete.

**Results, with their conditions.** None found in code or docs.

**Limits.** Grants depend on concurrent grants at call time; victim choice is random.
Results stay correct because spilling is lossless, but times and spill patterns are not
reproducible. A hard out-of-memory threshold aborts the process (`global_alloc.rs:76-89`).
Core 894 lines; the whole crate 3,895.

**Takeaways for Everygraph.**
- The closest code to the owner's request: a grant that is a fraction of what is free,
  and a join that keeps the prefix of partitions that fits the grant. For us: a resident
  prefix of adjacency blocks that fits the grant, the rest streamed. Where: the planner
  and a hybrid source (synthesis, design note 1). Licence: MIT, ideas only.
- Unlike Polars, compute the grant at plan time from the budget and the index, never
  from live free memory, and pick victims in a fixed order. Then the plan and its times
  are reproducible, and results are bit-identical as long as both paths hand out the
  same lists.
- The helper's predicted gain for a resident fraction (">1.5× at 75%") is not supported:
  on Friendster PageRank the whole in-RAM run is only 1.35–1.47× faster than the stream
  (synthesis, design note 1). The test is E2.

**Safe claims and do-not-claim.**
- Safe: "Polars (code @ 96bfd1f) has a global memory budget with lossless spilling, and
  grants of min(wanted, fraction × free); its hash join keeps resident the partitions
  that fit the grant."
- Do not claim priorities, fair shares, determinism, documented defaults, or any
  performance number.

**Citation leads.** Polars pull requests that introduced `polars-ooc` and `MemoryGrant`;
hybrid hash join (DeWitt et al. 1984; Shapiro 1986).

**Decision proposed.** experiment: the resident-prefix source with a plan-time grant
(E2), then adopt if the time curve is close to linear in the resident fraction.
