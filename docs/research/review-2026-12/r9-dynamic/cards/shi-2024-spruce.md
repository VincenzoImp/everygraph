---
id: shi-2024-spruce
title: "Spruce: a Fast yet Space-saving Structure for Dynamic Graph Storage"
authors: Jifan Shi, Biao Wang, Yun Xu
year: 2024
venue: Proc. ACM Manag. Data 2(1) (SIGMOD 2024), Article 27
doi: 10.1145/3639282
record: crossref:10.1145/3639282
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r9-dynamic/2024-shi-spruce.pdf sha256:ec2ca0c10adf6f142f884cd6bcfb5547072fedfe47b891ae2a84a0223050ba6c
code: not checked
read: partial
read_parts: [§1–§3, §4 overview, §6 (setup, Table 2, insertion and deletion throughput, memory, Table 3 analytics, scalability); §4–§5 algorithm details skimmed]
retrieved: 2026-11-30
area: r9-dynamic
cites: [fuchs-2022-sortledton, deleo-2021-teseo, kumar-2019-graphone, zhu-2020-livegraph]
cited_by: [su-2025-revisiting, hao-2025-rapidstore, xie-2026-radixgraph, zhang-2026-dynsurvey]
---
**Problem and contract.** An in-memory dynamic graph store for single-edge insertions
and deletions with concurrent readers, aiming at low memory.

**How it works.** (§3.3–§5.) Vertex index modelled on a van Emde Boas tree: blocks of
bitvectors and pointer arrays, high id bits through a hash, low bits through the
bitvector levels; nodes never split or merge. Per vertex, edges sit in a small unsorted
*buffer block* plus a sorted, compact *sorted block* (CSR-like). Concurrency: ROWEX
(readers take no lock) combined with optimistic locks; edge timestamps stored inline.

**Results, with their conditions.** Two-socket Xeon Gold 5120 (2×14 cores, 56 threads),
500 GB; GFE driver; LDBC Graphalytics kernels (§6).
- Insertion: up to 2.4× Sortledton, 3.2× Teseo, 7.5× GraphOne (§6.2).
- Memory: 5.5–28.7% less than Sortledton on synthetic graphs, up to 38.5% less on real
  ones (Fig. 10).
- Analytics against a static CSR baseline (Table 3): Spruce is 1.01–3.04× slower on BFS,
  PageRank, SSSP and WCC, and up to 5.5× on LCC; on orkut WCC 3.04×.
These are the authors' own numbers; `su-2025-revisiting` measured Spruce among five
stores single-threaded and found CSR 2.4–11× faster overall.

**Limits.** In-memory, single-edge path; no persistence or out-of-core; comparisons are
with other dynamic stores and an uncompressed CSR.

**Takeaways for Everygraph.**
- *Confirms the class result, nothing new.* Even the most space-saving dynamic store
  stays 1–3× slower than CSR on its own benchmark, inside the band of
  `wheatman-2024-byo`. No change to synthesis § 4. "CSR-like space" in the title means
  "close to uncompressed CSR"; Everygraph's compressed runs are below that.
- Reject the structure (single-edge latency, which Everygraph does not sell).

**Safe claims and do-not-claim.** Safe: "Spruce's own analytics were 1.0–3.0× slower than
a static CSR on BFS, PR, SSSP and WCC (SIGMOD 2024, Table 3)." Do not cite its space
claim against compressed formats.

**Citation leads.** RadixGraph and RapidStore (carded); Wind-Bell Index; CuckooGraph.

**Decision proposed.** reject (class covered by `su-2025-revisiting` and `wheatman-2024-byo`).
