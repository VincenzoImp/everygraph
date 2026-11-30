---
id: vora-2017-kickstarter
title: "KickStarter: Fast and Accurate Computations on Streaming Graphs via Trimmed Approximations"
authors: Keval Vora, Rajiv Gupta, Guoqing Xu
year: 2017
venue: ASPLOS 2017
doi: 10.1145/3037697.3037748 (proceedings); Crossref lists the SIGPLAN Notices copy as 10.1145/3093336.3037748
record: crossref:10.1145/3093336.3037748
fulltext: https://www.cs.sfu.ca/~keval/contents/papers/kickstarter-asplos17.pdf (author page)
local: /home/tux/graphlab/papers/r9-dynamic/2017-vora-kickstarter.pdf sha256:d34a5de58d1f161c64641ccbba5d62c6a091f1d456065e74f0441831bcd2e5df
code: none found in this pass
read: partial
read_parts: [abstract, §1, §2 (problems with deletions), §3.2 tagging, §3.3 dependence trees and Theorem 3.1 statement, §4.1–4.3 setup and Table 4 text]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [mariappan-2019-graphbolt, feng-2021-risgraph]
---
**Problem and contract.** Keep the results of monotone path algorithms (SSSP, BFS,
SSWP, connected components, and others in Table 1, all with min/max selection
aggregations) correct under a stream of edge insertions *and deletions*.

**How it works.** With insertions only, the old value is between the initial value and
the new fixed point, so continuing from it is correct and fast (Fig. 1(a), §1). A deletion
can leave a value that is "better" than any path that still exists, and the computation
then stabilises at a wrong value (Fig. 1(b), §2; also CC with cycles). KickStarter trims:
(1) tag-and-reset propagates a bit from the deleted edge's target and resets tagged
vertices; (2) value dependence trees record, per vertex, the edge that gave it its value
and its level; on a deletion only the subtree below the cut is reset to a safe value from
other in-neighbours (§3.2–3.3, Theorem 3.1). The state is O(|V|): one parent and one
level per vertex.

**Results, with their conditions.** 16-node EC2 cluster, 8 cores and 16 GB each (§4.1);
50% of edges loaded, then 100K updates with 30% deletions per query (§4.1). Dependence
trees (VAD) are 17.7× (SSWP) and 10× (CC) faster than full reset on average (Table 4
text, §4.3); overall 8.5–23.7× over the Tornado-style baseline (abstract).

**Limits.** Monotone selection algorithms only. Distributed setting; not comparable to a
single machine.

**Takeaways for Everygraph.**
- *Under appends only, monotone kernels are exactly incremental with no extra state*:
  BFS levels, SSSP with non-negative weights, reachability and WCC labels (min-id) can
  continue from the stored result. The fixed point is unique, so the result equals a
  fresh run, bit for bit for integer outputs. This supports m9-04's "incremental where
  cheap" for those kernels and m7-05's as-of sweep.
- *Deletions need a parent per vertex.* If retraction runs are ever built, the stored
  BFS/SSSP result must keep its parent column (BFS already returns `parent`,
  api-sketch § 2.12). Note this as a condition in m9-04's retraction reservation.

**Safe claims and do-not-claim.** Safe: "For monotone min/max path algorithms, insertions
never invalidate the old values; deletions can, and a per-vertex dependence parent
suffices to repair them." Do not claim KickStarter's speed-ups for a single machine.

**Citation leads.** Tornado (SIGMOD 2016); GraphIn; RisGraph (single-machine,
per-update); Tripoline (triangle-inequality incremental queries).

**Decision proposed.** adopt the insertion-only rule as evidence; defer deletions.
