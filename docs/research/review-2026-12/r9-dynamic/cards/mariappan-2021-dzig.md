---
id: mariappan-2021-dzig
title: "DZiG: Sparsity-Aware Incremental Processing of Streaming Graphs"
authors: Mugilan Mariappan, Joanna Che, Keval Vora
year: 2021
venue: EuroSys 2021
doi: 10.1145/3447786.3456230
record: crossref:10.1145/3447786.3456230
fulltext: https://www.cs.sfu.ca/~keval/contents/papers/dzig-eurosys21.pdf (author page)
local: /home/tux/graphlab/papers/r9-dynamic/2021-mariappan-dzig.pdf sha256:aa83a37e276a3b3bb564dd6cf3280794175821dd44d5f0c8d6232e22fbe5804c
code: none checked
read: partial
read_parts: [abstract, §1 contributions, §2 problem, §4 DelZero definition and correctness paragraph, §5 dependency tracking]
retrieved: 2026-11-30
area: r9-dynamic
cites: [mariappan-2019-graphbolt, vora-2017-kickstarter]
cited_by: []
---
**Problem and contract.** GraphBolt-style dependency-driven refinement with BSP
guarantees, made efficient when changes are sparse.

**How it works.** It treats a change smaller than a user threshold as a "DelZero" and does
not propagate it, so the refinement keeps the sparsity of convergent iterations; it
switches adaptively to plain change propagation when work becomes very sparse; it uses
dynamic adjacency lists (§1, §4). The paper says plainly that with a float threshold
(1e-2 in its PageRank example), "the values visible to the target vertices … may not be
exactly equivalent to the aggregation values of the source vertices" (§5).

**Results, with their conditions.** Effective up to more than 10 million simultaneous
mutations, faster than GraphBolt, Aspen, GraphOne, LLAMA and Stinger on its benchmarks
(§1 claims; tables not re-checked in this pass).

**Limits.** Equivalence to BSP holds only modulo the DelZero threshold: it is BSP with
selective scheduling, not BSP on the new graph from scratch.

**Takeaways for Everygraph.** Confirms the rule written in
`mariappan-2019-graphbolt`: dependency-driven incremental results of float kernels are
not the from-scratch result. Everygraph should not promise "incremental PageRank equals
fresh PageRank"; at most it can offer a labelled, history-keyed variant.

**Safe claims and do-not-claim.** Safe: "DZiG skips changes below a threshold, so its
results are equivalent to BSP only up to that threshold." Do not claim bit-equivalence.

**Citation leads.** Tornado; GraphBolt; follow-ups by Vora's group (e.g., MEGA, Jetstream).

**Decision proposed.** defer.
