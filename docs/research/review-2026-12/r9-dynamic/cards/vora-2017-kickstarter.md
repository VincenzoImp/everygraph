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
read: full
read_parts: [all sections §1–§6, Tables 1–7, Figures 8–12 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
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

**Full read (2026-11-30, continuation round).** The parts not read before (§ 3.1 overview, § 3.3.1–3.3.2
dependence trees and safe values, § 3.4 trimming for performance, § 3.5 safety proof, § 4
evaluation including Tables 2–7 and Figures 8–12, § 5 related work, § 6) were read now;
with the earlier parts the paper is read in full. New points: (1) *Insertions need no
state and no trimming*: "the approximation maintained in the presence of edge additions
is always recoverable", so continuing from the old values on the grown graph gives the
correct result (§ 3.1). This is the exact source for synthesis § 5 row 2 (continue
from the stored result after an append). (2) *The cost of being ready for deletions*:
always-on dependence tracking (a parent per vertex plus its tree level) added 13% to
query time on an insert-only stream (§ 4.6, Fig. 12b). For Everygraph, a parent column
is optional and only pays when retractions exist (R6), so it should not be stored by
default. (3) *Safety rests on a single-parent selection*: every monotone kernel listed
(reachability, BFS, SSSP, CC, widest path, MST, facility location) selects one incoming
edge per value; trimming uses tree levels as a conservative cycle test (§ 3.3, Theorem
3.1). (4) Results: value-dependence trimming was 17.7× (SSWP) and 10× (CC) faster than
resetting all impacted vertices, and 23.7× (SSSP) and 8.5× (BFS) faster than Tornado
(§ 4.2–4.3). Setup: ASPIRE on a 16-node EC2 cluster, 8 cores and 16 GB per node; 50% of
edges loaded first, then 100K updates per query with 30% deletions (§ 4.1). CC resets
up to 25.9M vertices without value dependences, because component labels spread through
fat dependence trees (§ 4.4). Takeaways stand.

**Decision proposed.** adopt the insertion-only rule as evidence; defer deletions.
