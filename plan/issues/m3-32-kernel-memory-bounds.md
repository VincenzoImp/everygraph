---
title: Kernel memory inside the budget, with tight bounds in each registry entry
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:M
---
**Goal.** Every byte a kernel holds that grows with the graph is reserved, and each registry entry's counted memory is a tight bound, so the planner neither lets a run exceed its budget nor refuses a budget that would work.

**Context**
- *Allocations outside the budget:* BFS's `levels` (8 B a level, O(n) on a path), `decode_all`'s pieces, the edge-map task lists, and the stack of every thread `par::with_threads` starts.
- *Loose bounds:* on lj and orkut at 16 threads, runs reserve 0.65–0.66 of the bound for components and 0.59–0.67 for k-core (PR #249 corpus). A budget between the need and the bound is refused.
- *No bound:* strong components hold the (node, source) pairs their searches find, up to nodes × sources (`crates/everygraph-kernels/src/scc.rs`; cliff C14). Their plan says it is not a bound (`Plan::bounded`); the refusal names no smallest budget (PR #305).
- After {{#f1-01-engine-registry}}, these bounds are the counted work of each registry entry (state bytes per node and per entry per holder).

**Design.** Neo4j GDS estimates memory per algorithm from node and relationship counts and refuses before running; ours is the same, exact where possible.

**Scope**
- [ ] `Cost::lists` counts `readers` with an in-lists factor no plan reads (only `streamed` reads it, and a call with in-lists never streams): drop the factor or stream such calls (review of PR #816)
- [ ] Reserve, or remove, each allocation above; a pool's thread stacks counted once per pool.
- [x] `components::number` in memory that does not grow with the component count (PR #596: `components.rs::number` writes the roots and the size counts into the numbers' array; its holder is exact, `exact_holders_equal_what_runs_reserve`).
- [x] k-core's buckets and frontiers bounded by what they hold together, not each by every node (PRs #595, #662 and #706: `kcore/entry.rs` has one exact holder, "degrees, cores, frontier and buckets", `8n + (Buckets::NODE_SETS + 3) · node_set`).
- [ ] Strong components bounded: the pairs a round can hold, or a round cut to what the budget leaves, so their plan is bounded and the refusal names a smallest budget.
- [ ] `SegVec` reserves its segment table (40 B an entry, room for 4 at the first push: 160 B a kept `SegVec`, outside the ledger today; found in the check of PR #706: about 1 KB of k-core's heap above its budget), and the scratch pool `Mutex<Vec<W>>` of `edge_map` is reserved or bounded
- [ ] Triangles on a directed graph (the projection and `use_direction=True`): the bound charges 4 or 5 bytes per out-entry, but the forward entries are pairs, so on a fully reciprocal graph it is up to 2× the use (review of PR #638, NIT 7). Tighten it from a count known before the run, or state it in the entry's doc (moved from {{#f2-29-tight-registry-bounds}}, closed with this box open).
- [ ] Triangles' oriented lists, k-core's long lists and strong components' pairs get a checkpoint in their registry entries, and the planner's own holders (`partial values`, `read buffers`, `page rounding`) get a `least` for `explain` ({{#f1-36-planner-v2-leftovers}}, leftover 5b; first given to {{#f2-29-tight-registry-bounds}}, closed)
- [ ] A counting-allocator check that each run's heap stays within its plan's peak plus a fixed slack, on the corpus.

**Acceptance criteria**
- [ ] **Tightness as a count:** per registry entry, graph family and thread count, a binary search finds the true smallest ledger limit B* and the PR records named / B*; exact holders give 1. The ratio is load-independent, so CI keeps it as a ratchet. (moved from {{#f1-36-planner-v2-leftovers}}, 2026-12-06)
- [ ] **A witness per upper holder:** each `most` that is not exact has an adversarial graph (star, path, clique, a bipartite hub on the in-side, many components) on which the use reaches the bound; a bound with no witness is listed as not known to be tight. (moved from {{#f1-36-planner-v2-leftovers}}, 2026-12-06)
- [ ] **Mutation audit** of `cost.rs` and each entry's `work`: a mutant that drops a term dies on the tightness count or on a witness. (moved from {{#f1-36-planner-v2-leftovers}}, 2026-12-06)
- [x] k-core's entry counts its buckets as `Buckets::NODE_SETS` node sets (PR #662).
- [ ] SSSP's entry, when {{#f2-07-expose-kernels}} adds it, declares the same bound, so a tight budget refuses before the work.
- [ ] Every run of the corpus holds at most its plan's peak plus the fixed slack (counting allocator).
- [ ] Reserved ÷ planned is recorded per kernel on lj, orkut and one graph of another family; each loose bound has its cause written in the registry entry.
- [ ] Strong components refuse with a smallest budget, and that budget runs.
- [ ] The pairs of strong components spill: their registry holder (`crates/everygraph-kernels/src/scc/entry.rs`, `pairs found`, `unknown` today) becomes elastic (`Holder::elastic`: least, most, scratch), with its least, its most and its scratch (ADR 0032), and the pairs beyond what the budget leaves go to scratch, so a run never exceeds its budget whatever the graph's structure. The entry then becomes `stable`. The check of `tests/planner/` (`check_against`) then compares a run with the plan's peak plus what spillable holders take beyond their least (`Plan::high_bytes`), since a spilling run at a large budget takes up to its most.
- [ ] The planner counts each kernel's own accumulator per reduction block (`size_of` the largest, or a holder per kernel): it counts 8 B a block, while SCC's `First(u64, u32)` is 16 B, so SCC's plan is below what it reserves on a graph near `blocks(n)` (review of PR #717)
- [ ] An upper-bound holder over-counting is caught in its own crate: the kernels' and community crate's tests bound each upper holder from below too (e.g. communities' tables per thread), since the engine tests check them only from above after PR #732
- [ ] A test kills the seeded bug "the partial values' bound without its per-run term" (`planner/cost.rs`, `partials`): today it survives because the bound has slack (PR #761); tighten the bound or test it at its edge
- [ ] Leiden's `take` (`crates/everygraph-community/src/level.rs`) reserves what its buffers hold (about 8 B per id plus 24 B per 1,024 ids), not 16 B per id: the frontier's reservation halves, and the mutant `*` → `+` at that line is then killed by the heap test (PR #766)

**Depends on** {{#f1-01-engine-registry}}, {{#f1-07-planner-v2}}
