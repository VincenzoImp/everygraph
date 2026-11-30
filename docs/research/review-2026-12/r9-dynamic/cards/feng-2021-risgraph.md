---
id: feng-2021-risgraph
title: "RisGraph: A Real-Time Streaming System for Evolving Graphs to Support Sub-millisecond Per-update Analysis at Millions Ops/s"
authors: Guanyu Feng, Zixuan Ma, Daixuan Li, Shengqi Chen, Xiaowei Zhu, Wentao Han, Wenguang Chen
year: 2021
venue: SIGMOD 2021
doi: 10.1145/3448016.3457263
arxiv: 2004.00803
record: crossref:10.1145/3448016.3457263; unpaywall → arXiv 2004.00803v2
fulltext: https://arxiv.org/pdf/2004.00803
local: /home/tux/graphlab/papers/r9-dynamic/2021-feng-risgraph.pdf sha256:31e9bf7feb357e6cf261fd0ec03c379387739c4f8f4c2b693ef6696b7ad57a2e
code: https://github.com/thu-pacman/RisGraph [Apache-2.0, checked through the GitHub API] (not cloned)
read: full
read_parts: [all sections §1–§9; Tables 3–9 and Fig. 10–14 as text; § 1–§ 6.1 read in pass 1, the rest in the continuation round]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [vora-2017-kickstarter]
cited_by: [yu-2024-lsmgraph]
---
**Problem and contract.** Per-update analysis for monotone algorithms (BFS, SSSP, SSWP,
WCC): after each single edge update, the result of the new version is available, at
millions of updates per second.

**How it works.** Results are kept with a dependency tree (one parent per vertex, as in
KickStarter); a deletion of a tree edge invalidates the subtree (§3). Updates are
classified without scanning: an insertion is *safe* if the new edge cannot give a better
value to its destination than the current one; a deletion is safe if the edge is not on
the dependency tree; everything else is unsafe (§5, Fig. 8). Each epoch applies all
safe updates in parallel, then unsafe ones one at a time. Storage: indexed adjacency
lists (per-vertex arrays plus a hash index for high-degree vertices) and sparse arrays
of results; versions are queryable by `version_id` (`get_value`, `get_parent`, §2).

**Results, with their conditions.** Two dual-socket Xeon Gold 6126 servers (24 cores
each), 576 GB, Optane SSD (§6.1). Graphs up to UK-2007 (3.74 B edges) (Table 3). Over
99.9% of updates finish within 20 ms; "2–4 orders of magnitude" over earlier systems for
per-update analysis; better than KickStarter and Differential Dataflow with batches of up
to 20 M updates (§1). Indexes cost 3.25× the raw data in memory (§4 text, line 697 of
our text copy).

Table 4 ("the proportion of updates which modify the results"): with 10%, 50% or 90%
of the edges preloaded, the share of updates that change BFS, SSSP, SSWP or WCC results
is 0.00–0.13 on most graphs and up to 0.50 (BitCoin, WCC, 10% preloaded).

**Limits.** Monotone algorithms only; in memory; high index memory. A batch is "all safe"
only if every one of its updates is; with a few percent of result-changing updates, a
batch of thousands of edges is almost never all safe.

**Takeaways for Everygraph.**
- *A cheap validity test for stored results.* For monotone results stored with a parent
  column (BFS, SSSP), a batch of insertions whose every edge is "safe" leaves the result
  unchanged, and checking that is O(batch) with random reads of two result values per
  edge. By Table 4 this passes only for small batches; for larger ones, continuing the
  monotone computation from the stored result is the exact and cheap path. So after an append, Everygraph could re-key such a result to the new graph
  identity without recomputing it, when the check passes. This needs the result's
  provenance to name the graph identity it was computed on, and a rule that a result may
  be *carried forward* to a later identity with a record of the check. Proposed as a
  reservation (see synthesis: "carried-forward results").
- Single-update latency is not Everygraph's product; batch epochs are.

**Safe claims and do-not-claim.** Safe: "For monotone algorithms, whether an update can
change the result is decidable from the update's endpoints and the current result
(RisGraph §5)." Do not claim RisGraph's latency numbers for batch workloads.

**Citation leads.** KickStarter; Tripoline; GraphFly; Differential Dataflow baseline;
LiveGraph.

**Full read (2026-11-30, continuation round).** The parts not read before (§ 6.2–§ 6.4, § 7 discussion, § 8
related work, § 9 conclusion) were read now; with the earlier read of § 1–§ 6.1 and
Tables 3–4 the paper is read in full. New points: (1) *Crossover with batch size.*
RisGraph's advantage over KickStarter and Differential Dataflow shrinks as batches grow
and holds only up to about 20M updates; for BFS on Twitter-2010, processing a batch of 2M
updates takes about the time of one full recompute in GraphOne (0.76 s); the authors
conclude that "incremental computing does not always optimize the analyzing performance
when processing large batches" (§ 6.4, Fig. 14). This is direct support for the planner
rule "a large append is better recomputed" and for R2(b)'s limit to small batches.
(2) *Why small affected areas.* Under the assumption that updated edges are uniform
samples of the edge set, the mean number of vertices modified per update is bounded by
about D_T/d (dependency-tree depth over mean degree) (§ 7). Real feeds are not uniform
(new edges attach to new nodes), so this bound is optimistic for append-only feeds.
(3) *Road graphs are much worse*: on the USA road network the throughput falls to 26.7K
ops/s for BFS and 4.10K for SSSP, against millions on power-law graphs (§ 7).
(4) *Memory*: 3.25× the raw edge data for unweighted graphs (16 bytes per edge raw),
3.38× for weighted, mostly indexes plus a transpose (§ 6.3, Table 9). An mmap prototype
on UK-2014 (47.6B edges) ran WCC at 262K safe updates per second (§ 6.3).
(5) *Update split used in the tables*: 90% loaded, the oldest 10% deleted and the latest
10% inserted when timestamps exist (§ 6.1); so Table 4's safe rates are for that
mix, not for append-only feeds. Takeaways unchanged; R2(b) gains the explicit batch-size
limit and E3 must measure the safe rate on an append-only replay.

**Decision proposed.** adopt the safe-update test as a design idea for m9-04's
"incremental where cheap"; reject the system design.
