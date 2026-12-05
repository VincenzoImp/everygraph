---
title: Each registry bound within a small factor of what the run really holds
milestone: F1 · Foundations
labels: type:feature, area:algorithms, P0, risk:medium, size:M
---
**Goal.** The smallest budget a plan names is close to what the run needs, so a user is not asked for memory the run never uses.

**Context.** The review of PR #578 ({{#f1-07-planner-v2}}) ran 58 Python calls on 11 graphs at the smallest budget their plans name, under `MemoryMax` equal to it: none was refused or killed, so the bounds are safe. But the holders (less the reserve) over the ledger's peak were: pagerank and degrees 1.00–1.07×, components 1.4–1.7×, kcore 1.3–2.0×, bfs 1.9–2.3×, communities up to 3.95× (exploratory; europe-osm bfs names 1.78 GB and peaks at 0.89 GB). These are the registry entries' upper bounds (`work` in each `entry.rs`). Leiden's own overestimate is {{#m4-19-leiden-thread-budget}}'s and {{#m4-04-ooc-leiden}}'s.

**Design.** Kernel state of a fixed capacity, filled by count-then-fill, as Neo4j GDS sizes its arrays per node (the design review of the planner, `docs/research/planner-review-2026-12/review.md` § 1.1). The loose bounds today are growable containers: BFS declares 32 bytes a node, 24 of them for the doubling of a `SegVec` (`traversal/entry.rs`), and k-core 36 bytes of doubling vectors. Every node enters one level once, so one array of n node ids, filled by count-then-fill, holds all the frontiers of BFS and of k-core: about 12 bytes a node (the review's proposal from reading, not a measurement). The measured 1.9–2.3× of BFS is the case to fix. This is kernel work: it touches the kernels and their `entry.rs`, not `planner/`, so it runs in parallel with {{#f1-07-planner-v2}}, and the plan's regime and thread choice stop inheriting the overestimate.

For the other entries, find which holder is far above its use (the counting allocator per holder, on graphs of each family), and tighten it with a count known before the run (the graph statistics of `.stats`, the result hints), never a constant from one graph. An `upper` holder stays a true upper bound: the no-OOM suite and the oracle corpus check it.

**Acceptance criteria**
- [x] BFS and k-core keep their frontiers in one array of n node ids filled by count-then-fill; their holders are exact (PRs #592, #595; `exact_holders_equal_what_runs_reserve`).
- [x] Per entry and family, named smallest budget over ledger peak, before and after, in the PR (exploratory): every entry on six graphs at 1 and 16 threads, in the components slice's pull request.
- [x] No call refused or killed at its named budget on the oracle corpus and the real graphs of the review of PR #578: `bfs`, `kcore`, `components`, `pagerank` and `degrees` on its 11 graphs and rmat-20-a570, at 1 and 16 threads, each under `MemoryMax` equal to its named budget: 120 of 120 ran (exploratory, the components slice).
- [ ] Triangles on a directed graph (the projection and `use_direction=True`): the bound charges 4 or 5 bytes per out-entry, but the forward entries are pairs, so on a fully reciprocal graph it is up to 2× the use (review of PR #638, NIT 7). Tighten it from a count known before the run, or state it in the entry's doc.

**Done** (PRs #592, #595 and the components slice): the holders of `bfs`, `kcore` (its state) and `components` are exact; their named budget over the true smallest ledger is in the pull requests.

**Left, for other issues**
- The plan's own holders are now most of what is left above the true smallest budget: `partial values` (on com-livejournal, up to 17.8 MB beside 49 MB of BFS state) and `read buffers` (rmat-20-a570 at 16 threads, up to 9.7 MB), upper bounds with no least in `planner/cost.rs` ({{#f1-07-planner-v2}}'s).
- Leiden's holders (up to 14× at 16 threads, exploratory) are {{#m4-19-leiden-thread-budget}}'s and {{#m4-04-ooc-leiden}}'s; their least stays 0.
- `exact_holders_equal_what_runs_reserve` checks the exact holders at 1 thread and skips plans that build the undirected projection; at more threads and with the projection they are checked only as part of the plan's bound.
- Witness graphs for the `upper` holders left (the planner review, § 4.2): k-core's `hubs to sample` reaches its bound only on a clique of 20,001 nodes (4 × 10^8 entries); k-core's `long lists`, SCC's per-node state and Leiden's five have none yet.

**Depends on** {{#f1-01-engine-registry}}

**Before the first checkpoint entry** (final check of PR #656): memtest's `Ledger` (`crates/everygraph-memtest/src/ledger.rs`) forwards `trim_claim` to the budget it wraps, as the test's `Watch` does, or a measured checkpoint run loses its trim without a sign; `docs/ux-contract.md` says a later call drops a kept representation only when it needs the room, but a call with no bound and a checkpoint now drops what its run does not read at admission (ADR 0031): the contract says so.
