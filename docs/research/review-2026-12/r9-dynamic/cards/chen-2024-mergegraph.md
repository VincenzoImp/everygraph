---
id: chen-2024-mergegraph
title: "Enabling Window-Based Monotonic Graph Analytics with Reusable Transitional Results for Pattern-Consistent Queries (MergeGraph)"
authors: Zheng Chen, Feng Zhang, Yang Chen, Xiaokun Fang, Guanyu Feng, Xiaowei Zhu, Wenguang Chen, Xiaoyong Du
year: 2024
venue: PVLDB 17(11) 2024, pp. 3003–3016
doi: 10.14778/3681954.3681979
record: crossref:10.14778/3681954.3681979
fulltext: https://www.vldb.org/pvldb/vol17/p3003-zhang.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2024-zhang-window-monotonic.pdf sha256:bc70dc6378b34e351d5828b012969f0d46697bf79b8e239fadde0c579ed80519
code: none checked
read: partial
read_parts: [abstract, §1 (Alipay slices, merge cost, three insights), merge-continue-compute model overview]
retrieved: 2026-11-30
area: r9-dynamic
cites: [feng-2021-risgraph]
cited_by: []
---
**Problem and contract.** Monotone graph queries over time windows of a graph stored as
time slices (Alipay: hundreds of millions of transactions a day), where windows recur in
regular patterns.

**How it works.** When a slice is imported, compute *transitional results* for it (the
monotone query's partial result on the slice alone); a window query merges the
transitional results of its slices and continues the computation ("merge-continue-
compute"), instead of merging the slices' graph structure and computing from scratch.
The window's graph is never materialized (§1).

**Results, with their conditions.** Merging graph structure took 72.66% of a window
query over 32 Stack Overflow slices; streaming systems were 8.74× slower than static
recomputation when an update is as large as a slice; MergeGraph averages 11.30× over the
best earlier methods on four applications and seven datasets (§1, abstract).

**Limits.** Monotone queries; patterns of windows known in advance.

**Takeaways for Everygraph.**
- *Per-run partial results computed at append time* are the natural incremental unit
  for a file of segments: a segment could carry, as a result section keyed by the run's
  content, its WCC forest, its degree and event counts, its time histogram. As-of and
  window queries then merge partials. This needs nothing reserved now: result keys are
  free parameters (eg-container § 6), and a run-scoped key can name the run's section
  hashes. Record it as the preferred design for m7-05/m9-04 "many windows".
- Evidence that a large append is better handled by recompute (8.74×) than by a
  streaming system, matching m9-04's "recompute otherwise".

**Safe claims and do-not-claim.** Safe: "Per-slice transitional results merged per window
gave 11.30× on average over earlier methods (MergeGraph, PVLDB 2024)." Do not extend to
non-monotone queries.

**Citation leads.** Tegra; Graphsurge; sliding-window aggregation.

**Decision proposed.** adopt as the design direction for many windows (after 0.1).
