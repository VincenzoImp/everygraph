---
id: neo4j-gds-2026-memest
title: Neo4j Graph Data Science — memory estimation per algorithm and the memory guard
authors: Neo4j contributors
year: 2026
venue: software
code: https://github.com/neo4j/graph-data-science @ 76a1681e4b48523e5bd2f656bc6226dc4727cf4b (GPL-3.0 for third parties, LICENSE.txt)
record: https://github.com/neo4j/graph-data-science @ 76a1681e
read: code
read_parts: [memory-usage/src/main/java/org/neo4j/gds/mem/MemoryEstimateDefinition.java:20-25, MemoryEstimation.java:20-50, MemoryEstimations.java:180-400 (builder API, by grep), algo/src/main/java/org/neo4j/gds/scc/SccMemoryEstimateDefinition.java:20-56, applications/algorithms/machinery/src/main/java/org/neo4j/gds/applications/algorithms/machinery/DefaultMemoryGuard.java:40-92, counts by find and grep]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
**Problem and contract.** GDS runs graph algorithms on an in-memory projection inside the
Neo4j JVM. Before an algorithm runs, the memory guard checks its estimated memory against
a tracker of what other jobs hold, and refuses if it does not fit. Every algorithm can
also be called in "estimate" mode, which returns the estimate as a tree.

**How it works.**
- Each algorithm has a `MemoryEstimateDefinition` with one method, `memoryEstimation()`
  (`MemoryEstimateDefinition.java:22-25`). 48 files in `algo/` implement it (`find`).
- A `MemoryEstimation` has a description, nested components, and
  `estimate(GraphDimensions, Concurrency) -> MemoryTree` (`MemoryEstimation.java:31-49`).
  The tree gives a `MemoryRange` (minimum and maximum) per component.
- Estimates are built from the data structures' own estimation functions, not restated
  by hand. The SCC definition declares `perNode("index", HugeLongArray::memoryEstimation)`,
  `perNode("visited", Estimate::sizeOfBitset)`, two stacks, and a range per graph
  dimension for its work stack, whose upper bound its comment calls "very-very-very loose"
  (`SccMemoryEstimateDefinition.java:35-53`). The builder offers fixed, per-node,
  per-thread and per-dimension terms (`MemoryEstimations.java:225-400`).
- The guard (`DefaultMemoryGuard.java:62-91`): it computes the requirement from the
  estimate, the graph's dimensions and the concurrency, takes the minimum or the maximum
  of the range by a setting, and asks the tracker to reserve it. A `sudo` flag bypasses
  the check. An algorithm without an estimate logs "estimate not available … skipping
  guard" and runs (`:88-90`).

**Results, with their conditions.** Counts only: 48 estimate definitions in `algo/`;
the memory-usage module is 1,864 lines (`wc -l`). No accuracy measurement was read.

**Limits.**
- Estimates are ranges; loose upper bounds (SCC) make the guard refuse runs that would
  fit, or the minimum lets runs through that may not.
- A missing estimate skips the guard: a silent bypass of the budget.
- The estimate covers the JVM heap of the algorithm; the projection is already in memory.
  No out-of-core path.
- GPL-3.0 for third parties: ideas only, no code.

**Takeaways for Everygraph.**
- The closest precedent for Everygraph's declared memory per operation (T7 in the
  synthesis), and it answers engine.txt's finding that `cost.rs` restates each kernel's
  allocations by hand. Build the estimate from the containers the kernel uses (each
  per-node array type exposes its bytes per node; a frontier exposes its bound), so the
  estimate and the code cannot drift. Where: the bind step of the registry entry (A1).
  Cost: medium; it needs A4's single per-node array type first.
- A range, not a point: Everygraph's `Estimate` already has `low`/`high` (P-7). GDS shows
  that the guard must say which end it uses.
- Never skip the guard when an estimate is missing: make the estimate a required part of
  the registry entry (DataFusion-style required method). GDS's skip is the failure mode
  Everygraph's promise forbids.
- Cheapest test: re-express PageRank's and SCC's arms as compositions of their
  containers' estimates; compare with `Budget::peak` on the oracle corpus, as
  `tests/planner.rs` (`the_plan_bounds_what_runs_reserve_on_real_graphs`) already does.

**Safe claims and do-not-claim.** Safe: "Neo4j GDS declares a memory estimate per
algorithm, composed from its data structures' estimates, and guards runs with it; an
algorithm without an estimate skips the guard (@ 76a1681e)." Do not claim GDS estimates
are accurate, or that GDS bounds memory out of core.

**Citation leads.** The GDS manual's "Memory estimation" page; r6-systems' cards on GDS
as a competitor.

**Decision proposed.** adopt: estimates composed from container estimates, required in
every registry entry, never skipped.
