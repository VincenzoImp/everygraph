---
id: kumar-2019-graphone
title: "GraphOne: A Data Store for Real-time Analytics on Evolving Graphs"
authors: Pradeep Kumar, H. Howie Huang
year: 2019
venue: FAST 2019; extended in ACM Transactions on Storage 15(4), 2019
doi: 10.1145/3364180 (TOS version)
record: crossref:10.1145/3364180
fulltext: https://www.usenix.org/system/files/fast19-kumar.pdf
local: /home/tux/graphlab/papers/dynamic/2019-kumar-graphone.pdf sha256:42785384c510181d9a9bbf75bc72cffcc114fc161195fb554be6584b6600c350
code: https://github.com/the-data-lab/GraphOne [GPL-3.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, §3 hybrid store, §4, §5.1 phases incl. 5.1.3 durability and 5.1.4 compaction, deletion paragraphs]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [yu-2024-lsmgraph]
---
**Problem and contract.** One store for both batch analytics (on a consistent snapshot)
and stream analytics (on the latest edges), with tunable data visibility.

**How it works.** Updates go to a small circular edge log in arrival order (§4). When
the non-archived edges pass an archiving threshold, worker threads move them into a
per-vertex chained adjacency list, one snapshot per epoch, with versioned degree arrays
shared across epochs (§5.1). Deletions are tombstones: the log entry has a delete bit;
the adjacency list stores the deleted edge as an addition with a negated id, and vertex
deletion adds all its edges as deleted (§4, deletion paragraphs). Durability: the log is
appended to a file by a separate thread with buffered writes and no `fsync` on each
update; "the durable edge log is a prefix of the whole ingested data", and recovery
replays the lost suffix from an upstream source such as Kafka (§5.1.3). Compaction
of per-vertex chains happens much later (§5.1.4).

**Results, with their conditions.** 5.36× higher update rate than a comparable baseline
(abstract); not re-checked at its table in this pass.

**Limits.** In memory with an NVMe log; per-vertex chains degrade scans until compaction;
deletions as negated entries make every reader filter them.

**Takeaways for Everygraph.**
- *Durable prefix + replay* matches Everygraph's crash rule for appends: a commit holds
  whole batches, and the manifest's input fingerprints say which inputs a segment came
  from, so a lost batch is re-appended from its source. Nothing new to reserve; the
  manifest already lists input fingerprints per segment (eg-container § 13).
- *Deletion as a negated or flagged entry in a later run* is the common pattern (also
  LSMGraph's marker). It costs every reader a filter. For Everygraph, retraction runs
  stay reserved, not built (m9-04 C8).

**Safe claims and do-not-claim.** Safe: "GraphOne keeps a log and an archived adjacency
list, and recovers by replaying an upstream source." Do not quote 5.36× without its
table.

**Citation leads.** XPGraph (persistent-memory successor); GraphOne TOS version;
"data visibility" as a term.

**Decision proposed.** reject as a store design; adopt nothing new.
