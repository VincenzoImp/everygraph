---
id: yu-2024-lsmgraph
title: "LSMGraph: A High-Performance Dynamic Graph Storage System with Multi-Level CSR"
authors: Song Yu, Shufeng Gong, Qian Tao, Sijie Shen, Yanfeng Zhang, Wenyuan Yu, Pengxi Liu, Zhixin Zhang, Hongfu Li, Xiaojian Luo, Ge Yu, Jingren Zhou
year: 2024
venue: Proc. ACM Manag. Data 2(6) (SIGMOD 2025 issue), article 243
doi: 10.1145/3698818
arxiv: 2411.06392
record: crossref:10.1145/3698818; s2 search/match (2026-11-30)
fulltext: https://arxiv.org/abs/2411.06392
local: /home/tux/graphlab/papers/dynamic/2024-yu-lsmgraph.pdf sha256:31244be9caf373de6ecea2623d4813a47c6566f6584ef437ce266cc09828f9be
code: not checked in this pass
read: full
read_parts: [all sections §1–§7 and acknowledgments; figures as text; references skimmed for leads]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [macko-2015-llama, zhu-2020-livegraph]
cited_by: [su-2025-revisiting]
---
**Problem and contract.** A disk-resident dynamic graph store that takes single-edge
inserts and deletes at high rate and still serves analytics (SSSP, BFS, CC, SCAN).
Snapshot isolation per edge (a timestamp per edge). No compression. 8-byte vertex ids by
default.

**How it works.** (§3.2, §4.) An in-memory MemGraph (64 MB; hash map of vertex → first
edge; low-degree vertices in fixed-size array segments in arrival order, high-degree ones
in a skip list) is flushed to level 0 as a CSR file without merging. Levels 1…4 each hold
one CSR, split into segment files by vertex range so that one vertex's edges sit in one
segment; capacity grows by T = 10 per level, at most 5 levels (§5.1). Compaction merges
the overlapping level-0 files with level 1 in one pass, and later moves one segment at a
time to the next level ("vertex-aware compaction": k-way merge by source, then by
destination). A segment file stores `⟨src, offset⟩` pairs only for the vertices it holds
(not a dense offset array), a Bloom filter, and per-edge records `⟨dst, ts, offset,
marker⟩`: the insert timestamp, the offset of the edge's properties, and a delete
marker (§4.2.1, Fig. 6). A multi-level index keeps per vertex: the first level-0 file,
one (file, offset) position, and a pointer into 4 KiB pages for further positions,
because the last two levels hold about 99% of edges when T = 10 (§4.2.2). The index is
updated in place and rebuilt from the files after a crash. A version chain covers the
MemGraph and level 0; deeper levels are versioned per vertex through the index (§4.3).
Deleted vertex ids are recycled for new vertices, as in LiveGraph and RisGraph (§5.1).

**Results, with their conditions.** AliCloud ecs.i2.4xlarge, 16 vCPU, cgroup 16 GB,
SSD at about 500 MB/s; IT-2004, UK-2007, Twitter, Friendster; 80% inserted as base, the
rest measured (§5.1). Insert throughput: §5.2 text says 50.56× (up to 58.71×) over
LiveGraph and 11.60× over RocksDB; the introduction says 36.12× over LiveGraph, 2.85×
over LLAMA, 8.07× over RocksDB (line 183 of our text copy) — the two sections disagree
for LiveGraph and RocksDB. Analytics: 24.4× over LiveGraph and 3.1× over LLAMA on
average (introduction). On SCAN, LLAMA and LSMGraph are "comparable" (§5.3). Space:
45% of LiveGraph, 24% of LLAMA, 27% more than MBFGraph (which stores no timestamps)
(§5.4, Fig. 14). LLAMA cannot handle deletions in its released code, so it is absent from
the mixed test (§5.2).

**Limits.** No comparison against a static CSR or a compressed static format on the same
data, so the read cost of the levels is never isolated. Per-edge timestamps and markers
cost space that a batch-append design does not need. Vertex-id recycling breaks any
stored result that is indexed by vertex id. The two speed-ups for the same comparison
disagree inside the paper.

