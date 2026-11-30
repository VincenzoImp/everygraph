---
id: mcconnell-2011-certifying
title: Certifying Algorithms
authors: R. M. McConnell, K. Mehlhorn, S. Näher, P. Schweitzer
year: 2011
venue: Computer Science Review 5(2)
doi: 10.1016/j.cosrev.2010.09.009
record: crossref:10.1016/j.cosrev.2010.09.009
fulltext: https://people.mpi-inf.mpg.de/~mehlhorn/ftp/CertifyingAlgorithms.pdf (authors' preprint, Aug. 2010)
local: /home/tux/graphlab/papers/r7-trust/2011-mcconnell-certifying.pdf sha256:847e8cb6ff8d0cb9b80503a67da15de93a04e1e65a6af235432e806e60b412c3
read: partial
read_parts: [abstract, contents, §1, §2.1–2.5 (bipartite, components, shortest-path trees incl. Fig. 4, matching), §3 (program failures), §5.3–5.8 (weakly certifying, efficiency, objection), §6 (checkers), §7 (advantages), §9.7–9.8 (numerical algorithms, guide to literature), §10.1 (Monte Carlo), §15; not read: §2.6, §4, §5.1–5.2, §8, §9.1–9.6, §10.2–14 (other problems: planarity, LP duality, convex hulls, matrices, cycle bases, verification)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** A certifying algorithm returns, with its output y, a witness w
such that a simple checker can confirm that y is correct for input x, without trusting the
algorithm. Checkers should be correct, about linear time, and logically simple (§ 6).

**How it works (graph cases read).**
- Bipartiteness (§ 2.1): a 2-colouring, or an odd cycle.
- Connected components (§ 2.2): per vertex (component number i, rank j within it) such
  that every vertex except one per component has a lower-ranked neighbour in the same
  component; check each edge joins equal component numbers, and that exactly one vertex per
  component is "unmarked". This proves both "not over-merged" and "not over-split".
- Shortest-path trees (§ 2.4): D(s) = 0; D(v) ≤ D(u) + c(u, v) for every edge; every v ≠ s
  has a justifying edge with equality. **Valid only for positive costs.** With zero-cost
  edges, Fig. 4 gives a wrong D (all 0 on a zero-cost cycle not reachable at cost 0) that
  passes; the fix is an integer k(v) with k(u) < k(v) along every zero-cost justifying edge.
- Maximum matching (§ 2.5): an odd-set cover (Edmonds); planarity (§ 2.6): an embedding or
  a Kuratowski subgraph. LEDA 2.0's planarity test was wrong for planar graphs (§ 3).

**Results, with their conditions.** A position paper and survey; no experiments. The
evidence is the LEDA experience and the program-failure list (§ 3).

**Limits.** Certificates must be produced by the algorithm, which costs output space and
code. Floating-point outputs (PageRank, closeness) have no exact certificate; only residual
bounds (§ 9.7, not read in detail).

**Takeaways for Everygraph.** Our invariant checks (`crates/everygraph-oracle/src/
invariants.rs`) look like certificates but are weaker in three places, checked against the
code on 2026-11-30:
1. **SSSP** (`sssp`, l. 515–544) checks exactly § 2.4's three conditions, with a tolerance.
   Zero weights are allowed and "cost nothing on a path" (`docs/spec/graph-semantics.md`
   l. 341). So an output that under-reports distances on a zero-weight cycle passes
   (Fig. 4). With the tolerance, a cycle of weights below the tolerance can do the same.
   Fix: the kernel returns its parent pointers (or hop counts) and the checker requires
   hops(parent) < hops(v); or the checker follows parents to the source.
2. **WCC** (l. 97–106: labels are smallest ids, and constant along edges) accepts an
   **over-merged** output: two components with one label pass. Fix: § 2.2's certificate
   (a parent or rank per node), or a union-find recount in the checker.
3. **Core numbers** (`cores`, l. 546–565: core ≤ degree, and at least k neighbours with
   core ≥ k) prove only a lower bound: an all-zero output passes. Fix: a peeling order as
   witness (each node has at most k(v) neighbours later in the order, k non-decreasing
   along it), or the h-index fixed-point iteration from degrees in the checker.
Where it matters: wherever the invariants are the only check — graphs above the Python
references (tier 2 and larger, the LDBC profile aside) and the memtest and regime runs.
On tier 1, the in-process references and Python references catch these outputs already.
Cost: about 100 lines; witnesses add one u32 per node to the kernel outputs (optional,
test-only). Cheapest test: feed each checker the three wrong outputs above; all three
must fail. Today they pass (inference from the code; not run).

**Safe claims and do-not-claim.** Safe: "for positive weights, three local conditions
certify a shortest-path tree; zero weights need a stronger witness." Do not call our
invariants certificates until the three gaps are closed.

**Citation leads.** Mehlhorn–Näher LEDA book (1999); Alkassar et al. "Verification of
certifying computations" (CAV 2011); Montresor et al. (k-core by local h-index, 2013);
Lü et al. Nature Comms 2016 (h-index and coreness).

**Decision proposed.** adopt — close the three checker gaps; small, and it makes the
large-graph runs self-checking.

**Round 2 (2026-11-30), wider partial read.** The unread sections treat problems we do
not compute (planarity, convex hulls, linear systems, cycle bases) or the theory of
verification; T2 rests on §2.2 and §2.4, which were read, and on our own code (checked
again on main 165e8b75: `invariants.rs` l. 97–106, 515–544, 546–565 unchanged). Added
from §5.4: "for some problems, e.g., testing bipartiteness, maximum flow, matchings ... the
cost of checking the witness is negligible"; certification of planarity costs 2–10×.
§9.8: "a spanning tree certifies connectivity", which is the witness proposed for WCC.
§10.1: Monte Carlo algorithms resist deterministic certification: for randomized
heuristics such as Leiden there is no witness of optimality, only structural checks.
