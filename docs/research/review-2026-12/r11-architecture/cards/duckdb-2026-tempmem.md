---
id: duckdb-2026-tempmem
title: DuckDB TemporaryMemoryManager — dividing the memory limit among operators by a cost function
authors: DuckDB contributors
year: 2026
venue: software
code: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67 (MIT)
record: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67
read: code
read_parts: [src/include/duckdb/storage/temporary_memory_manager.hpp:1-143, src/storage/temporary_memory_manager.cpp:95-354, src/execution/operator/join/physical_hash_join.cpp:895-916 and 1180-1205, grep of every SetMinimumReservation / SetRemainingSizeAndUpdateReservation / SetMaterializationPenalty caller in src/]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
**Problem and contract.** Several operators that can spill (hash join, hash aggregate,
sort) run at once under one memory limit. Each one would run fastest fully in memory.
The manager decides how many bytes each one may hold, so that the sum stays within the
limit and the total slowdown is small. Operators that receive less than they want keep
part of their data in memory and spill the rest. Results do not depend on the grant.

**How it works.**
- Each operator registers a `TemporaryMemoryState` with three numbers
  (`temporary_memory_manager.hpp:59-66`):
  - `remaining_size`: the bytes it would need to run fully in memory;
  - `minimum_reservation`: the bytes it needs to run at all (for the hash join: the
    largest partition's table, the probe side's partitioning buffers and the dictionary,
    `physical_hash_join.cpp:908-911`);
  - `materialization_penalty`: a weight for the cost of each byte that does not fit (the
    hash join uses the probe tuple width, `physical_hash_join.cpp:914`).
- The default minimum is the smaller of 512 blocks per thread and 1/16 of the limit
  (`.hpp:80-86`). The manager uses at most 0.9 of the limit, and gives one state at most
  0.9 of what is free (`.hpp:88-94`).
- `UpdateState` (`.cpp:118-159`):
  - without a temporary directory, the operator gets all it asks for (no spill is
    possible);
  - when the reservations already overshoot, it gets its lower bound;
  - otherwise it gets the minimum of its remaining size, the per-query limit and 0.9 of
    the free memory. Only when the sum of all remaining sizes exceeds the limit does it
    run the optimizer `ComputeReservation`.
- `ComputeReservation` (`.cpp:219-339`) minimizes a closed-form cost (`.cpp:185-217`):
  `cost = Σ_i penalty_i · (1 − r_i/s_i) · (1 − geomean_i(r_i/s_i))`, where `r_i` is the
  reservation and `s_i` the remaining size. The quantity `r_i/s_i` is called the
  "throughput". The search is greedy: in `5 n` rounds it gives a slice of the free memory
  to the state with the steepest derivative (`.cpp:250-294`). A second pass bounds each
  state so that room stays for 8 to 32 other minimum reservations (`.cpp:296-335`).
- Operators update their sizes at run time, at points where their state is known
  (`physical_hash_join.cpp:1180-1205`: the join re-registers its size after it builds a
  dictionary). So the split is recomputed during the query, not only at plan time.
- The hash join then keeps as many partitions in memory as the reservation holds and
  spills the others: partial residency by partition (hybrid hash join). That half is in
  the join code, read only around the lines named.

**Results, with their conditions.** The code holds no measurements. The cost function's
shape is a modelling choice stated in a comment (`.cpp:205-208`), not a fitted curve.
r1-ooc carries DuckDB's published results on graceful spilling (Kuiper et al. 2024,
2025); this card does not restate them.

**Limits.**
- The cost assumes that an operator's time rises linearly with the fraction it does not
  hold (`1 − r/s`). That is the hybrid-hash-join shape. It is not checked against
  measurements in the code.
- The split depends on which operators are active at that moment, and on the order of
  their updates (`.cpp:296-302` admits that "order matters"). So the grants are not a
  function of the plan alone. Results do not change; times can.
- Only spilling operators take part. Persistent data in the buffer pool competes through
  eviction, not through this cost.

**Takeaways for Everygraph.**
- The shape to copy: each memory holder declares `(minimum, wanted, penalty per byte not
  held)`, and one function divides the budget. In Everygraph the holders of one run are
  few and known at plan time: per-node state (minimum = wanted), the resident part of the
  adjacency (minimum 0, wanted = data bytes, penalty = passes × stream cost per byte), a
  raw copy (penalty = decode saving per traversal), a block cache for random access, and
  the stream windows. Where: `planner/cost.rs`, replacing the step at
  `planner/mod.rs:507-515`. Cost: about 100–200 lines (estimate). Licence: MIT, ideas
  only.
- Make the division a pure function of the plan's inputs, computed once at plan time.
  DuckDB recomputes at run time because its sizes are unknown before the build; ours are
  known from the index. So we keep determinism of the plan, which DuckDB does not need.
- Our cost per byte must be measured, not assumed linear: the stream's cost per byte on
  Friendster is CPU, not drive time (synthesis, design note 1).
- Cheapest falsifiable test: a resident-fraction sweep (experiment E2 of the synthesis).
  If time is not close to linear in the resident fraction, the linear cost is wrong for
  us.

**Safe claims and do-not-claim.**
- Safe: "DuckDB divides its memory limit among concurrent spilling operators with a
  greedy minimization of a closed-form cost over the fraction each operator holds
  (code @ 16b8f5f1)."
- Do not claim that DuckDB's split is optimal, measured or deterministic. Do not claim
  that it covers the buffer pool's persistent pages.

**Citation leads.** Kuiper, Boncz, Mühleisen, "Robust external hash aggregation in the
solid state age" (ICDE 2024) and "Saving private hash join" (PVLDB 2025): r1-ooc cards.
Hybrid hash join (DeWitt et al. 1984; Shapiro 1986). DuckDB pull requests that added the
materialization penalty (search "TemporaryMemoryManager" in duckdb/duckdb pull requests).

**Decision proposed.** adopt the shape (declared minimum, wanted and penalty per holder,
one division function) for the planner, as a plan-time function; experiment first on
the cost per byte (E2).
