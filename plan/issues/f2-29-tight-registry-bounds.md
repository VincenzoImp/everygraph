---
title: Each registry bound within a small factor of what the run really holds
milestone: F2 · Engine on every machine
labels: type:feature, area:algorithms, P1, risk:medium, size:M
---
**Goal.** The smallest budget a plan names is close to what the run needs, so a user is not asked for memory the run never uses.

**Context.** The review of PR #578 ({{#f1-07-planner-v2}}) ran 58 Python calls on 11 graphs at the smallest budget their plans name, under `MemoryMax` equal to it: none was refused or killed, so the bounds are safe. But the holders (less the reserve) over the ledger's peak were: pagerank and degrees 1.00–1.07×, components 1.4–1.7×, kcore 1.3–2.0×, bfs 1.9–2.3×, communities up to 3.95× (exploratory; europe-osm bfs names 1.78 GB and peaks at 0.89 GB). These are the registry entries' upper bounds (`work` in each `entry.rs`). Leiden's own overestimate is {{#m4-19-leiden-thread-budget}}'s and {{#m4-04-ooc-leiden}}'s.

**Design.** For each entry, find which holder is far above its use (the counting allocator per holder, on graphs of each family), and tighten it with a count known before the run (the graph statistics of `.stats`, the result hints), never a constant from one graph. An `upper` holder stays a true upper bound: the no-OOM suite and the oracle corpus check it.

**Acceptance criteria**
- [ ] Per entry and family, named smallest budget over ledger peak, before and after, in the PR (exploratory).
- [ ] No call refused or killed at its named budget on the oracle corpus and the real graphs of the review of PR #578.

**Depends on** {{#f1-07-planner-v2}}
