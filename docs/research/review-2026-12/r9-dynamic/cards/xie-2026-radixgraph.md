---
id: xie-2026-radixgraph
title: "RadixGraph: A Fast, Space-Optimized Data Structure for Dynamic Graph Storage"
authors: Haoxuan Xie, Junfeng Liu, Siqiang Luo, Kai Wang
year: 2026
venue: Proc. ACM Manag. Data (per Semantic Scholar); arXiv 2601.01444
arxiv: 2601.01444
record: arxiv:2601.01444
fulltext: https://arxiv.org/abs/2601.01444
local: /home/tux/graphlab/papers/dynamic/2026-radixgraph.pdf sha256:f147ade8e9520b5edab23cc8a2b52c17026518ec0393b53658fe7b0aeb109092
code: https://github.com/ForwardStar/RadixGraph [Apache-2.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1 design summary (SORT vertex index, snapshot-log edge storage), §3 snapshot-log compaction bound]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** A fast, memory-efficient in-memory dynamic graph structure.

**How it works.** A space-optimized radix-tree vertex index; per-vertex edge storage as
a "snapshot" array plus a log of recent updates; when a log fills, compaction rewrites
the snapshot, with the new log size chosen so that compaction cost is amortized O(1)
per update (§3, lines 317–373 of our text copy).

**Results, with their conditions.** Up to 16.27× faster ingest than the best baseline and
40.1% less memory on average (abstract).

**Limits.** In memory; analytics only "competitive".

**Takeaways for Everygraph.** Snapshot + log with amortized compaction, again — at the
per-vertex level. Everygraph does the same at file level (base run + segment runs). A
radix-tree vertex index addresses sparse external ids, which Everygraph handles with
its dictionary and dense ids. No change.

**Safe claims and do-not-claim.** Safe: "RadixGraph keeps a snapshot array and an update
log per vertex, compacted with amortized O(1) cost." Do not claim analytics parity with
CSR.

**Citation leads.** Spruce (cited as buffering inserts in a fixed array); ART (adaptive
radix tree).

**Decision proposed.** reject as a store.
