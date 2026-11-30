---
id: mariappan-2019-graphbolt
title: "GraphBolt: Dependency-Driven Synchronous Processing of Streaming Graphs"
authors: Mugilan Mariappan, Keval Vora
year: 2019
venue: EuroSys 2019
doi: 10.1145/3302424.3303974
record: crossref:10.1145/3302424.3303974
fulltext: https://www.cs.sfu.ca/~keval/contents/papers/graphbolt-eurosys19.pdf (author page)
local: /home/tux/graphlab/papers/r9-dynamic/2019-mariappan-graphbolt.pdf sha256:6914edd93f2d5ef9610e021aa5301f6abb364bb4f71de42e2afc65f45aa8f955
code: https://github.com/pdclab/graphbolt [MIT, checked through the GitHub API] (not cloned)
read: full
read_parts: [§1–§4 incl. Theorem 4.1 statement, Algorithms 1–2, §5.1 setup, §5.2 Table 5 text]
retrieved: 2026-11-30
area: r9-dynamic
cites: [vora-2017-kickstarter, mcsherry-2013-differential]
cited_by: [mariappan-2021-dzig, gong-2021-ingress]
---
**Problem and contract.** Update the result of an iterative synchronous (BSP) algorithm
— PageRank, belief propagation, CoEM, collaborative filtering, label propagation,
triangle counting — after a batch of edge insertions and deletions, so that the result
equals what BSP would produce on the new graph for the same number of iterations.

**How it works.** Reusing the old fixed point as a warm start gives wrong values for
non-monotone algorithms: Table 1 shows 1.6 M vertices with relative error above a
threshold after a stream of updates (§2.2). GraphBolt instead records, per vertex and
iteration, the *aggregated* input value g_i(v) (not per-edge contributions), which cuts
the tracked state from O(|E|·t) to O(|V|·t) for t iterations (§3.2). After a mutation it
replays iterations: for each iteration it `retract`s the old contributions of deleted or
changed edges and `propagate`s new ones into g_i, then recomputes the vertex values
(Algorithm 2, §4.2). Horizontal pruning stops tracking after some iteration; vertical
pruning drops values that stopped changing; past the tracked iterations it falls back to
plain change propagation ("hybrid execution", §3.2–4.2). Theorem 4.1 states that each
refined g_i^T uses the correct previous values; the proof is omitted.

**Results, with their conditions.** System A: 32 cores, 231 GB; System B (r5.24xlarge):
96 cores, 748 GB (Table 3). 50% of edges loaded, the rest streamed with mixed deletions;
10 iterations (5 on Yahoo) (§5.1). GraphBolt beats GB-Reset (same engine, restart) by
1.2–32× depending on algorithm and graph (Table 5, e.g. BP on Twitter 10.48–14.39×), with
1K–100K mutations per batch. Correctness was "validated … by comparing final results"
(§5.1); the paper does not say whether the comparison was exact or within a tolerance.

**Limits.** The equivalence holds in exact arithmetic: retract-then-propagate in floating
point does not give the same bits as a fresh sum in a fixed order. Memory grows with
iterations × vertices that change. Fixed iteration counts only; convergence-based stops
are outside the theorem.

**Takeaways for Everygraph.**
- *A result can be "incrementally exact" only for fixed-iteration BSP and exact
  arithmetic.* For floating-point kernels, Everygraph's bit-identity promise and
  GraphBolt-style refinement conflict, unless the per-iteration aggregates are kept in
  integer or fixed point (m4-02 weights resolution) or the update re-sums the touched
  vertices' inputs in canonical order (cost: re-reading those lists). Record this as a
  rule for m9-04: an incrementally updated float result is a different result kind (keyed
  by its batch history), unless it is recomputed in canonical order.
- *The state an updatable result needs* is per-iteration per-vertex aggregates, O(|V|·t)
  values before pruning. For PageRank on Friendster at 20 iterations in f64 that is
  65.6 M × 20 × 8 B ≈ 10.5 GB (arithmetic, not measured) — far more than the result
  (0.5 GB). Not worth storing in `.eg` by default; at most a planner option.
- Nothing must be reserved in the format for this now; a stored result's provenance
  only needs to say which graph identity and which batch history it reflects (see
  synthesis, identity rules).

**Safe claims and do-not-claim.** Safe: "GraphBolt keeps per-iteration vertex
aggregates (O(|V|·t)) to give BSP-equivalent incremental results." Do not claim:
"GraphBolt's incremental results are bit-identical to recomputation" (not stated; false
in floating point in general).

**Citation leads.** DZiG (sparsity); KickStarter; Differential Dataflow comparison
(§5); GraphIn; Ingress (automates the choice of memoization).

**Decision proposed.** defer (research only); adopt the rule on exactness above.