**Takeaways for Everygraph.**
- *Sparse per-run index* (`⟨src, offset⟩` only for present vertices) is the design the
  reserved `sparse` flag (eg-adjacency § 3, ADR 0028 A1) anticipates. Confirmed as the
  practice; no change.
- *Levelled merge with T = 10 and few levels* is a reasonable default for m9-04. Their
  observation that the last two levels hold about 99% of edges means most lists live in
  one or two runs, which bounds the k-way merge per list that m9-11 requires. Cheapest
  test: the m9-04 lab experiment (base 90% + ten 1% runs).
- *Do not recycle ids.* LSMGraph, LiveGraph and RisGraph recycle deleted vertex ids.
  Everygraph's stored results and maps are indexed by dense id; a recycled id would make
  an old result describe a different node. Write "ids are never reused; a deleted node
  keeps its id as a tombstone" into the id rules before segments are built (ADR 0003/0008
  scope). Cost: text only.
- *Deletion as a marker in a later run* is the simplest retraction model; it needs a
  lookup on write (§5.2 notes the cost). For Everygraph the reserved "retractions" run
  flag of m9-04 is the place.

**Safe claims and do-not-claim.** Safe: "LSMGraph keeps one CSR per level with T = 10
and at most 5 levels, and a sparse per-file vertex index." Do not claim: any read-cost
ratio of LSMGraph against a static CSR (not measured); "2.85× over LLAMA" without saying
it is the introduction's average for inserts.

**Citation leads.** LLAMA (ICDE 2015); GraphSSD; MBFGraph; RisGraph (id recycling);
Bentley–Saxe / LSM theory (O'Neil 1996); later work citing LSMGraph (2025–2026 graph
LSM stores).

**Full read (2026-11-30, continuation round).** Every section was read, from the abstract to § 7, with the
figures as text. The partial read is confirmed on every point above; nothing in it is
contradicted. New points from the parts not read before:
(1) *Merge equivalence is their correctness argument.* During a compaction, a reader of v0
may see the new file while a reader of v1 still sees the old ones; this is correct only
because "the data in file fid 6 is identical to that in files fid 4, fid 5, and fid 3"
(§ 4.3, Example 3). It is the same invariant as ADR 0028 S4, stated for content, not
bytes; LSMGraph does not test it. (2) *Merge granularity.* All overlapping level-0
files go to level 1 in one compaction; deeper levels move one segment at a time (partial
merge leveling, § 4.2.1, § 6 "Filter in LSM-tree"). This is a real instance of the
"granularity" and "which run" primitives of `sarkar-2021-lsmcompaction`. (3) *Snapshots
are transaction time only.* A reader takes the latest timestamp τ and reads edges with
`ts ≤ τ` and no delete marker (§ 4.3); there is no event-time notion (supports R5:
these are two different clocks). (4) *The index is a cache.* It is not persisted and is
rebuilt from the per-file `⟨src, offset⟩` pairs after a crash (§ 4.2.2); only the run
files are the truth, as in Everygraph's design. (5) *Ablations.* The multi-level index
beats Bloom filters by 1.05–1.32× on SSSP and SCAN (Fig. 17); the hybrid MemGraph
beats array-only and skip-list-only buffers (Fig. 15, numbers only in the figure).
(6) *Machine and setup*: 13,000 lines of C++, 8-byte ids, properties stored as strings,
16 threads (8 read, 8 write in mixed tests), cgroup 16 GB on a 128 GB host, 500 MB/s
SSD (§ 5.1). (7) *The read cost of k runs against one run is still not measured*: every
analytics comparison is against other dynamic stores, and SCAN is only "comparable" to
LLAMA (§ 5.3). E1 stays necessary. (8) *Id recycling* is confirmed in § 5.1 text
("the IDs of deleted vertices are reused"). Takeaways unchanged; the "no id reuse" rule
(R4) and the levelled design stand.

**Decision proposed.** adopt (levelled runs, sparse index; already in m9-04) and adopt
the "no id reuse" rule as a reservation; reject per-edge timestamps and id recycling.
