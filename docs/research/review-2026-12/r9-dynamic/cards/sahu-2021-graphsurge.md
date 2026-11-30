---
id: sahu-2021-graphsurge
title: "Graphsurge: Graph Analytics on View Collections Using Differential Computation"
authors: Siddhartha Sahu, Semih Salihoglu
year: 2021
venue: SIGMOD 2021
doi: 10.1145/3448016.3452837
arxiv: 2004.05297
record: crossref:10.1145/3448016.3452837; arxiv:2004.05297
fulltext: https://arxiv.org/abs/2004.05297
local: /home/tux/graphlab/papers/dynamic/2021-sahu-graphsurge.pdf sha256:e3e1d96620cfe7d6d45d3cfd37ed5e83319c19dd0745fb84eb947d39a054198b
code: https://github.com/dsg-uwaterloo/graphsurge [Apache-2.0, checked through the GitHub API] (not cloned)
read: full
read_parts: [all sections §1–§8, Tables 1–4, Figures 7–10 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [mcsherry-2013-differential]
cited_by: []
---
**Problem and contract.** Run the same analytic on a collection of graph views (for
example yearly windows) using Differential Dataflow, faster than from scratch on each.

**How it works.** Views are defined over an input graph; their edge differences feed
Differential Dataflow (§1–§2). *Collection ordering*: order views to minimize the total
differences between consecutive views — NP-hard, approximated (§4). *Collection
splitting*: at run time, decide per view whether to continue differentially or restart
from scratch (adaptive optimizer, §5).

**Results, with their conditions.** Strongly connected components over 5 years of Stack
Overflow: 431 s from scratch vs 43 s in Graphsurge (§1). On a collection with large
differences, BFS is faster differentially but PageRank faster from scratch, "because
PageRank is a less stable algorithm than BFS": one added edge changes every message of
its source in PageRank, one message in BFS (§5, Table 2 text).

**Limits.** Timely/Differential Dataflow runtime; distributed-capable stack.

**Takeaways for Everygraph.**
- *Per-kernel choice between incremental and from-scratch, decided by the size of the
  difference*: a planner rule for multi-window and as-of sweeps. Monotone kernels
  (BFS, WCC) favour incremental; PageRank favours recomputation unless views are very
  similar. Matches the exactness argument (only monotone kernels are exactly
  incremental) and adds a cost argument.
- Ordering many windows to minimise differences matters only for arbitrary view sets;
  time windows are already ordered.

**Safe claims and do-not-claim.** Safe: "Graphsurge ran SCC over five yearly Stack
Overflow views in 43 s vs 431 s from scratch; PageRank was faster from scratch on
dissimilar views." Do not generalize the 10× beyond that collection.

**Citation leads.** Differential Dataflow; Tegra; CommonGraph.

**Full read (2026-11-30, continuation round).** All sections were read (§ 1–§ 8, Tables 1–4, Figures 7–10
as text). Corrections to the partial card: the section numbers above are shifted (the
ordering problem is § 4, splitting § 5, Table 2 sits in § 5, not § 6). New points:
(1) *The splitting decision is a cost model, not a rule.* Two linear models, fitted at
run time from measured (size of view, time from scratch) and (size of difference, time
differential) pairs, pick the cheaper option for each view; decisions are made for 10
views at a time (§ 5). Adaptive matched the better of diff-only and scratch in all but
two runs and beat both by up to 1.9× on a mixed collection (Table 3). This is a concrete
pattern for the owner's "cost models that choose" and for E5's planner.
(2) *Asymmetric risk.* Differential runs can be up to k× faster than k runs from scratch
but are at worst about 2× slower (undo, then redo), so differential is the safe default
when stable (§ 5). Measured: diff-only 1.5–13.9× faster on growing windows; scratch at
most 2.5× faster on disjoint windows (§ 6.2, Fig. 7). PageRank is the exception again.
(3) *Views must keep node ids.* GVDL views are filters only, so "a node with ID u in a
view maps to the node with ID u in every view"; without a shared id space the difference
stream cannot be built (§ 3.2). Independent support for R4 (ids never reused) and for
Everygraph's views over one id space. (4) *The dataflow timestamp is not the
application's time* (footnote 2, § 3.2): support for R5. (5) *Against GraphBolt*: up to
6.4× faster for SSSP, up to 13.5× slower for PageRank on Twitter with 1,000 small
diffs (§ 6.5): specialised delta PageRank beats generic differential computation.
(6) Ordering: TSP (Christofides) over Hamming distances, a 3-approximation; 3.4–16.8×
fewer differences and 1.3–9.8× faster than random order, at 1.3–1.8× collection-build
cost (§ 4, § 6.4, Table 4). Machine: 2× E5-2670, 32 logical cores, 256 GB; memory use of
DD state is not reported. Takeaways stand; the planner rule gains the cost-model form.

**Decision proposed.** adopt the planner rule (incremental only for monotone kernels or
small differences) for the m7-05/m9-04 design note.
