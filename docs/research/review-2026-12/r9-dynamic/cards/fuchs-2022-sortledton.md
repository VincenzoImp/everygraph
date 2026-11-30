---
id: fuchs-2022-sortledton
title: "Sortledton: a Universal, Transactional Graph Data Structure"
authors: Per Fuchs, Domagoj Margan, Jana Giceva
year: 2022
venue: PVLDB 15(6) 2022, pp. 1173–1186
doi: 10.14778/3514061.3514065
record: crossref:10.14778/3514061.3514065
fulltext: https://www.vldb.org/pvldb/vol15/p1173-fuchs.pdf
local: /home/tux/graphlab/papers/dynamic/2022-fuchs-sortledton.pdf sha256:b4cf3b014be787cbee34ce34de99c20fcf902ca2e95869df51d2e375766f755d
code: https://github.com/PerFuchs/gfe_driver [GPL-3.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, §3 access-pattern study (block size ≥ 256), memory table, §5 MVCC and garbage collection]
retrieved: 2026-11-30
area: r9-dynamic
cites: [deleo-2021-teseo, zhu-2020-livegraph]
cited_by: [su-2025-revisiting]
---
**Problem and contract.** One transactional graph structure for analytics, traversals
and pattern matching on a dynamic graph.

**How it works.** Per-vertex sorted neighbour sets in blocks of at least 256 edges
(below that, block size hurts scans; §3), under a skip-list-like index; MVCC versions
per edge; garbage collected by writer threads (§5).

**Results, with their conditions.** 1.22× of CSR on average for common workloads; memory
2.1× of CSR (abstract); millions of transactional updates per second. The memory table
(around line 245 of our text copy) lists com-friendster among the graphs.

**Limits.** Su et al. measured a larger gap in their framework (`su-2025-revisiting`,
Table 5: 13.06 s vs CSR 4.66 s on lj PageRank, single-threaded) and attribute part of
Sortledton's own result to its adaptive indexing and simpler concurrency protocol (§6.1
of that paper). The gap depends on who measures.

**Takeaways for Everygraph.** Two independent measurements of the same structure differ
by more than 2× relative to CSR — a warning for any number Everygraph quotes about
dynamic stores. Use only the comparison in the same harness. No change to the plan.

**Safe claims and do-not-claim.** Safe: "Sortledton reports 1.22× of CSR on average and
2.1× its memory (PVLDB 2022); Su et al. measure 2.8× on lj PageRank single-threaded."
Do not quote either alone.

**Citation leads.** GFE driver (benchmark framework); Teseo; LiveGraph.

**Decision proposed.** reject as a store.
