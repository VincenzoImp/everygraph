---
id: sahu-2021-graphsurge
title: "Graphsurge: Graph Analytics on View Collections Using Differential Computation"
authors: Siddhartha Sahu, Semih Salihoglu
year: 2021
venue: SIGMOD 2021
doi: 10.1145/3448016.3452837
arxiv: 2004.05297
record: crossref:10.1145/3448016.3452837; arxiv:2004.05297
fulltext: https://arxiv.org/abs/2004.05297
local: /home/tux/graphlab/papers/dynamic/2021-sahu-graphsurge.pdf sha256:e3e1d96620cfe7d6d45d3cfd37ed5e83319c19dd0745fb84eb947d39a054198b
code: https://github.com/dsg-uwaterloo/graphsurge [Apache-2.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1 (Stack Overflow example), §3 collection ordering (NP-hardness reduction overview), §4 adaptive splitting, §6 Table 2 discussion (BFS vs PageRank)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [mcsherry-2013-differential]
cited_by: []
---
**Problem and contract.** Run the same analytic on a collection of graph views (for
example yearly windows) using Differential Dataflow, faster than from scratch on each.

**How it works.** Views are defined over an input graph; their edge differences feed
Differential Dataflow (§1–§2). *Collection ordering*: order views to minimize the total
differences between consecutive views — NP-hard, approximated (§3). *Collection
splitting*: at run time, decide per view whether to continue differentially or restart
from scratch (adaptive optimizer, §4).

**Results, with their conditions.** Strongly connected components over 5 years of Stack
Overflow: 431 s from scratch vs 43 s in Graphsurge (§1). On a collection with large
differences, BFS is faster differentially but PageRank faster from scratch, "because
PageRank is a less stable algorithm than BFS": one added edge changes every message of
its source in PageRank, one message in BFS (§6, Table 2 text).

**Limits.** Timely/Differential Dataflow runtime; distributed-capable stack.

**Takeaways for Everygraph.**
- *Per-kernel choice between incremental and from-scratch, decided by the size of the
  difference*: a planner rule for multi-window and as-of sweeps. Monotone kernels
  (BFS, WCC) favour incremental; PageRank favours recomputation unless views are very
  similar. Matches the exactness argument (only monotone kernels are exactly
  incremental) and adds a cost argument.
- Ordering many windows to minimise differences matters only for arbitrary view sets;
  time windows are already ordered.

**Safe claims and do-not-claim.** Safe: "Graphsurge ran SCC over five yearly Stack
Overflow views in 43 s vs 431 s from scratch; PageRank was faster from scratch on
dissimilar views." Do not generalize the 10× beyond that collection.

**Citation leads.** Differential Dataflow; Tegra; CommonGraph.

**Decision proposed.** adopt the planner rule (incremental only for monotone kernels or
small differences) for the m7-05/m9-04 design note.
