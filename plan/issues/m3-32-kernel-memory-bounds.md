---
title: Kernel memory inside the budget, with tight bounds in each registry entry
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:M
---
**Goal.** Every byte a kernel holds that grows with the graph is reserved, and each registry entry's counted memory is a tight bound, so the planner neither lets a run exceed its budget nor refuses a budget that would work.

**Context**
- *Allocations outside the budget:* BFS's `levels` (8 B a level, O(n) on a path), the per-chunk root vectors in `components::number`, `decode_all`'s pieces, the edge-map task lists, and the stack of every thread `par::with_threads` starts.
- *Loose bounds:* on lj and orkut at 16 threads, runs reserve 0.65–0.66 of the bound for components and 0.59–0.67 for k-core (PR #249 corpus). A budget between the need and the bound is refused.
- *No bound:* strong components hold the (node, source) pairs their searches find, up to nodes × sources (`crates/everygraph-kernels/src/scc.rs`; cliff C14). Their plan says it is not a bound (`Plan::bounded`); the refusal names no smallest budget (PR #305).
- After {{#f1-01-engine-registry}}, these bounds are the counted work of each registry entry (state bytes per node and per entry per holder).

**Design.** Neo4j GDS estimates memory per algorithm from node and relationship counts and refuses before running; ours is the same, exact where possible.

**Scope**
- [ ] Reserve, or remove, each allocation above; a pool's thread stacks counted once per pool.
- [ ] `components::number` in memory that does not grow with the component count.
- [ ] k-core's buckets and frontiers bounded by what they hold together, not each by every node.
- [ ] Strong components bounded: the pairs a round can hold, or a round cut to what the budget leaves, so their plan is bounded and the refusal names a smallest budget.
- [ ] A counting-allocator check that each run's heap stays within its plan's peak plus a fixed slack, on the corpus.

**Acceptance criteria**
- [ ] k-core's entry counts its bucket memory with the `Buckets` bound (at most one copy per bucket, 33 buckets: 132 B per node; PR #548), not one copy per node; SSSP's entry (when f2-07 adds it) declares the same bound, so a tight budget refuses before the work.
- [ ] Every run of the corpus holds at most its plan's peak plus the fixed slack (counting allocator).
- [ ] Reserved ÷ planned is recorded per kernel on lj, orkut and one graph of another family; each loose bound has its cause written in the registry entry.
- [ ] Strong components refuse with a smallest budget, and that budget runs.
- [ ] The pairs of strong components spill: their registry holder (`crates/everygraph-kernels/src/scc/entry.rs`, `pairs found`, `unknown` today) becomes elastic (`Holder::elastic`: least, most, scratch), with its least, its most and its scratch (ADR 0032), and the pairs beyond what the budget leaves go to scratch, so a run never exceeds its budget whatever the graph's structure. The entry then becomes `stable`. The check of `tests/planner.rs` (`check_against`) then compares a run with the plan's peak plus what spillable holders take beyond their least (`Plan::high_bytes`), since a spilling run at a large budget takes up to its most.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-07-planner-v2}}
