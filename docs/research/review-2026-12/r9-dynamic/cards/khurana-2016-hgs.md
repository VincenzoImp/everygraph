---
id: khurana-2016-hgs
title: "Storing and Analyzing Historical Graph Data at Scale"
authors: Udayan Khurana, Amol Deshpande
year: 2016
venue: EDBT 2016 (arXiv 1509.08960)
arxiv: 1509.08960
record: arxiv:1509.08960
fulltext: https://arxiv.org/pdf/1509.08960
local: /home/tux/graphlab/papers/r9-dynamic/2016-khurana-hgs.pdf sha256:49f53e25b55cea4d36e0a4a80cdb172e2ddbf64f8de51a067e8f6c2368f74bea
code: none checked
read: partial
read_parts: [abstract, §1, TGI overview (partitioned deltas, version chains)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [khurana-2013-deltagraph]
cited_by: []
---
**Problem and contract.** Store large historical graphs and run temporal analytics:
snapshots at any past time, histories of single nodes or neighbourhoods.

**How it works.** The Temporal Graph Index (TGI) partitions and encodes the differences
between versions, stored in Cassandra; a Spark-based framework runs temporal analysis
(abstract, §1).

**Results, with their conditions.** Not read in this pass.

**Limits.** Distributed; snapshot retrieval oriented.

**Takeaways for Everygraph.** *Node histories* (all changes of one node over time) are a
query family beside snapshots. In Everygraph's layout, a node's history is its lists in
every run (by event time) — cheap with the sparse per-run index, no new structure. Note
it as a supported access path in m9-04's reading rules.

**Safe claims and do-not-claim.** Safe: "TGI supports snapshots and per-node histories
from partitioned deltas (EDBT 2016)." No numbers.

**Citation leads.** DeltaGraph; Gradoop; Clock-G.

**Decision proposed.** monitor.
