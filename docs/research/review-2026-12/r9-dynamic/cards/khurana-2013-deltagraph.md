---
id: khurana-2013-deltagraph
title: "Efficient Snapshot Retrieval over Historical Graph Data"
authors: Udayan Khurana, Amol Deshpande
year: 2013
venue: ICDE 2013 (arXiv 1207.5777)
arxiv: 1207.5777
doi: 10.1109/ICDE.2013.6544892
record: crossref:10.1109/icde.2013.6544892; arxiv:1207.5777
fulltext: https://arxiv.org/pdf/1207.5777
local: /home/tux/graphlab/papers/r9-dynamic/2013-khurana-deltagraph.pdf sha256:78cd28056acbb62860c33a7df17b5c16bc71ec5abdff96dec2680fa8f06d5620
code: none checked
read: partial
read_parts: [abstract, §1 (DeltaGraph and GraphPool overview), §3 data model (eventlists)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [khurana-2016-hgs]
---
**Problem and contract.** Store the whole history of an evolving network and retrieve
snapshots at arbitrary past times, singly or many at once.

**How it works.** DeltaGraph: a rooted hierarchy whose leaves are snapshots (not
stored), interior nodes are combinations of lower graphs, and edges carry deltas; a
snapshot is built along any root-to-leaf path. Parameters trade disk space against
retrieval time, and parts can be materialized in memory at run time ("adaptively
respond to changing resource characteristics") (§1). History is a sequence of
chronological eventlists (§3). GraphPool overlays many retrieved snapshots on one
in-memory union graph with bitmaps (§1, §6).

**Results, with their conditions.** Analytical models for space and retrieval time
(abstract); measurements not read in this pass.

**Limits.** Distributed key-value backend; snapshot retrieval, not analytics on the
stored form.

**Takeaways for Everygraph.**
- *Materialization of intermediate states chosen at run time by resources* is the same
  idea as a levelled merge plus optional materialized as-of views; it is a smooth use of
  memory (more materialized nodes, faster retrieval), not a cliff. For Everygraph, an
  as-of view over many runs can be materialized when the budget allows and streamed
  otherwise (m7-04's mask-or-materialize decision, extended to time).
- *Union graph with per-snapshot bitmaps* (GraphPool) is the in-memory twin of Chronos's
  layout; for append-only data, a first-snapshot index per event replaces the bitmap.

**Safe claims and do-not-claim.** Safe: "DeltaGraph trades storage for snapshot retrieval
time through a tunable delta hierarchy (Khurana & Deshpande 2013)." No numbers quoted.

**Citation leads.** HGS/TGI (2016); Chronos; LLAMA.

**Decision proposed.** monitor; supports mask-or-materialize for as-of views.
