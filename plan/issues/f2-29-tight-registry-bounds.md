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
- [ ] BFS and k-core keep their frontiers in one array of n node ids filled by count-then-fill; their holders are exact.
- [ ] Per entry and family, named smallest budget over ledger peak, before and after, in the PR (exploratory).
- [ ] No call refused or killed at its named budget on the oracle corpus and the real graphs of the review of PR #578.

**Left after the BFS slice**
- K-core: its buckets in vectors that double, and a node's old copies in the buckets it passed through; core numbers copied into the result.
- Components: the numbering's roots and counts by size beside the result (24 bytes a node declared).
- A least for every `upper` holder left: SCC's per-node state has one; k-core's, Leiden's.
- A witness graph for each `upper` holder left, where its use reaches its bound (the planner review, § 4.2).

**Depends on** {{#f1-01-engine-registry}}
