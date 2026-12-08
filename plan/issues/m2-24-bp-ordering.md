---
title: Node orders as a compaction step: BP, hierarchy DFS and BFS, judged by log gap and packing factor
milestone: 0.x · Scale
labels: type:feature, area:format, P2, risk:medium, size:M, later
---
**Why.** The literature's best ordering for compression is recursive graph bisection (BP; Dhulipala et al., KDD 2016). Our storage keeps the input order only (`docs/research/sota-storage.md` § 3 D4, challenge 1). The gains depend on the input order: the paper's −46% on Twitter is against a natural order of 21.56 BV bits, while our twitter-sym gains −8.3% (r5 T13, `docs/research/review-2026-12/r5-storage/synthesis.md`).

BP is too slow for the ingest path: 149 min on Twitter-sym in the paper. Mackenzie et al.'s often-quoted 3.7× is an inverted-index number (CC-News, 95 → 26 min); on graphs their faster settings give 2.7× on LiveJournal at 4% worse log gap, and a level-synchronized BP gives the same order as the recursive one, faster (r5 T13). Promise 1 forbids BP in ingest, so it is an opt-in rewrite of the topology outside the ingest (`compact --order`).

Cheap orders repay faster but are not general: DBG breaks even after 1.9–4.4 PageRank iterations, yet degree orders ran slower than the input order in coarse static partitions (GPOP, Ligra) and were negative on pokec and LiveJournal; whether a degree order helps depends on the packing factor (r5 T9, T14). A BFS order is among the cheapest to repay (r5 T14).

**Scope**
- [ ] BP with a fixed seed, a fixed depth (log n − 5) and an iteration cap; parallel by subtree, each split seeded and ties broken by id. The output is then the same at any thread count, which the BP paper does not claim; it follows from the independent subproblems (the review's inference) and is tested here
- [ ] A budgeted rewrite: graph in RAM under the accountant, refused with the minimum budget otherwise; time bounded by depth × iterations × m
- [ ] A renumbering permutes the id dictionary as well (D8's rank bitmap for integer keys becomes a 4-byte permutation) and keeps graph order (`docs/api-sketch.md` § 2.2): results are still ordered and tie-broken by the original keys ({{#m2-07-id-mapping}})
- [ ] Leiden's visiting order after a rewrite stays a fixed function of the graph and the seed, never of the budget (D15, `design/DECISIONS.md` "What 'repeatable' promises")
- [ ] The encoder's locality score ({{#m1-09-hierarchy-order}}) and the packing factor, both from the graph statistics ({{#f1-05-graph-stats}}), tell the user, and `explain()`, when a reorder is worth offering
- [ ] A BFS order as a third, cheap candidate beside BP and the hierarchy DFS; the level-synchronized form of BP

**Acceptance**
- Identical output bytes at 1, 4 and 16 threads and at two budgets
- On the graphs of {{#m1-09-hierarchy-order}}, bits/entry and reorder time reported against that experiment's prototype
- Never run by the ingest unless asked for

**Decided after m1-09 (#23, PR #241, exploratory, `9f0476a5d069:lab/m1-09-hierarchy-order/results/README.md`).** The default storage order stays the input order; random ids are never used. `compact --order` offers two orders: the Leiden-hierarchy DFS (−12% to −17% bits on lj, orkut, Friendster; +8% to +12% on twitter-sym, whose input ids are already good) and seeded BP (−8% to −16%, the only one that helps twitter-sym; 74 s lj, 282 s orkut, 9,714 s twitter-sym — budget its time, the top levels dominate). Each is applied only when its log-gap cost is lower than the input's (log-gap cost correlates 0.998–1.000 with our bits). Never inside the ingest. Judge BP against the hierarchy DFS, not the input order.

**Pointers.** `docs/research/sota-storage.md` § 2 (ordering table), § 4 challenge 1, § 5; Mackenzie, Petri, Moffat, SIGIR 2021.

**Depends on** {{#m1-09-hierarchy-order}}, {{#m2-08-csr-build}}, {{#f1-05-graph-stats}}
