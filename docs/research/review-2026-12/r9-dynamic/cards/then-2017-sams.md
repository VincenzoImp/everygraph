---
id: then-2017-sams
title: "Automatic Algorithm Transformation for Efficient Multi-Snapshot Analytics on Temporal Graphs"
authors: Manuel Then, Timo Kersten, Stephan Günnemann, Alfons Kemper, Thomas Neumann
year: 2017
venue: PVLDB 10(8) 2017, pp. 877–888
doi: 10.14778/3090163.3090166
record: crossref:10.14778/3090163.3090166
fulltext: https://vldb.org/pvldb/vol10/p877-then.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2017-then-multisnapshot.pdf sha256:dd97a55e662494fbdad91fe9aeaa5368fd22bed5c8dcf5caa210bb03b7924e31
code: rule system "available for download" (§1; not checked)
read: partial
read_parts: [abstract, §1 incl. contributions, §3 SAMS overview, §4 transformation rules (overview), §5 bitset data structures, §6 setup line and headline result]
retrieved: 2026-11-30
area: r9-dynamic
cites: [han-2014-chronos]
cited_by: []
---
**Problem and contract.** Run one graph algorithm on many snapshots of a temporal graph
at once, with the same results as running it per snapshot.

**How it works.** SAMS ("single algorithm multiple snapshots") transforms an algorithm
automatically so that its instances, one per snapshot, run instruction-synchronously:
shared data is accessed once, per-instance state is collocated, and bitsets mark which
instances are active or which snapshots contain an edge; wide SIMD executes interleaved
statements (§1, §4–§5). The instruction order within each instance is unchanged, so each
instance computes its original result (§1).

**Results, with their conditions.** Two Xeon E5-2660 v2, 20 threads, 256 GB (§6). "Up to
two orders of magnitude" over snapshot-at-a-time (§1); nearly 200× in one sweep over
the number of snapshots ω (§6).

**Limits.** In memory; gains depend on snapshot similarity.

**Takeaways for Everygraph.**
- *Batched snapshots that keep per-instance results exact.* Because each instance keeps
  its own instruction order, the result for each snapshot is the snapshot-at-a-time
  result. This is the property Everygraph needs for k-time-point PageRank: Chronos-style
  batching does not break bit-identity if each instance's reduction order is the
  canonical one. Write this condition into m7-05's design note.
- Edge-presence bitsets per snapshot are the in-memory form of "which runs contain this
  event"; for append-only runs, an event's first snapshot index is enough (a prefix
  property), smaller than a bitset.

**Safe claims and do-not-claim.** Safe: "SAMS runs many snapshot instances
instruction-synchronously without changing each instance's result (Then et al. 2017)."
Do not quote "200×" without its sweep parameters.

**Citation leads.** Chronos; Kickstarter; Graphsurge; vectorized multi-source BFS (Then
et al. VLDB 2015, MS-BFS).

**Decision proposed.** adopt the exactness condition for batched time points (m7-05).
