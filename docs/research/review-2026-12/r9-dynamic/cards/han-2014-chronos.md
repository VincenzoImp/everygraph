---
id: han-2014-chronos
title: "Chronos: A Graph Engine for Temporal Graph Analysis"
authors: Wentao Han, Youshan Miao, Kaiwei Li, Ming Wu, Fan Yang, Lidong Zhou, Vijayan Prabhakaran, Wenguang Chen, Enhong Chen
year: 2014
venue: EuroSys 2014
doi: 10.1145/2592798.2592799
record: crossref:10.1145/2592798.2592799
fulltext: http://pacman.cs.tsinghua.edu.cn/papers_cwg/eurosys2014.pdf
local: /home/tux/graphlab/papers/dynamic/2014-han-chronos.pdf sha256:61318ce954c937eaea9406ca77f5fe679a68f59153ad46629cf90651e48dbbca
code: none
read: partial
read_parts: [abstract, §1, §2 in-memory layouts, §3 LABS, §4.1–4.2 on-disk data model and time-locality layout]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [afarin-2023-commongraph]
---
**Problem and contract.** Run iterative graph computations (PageRank and others) on
many snapshots of a temporal graph, in memory, faster than one run per snapshot.

**How it works.** A temporal graph is a series of *activities* — add, delete or modify a
vertex, an edge, or their data, at a time (§4.1). On disk it is a series of *snapshot
groups*: a checkpoint of the whole graph at t1 plus all updates to t2; reading a time t
inside a group merges the checkpoint with the updates up to t; a "redundancy ratio" bounds
the size of a group (§4.1). Both on disk and in memory, the *time-locality* layout puts
the versions of one vertex's data and edges side by side, with a bitmap of the snapshots
that contain each edge (§2, §4.2). *LABS* (locality-aware batch scheduling) processes
all snapshots of a vertex together, one pass over the edges per iteration for all
snapshots (§3).

**Results, with their conditions.** "More than 10 times" faster single-threaded than
running each snapshot separately; "more than a factor of 2" faster on 16 cores than
embarrassingly parallel per-snapshot runs (§1; 4 temporal graphs with billions of edges).

**Limits.** In-memory computation; snapshots must be chosen up front; per-snapshot state
multiplies vertex memory by the number of snapshots.

**Takeaways for Everygraph.**
- *k snapshots of a non-monotone kernel for about one scan per iteration*, at k × the
  vertex state: m7-05 already cites this for PageRank at k time points, budgeted by the
  planner as k × n × 8 bytes. It is also a clean case for the owner's budget concern: the
  planner can pick the batch width k′ ≤ k that fits the budget and run ⌈k/k′⌉ passes —
  graceful degradation, not a cliff.
- *Snapshot groups with a redundancy ratio* are a checkpoint policy: Everygraph's
  levelled merge plays the same role (a merged run is a checkpoint). Nothing to add.
- *"Modify" activities* (last value wins) are a different semantics from events that
  accumulate. Everygraph's columns are per event with sums per pair; a property that is
  overwritten over time (an account's label, an edge's current weight) has no rule yet.
  Note it as an open semantic for m9-04 (not a format reservation).

**Safe claims and do-not-claim.** Safe: "Chronos runs iterative computations on many
snapshots more than 10× faster single-threaded than per-snapshot runs (EuroSys 2014)."
Do not claim the factor for out-of-core runs.

**Citation leads.** ImmortalGraph (TOS 2015 journal version); Kineograph; LLAMA;
DeltaGraph.

**Decision proposed.** adopt batched snapshot state as the design for many time points
(m7-05); defer implementation.
