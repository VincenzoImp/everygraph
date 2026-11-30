---
id: roy-2013-xstream
title: "X-Stream: edge-centric graph processing using streaming partitions"
authors: Amitabha Roy, Ivo Mihailovic, Willy Zwaenepoel
year: 2013
venue: SOSP 2013
doi: 10.1145/2517349.2522740
fulltext: not fetched in this checkpoint
local: none
code: https://github.com/epfl-dcsl/x-stream (not read)
record: S2:4bc31853ab9de45df2e03a0ea991f89d9449e42b
read: secondary
read_parts: [descriptions in GridGraph ATC'15 § 2 and in the earlier review]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [zhu-2015-gridgraph]
---
**Problem and contract.** Edge-centric scatter-gather over an unsorted edge list, streaming
partitions, sequential I/O only.

**How it works (secondary).** Scatter streams edges and writes updates; gather streams the
updates; vertex partitions sized to fit the cache or memory. GridGraph contrasts it: X-Stream
"first generat[es] and then stream[s] through the updates" (GridGraph § 3).

**Results, with their conditions.** Not read.

**Limits.** Writes an update stream every iteration; no selective scheduling.

**Takeaways for Everygraph.** None new: our pull kernels over sorted, compressed lists write
nothing per iteration. The update stream is the "vertex passing" family (P7 of the earlier
review rejects it for D14).

**Safe claims and do-not-claim.** Safe: X-Stream streams edges and updates sequentially.
Do not claim any number.

**Citation leads.** Chaos (scale-out X-Stream); GridGraph.

**Decision proposed.** reject (technique); a full read only if pass 2 finds a reason.
