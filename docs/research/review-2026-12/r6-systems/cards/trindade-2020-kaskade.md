---
id: trindade-2020-kaskade
title: "Kaskade: Graph Views for Efficient Graph Analytics"
authors: Joana M. F. da Trindade, Konstantinos Karanasos, Carlo Curino, Samuel Madden, Julian Shun
year: 2020
venue: ICDE 2020
arxiv: 1906.05162
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1906.05162.pdf sha256:cd20e42e2e17a5f7efd945503d73157112cbdaf576238d419cb049c36e214f31
record: arXiv:1906.05162
read: partial
read_parts: [§ V-A, V-B]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**How it works.** View size = number of k-hop paths, estimated as n · deg_α^k with α the 50th-95th percentile out-degree (α = 100 is "a very loose upper bound"); creation cost proportional to size (I/O dominates); selection is a 0-1 knapsack under a space budget, value = (query cost / rewritten cost) / creation cost. Up to 50× on its workloads (Neo4j 3.2, 28 cores).

**Takeaways.** The form of m7-04's planner rule: passes × time saved per pass against build time, under the budget, with size from degree percentiles.

**Safe claims and do-not-claim.** Safe: "Kaskade selects views by a knapsack under a space budget (§ V-B)". Do not quote the 50× outside its setting.

**Citation leads.** Graphsurge (r9).

**Decision proposed.** adopt the rule's form in m7-04 (constants from our crossover grid).
