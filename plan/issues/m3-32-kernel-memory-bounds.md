---
title: Kernel memory inside the budget, with tight bounds in each registry entry
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:medium, size:L
---
**Goal.** Every byte a kernel holds that grows with the graph is reserved, and each registry entry's counted memory is a bound that the planner can admit against, so the planner neither lets a run exceed its budget nor refuses a budget that would work. The checks of every bound as a whole (tightness, witnesses, mutants) are {{#f2-51-bounds-audited}}'s (2026-12-08).

**Context**
- *Allocations outside the budget:* the level counts of `traversal::multi_bfs` (`MultiHops::levels`, 8 B a level for each source of a batch, O(n) on a path) and the task list of `EdgeMap::new` (`edge_map/mod.rs`, 16 B a task, growing with the entries over `chunk_entries`). `decode_all` has no product caller (only tests), so its pieces are not a holder. A thread's stack is in the reserve's part of a thread (`docs/ux-contract.md` P-21), not a holder.
- *Loose bounds:* on lj and orkut at 16 threads, runs reserve 0.65–0.66 of the bound for components and 0.59–0.67 for k-core (PR #249 corpus). A budget between the need and the bound is refused.
- *No bound:* strong components hold the (node, source) pairs their searches find, up to nodes × sources (`crates/everygraph-kernels/src/scc.rs`; cliff C14). Their plan says it is not a bound (`Plan::bounded`); the refusal names no smallest budget (PR #305).
- After {{#f1-01-engine-registry}}, these bounds are the counted work of each registry entry (state bytes per node and per entry per holder).

**Design.** Neo4j GDS estimates memory per algorithm from node and relationship counts and refuses before running; ours is the same, exact where possible.

**Scope**
- [ ] `Cost::lists` counts `readers` with an in-lists factor no plan reads (only `streamed` reads it, and a call with in-lists never streams): drop the factor or stream such calls (review of PR #816)
- [ ] `MultiHops::levels` and the task list of `EdgeMap::new` are reserved in the ledger, or bounded by a size below 1 MiB that the process's part of the reserve holds (ADR 0035, decision 1); a heap test with the counting allocator on a path and on a graph of many tasks
- [x] `components::number` in memory that does not grow with the component count (PR #596: `components.rs::number` writes the roots and the size counts into the numbers' array; its holder is exact, `exact_holders_equal_what_runs_reserve`).
- [x] k-core's buckets and frontiers bounded by what they hold together, not each by every node (PRs #595, #662 and #706: `kcore/entry.rs` has one exact holder, "degrees, cores, frontier and buckets", `8n + (Buckets::NODE_SETS + 3) · node_set`).
- [ ] The `decoding` and `result` stages count the page rounding of the raw copy's two arrays (at most 2·(page−1) bytes), and the rounding test `a_plan_counts_the_pages_its_arrays_are_rounded_to` runs the raw tier too. Today 80 of 118 forced-raw runs under 64 KiB pages exceed the `decoding` stage's own figure, and with `after` = 8 MiB the caller's rows were refused after the run in 7 of 59; no run passed its plan's budget, and only a forced tier builds the copy (the Fable review of PR #865)
- [ ] Strong components bounded: the pairs a round can hold, or a round cut to what the budget leaves, so their plan is bounded, the refusal names a smallest budget, and that budget runs.
- [ ] The scratch pool `Mutex<Vec<W>>` of `edge_map` is reserved or bounded: it grows with the threads
- [x] Triangles on a directed graph (the projection and `use_direction=True`): the bound charges 4 or 5 bytes per out-entry, but the forward entries are pairs, so on a fully reciprocal graph it is up to 2× the use (review of PR #638, NIT 7). Tighten it from a count known before the run, or state it in the entry's doc (moved from {{#f2-29-tight-registry-bounds}}, closed with this box open). — moved to `plan/LATER.md`: no count known before the run tells a reciprocal graph apart; the entry's doc says so (PR #918)
- [ ] Triangles' oriented lists, k-core's long lists and strong components' pairs get a checkpoint in their registry entries, and the planner's own holders (`partial values`, `read buffers`, `page rounding`) get a `least` for `explain` ({{#f1-36-planner-v2-leftovers}}, leftover 5b; first given to {{#f2-29-tight-registry-bounds}}, closed)

**Acceptance criteria**
- [x] k-core's entry counts its buckets as `Buckets::NODE_SETS` node sets (PR #662).
- [ ] SSSP's entry, when {{#f2-07-expose-kernels}} adds it, declares the same bound, so a tight budget refuses before the work.
- [ ] The pairs of strong components spill: their registry holder (`crates/everygraph-kernels/src/scc/entry.rs`, `pairs found`, `unknown` today) becomes elastic (`Holder::elastic`: least, most, scratch), with its least, its most and its scratch (ADR 0032), and the pairs beyond what the budget leaves go to scratch, so a run never exceeds its budget whatever the graph's structure. The entry then becomes `stable`. The check of `tests/planner/` (`check_against`) then compares a run with the plan's peak plus what spillable holders take beyond their least (`Plan::high_bytes`), since a spilling run at a large budget takes up to its most.
- [ ] The planner counts each kernel's own accumulator per reduction block (`size_of` the largest, or a holder per kernel): it counts 8 B a block, while SCC's `First(u64, u32)` is 16 B, so SCC's plan is below what it reserves on a graph near `blocks(n)` (review of PR #717)
- [ ] Leiden's `take` (`crates/everygraph-community/src/level/`) reserves what its buffers hold (about 8 B per id plus 24 B per 1,024 ids), not 16 B per id: the frontier's reservation halves, and the mutant `*` → `+` at that line is then killed by the heap test (PR #766)
- [x] Leiden's fast mode holds no memory outside its plan: the nightly no-OOM suite (PR #570's run, `bench/results/no-oom/exploratory/`) finds `leidenfast/mapped` on the random graph at 2^22 nodes 34–46 MB above its ledger and OOM-killed at 1.0 × its peak, on `main` too. The holder is found with the counting allocator and reserved or bounded; the nightly cell passes. (from {{#f3-01-leiden-registry}}: `communities` is in the registry, so F2's no-OOM guarantee covers it) — moved: the cause is glibc's per-thread cache of freed small blocks, not Leiden (same untracked heap in both modes; PR #918's lane), {{#f2-66-freed-small-blocks-held}}
- [ ] The first registry entry with a checkpoint and a holder of no bound (strong components' pairs) names, at its checkpoint, the smallest budget over every thread count, not only the run's threads, and for a forced stream not the refused run's read window (from {{#f1-36-planner-v2-leftovers}}, 5b)
- [ ] Before the first checkpoint entry: memtest's `Ledger` (`crates/everygraph-memtest/src/ledger.rs`) forwards `trim_claim` to the budget it wraps, as the test's `Watch` does, or a measured checkpoint run loses its trim without a sign; and `docs/ux-contract.md` says that a call with no bound and a checkpoint drops at admission what its run does not read (ADR 0031) (final check of PR #656, from {{#f1-36-planner-v2-leftovers}})
- [ ] `edge_map`'s `MAX_TASKS` = 4,096 costs no time above 2^28 entries: an interleaved A/B on an idle host or the matrix's large cells (twitter-2010, com-friendster) (exploratory A/B at load 40–200 inconclusive, ratios 0.85–1.38, same result hash; the review of PR #918)

**Depends on** {{#f1-01-engine-registry}}, {{#f1-07-planner-v2}}
