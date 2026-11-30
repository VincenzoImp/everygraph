---
id: yu-2021-dfograph
title: "DFOGraph: An I/O- and communication-efficient system for distributed fully-out-of-core graph processing"
authors: Jiping Yu, Wei Qin, Xiaowei Zhu, Zhenbo Sun, Jianqiang Huang, Xiaohan Li, Wenguang Chen
year: 2021
venue: PPoPP 2021 (read as arXiv v1)
doi: 10.1145/3437801.3441622
arxiv: 2101.06911
record: arXiv:2101.06911
fulltext: https://arxiv.org/abs/2101.06911
local: /home/tux/graphlab/papers/r8-scale/2021-yu-dfograph.pdf sha256:312ae50383b22ab333ba2dbe2462e5526bc01c7005f9e9d7431122558d740156
code: none checked
read: partial
read_parts: [abstract, §1 (1.1 needs for fully-out-of-core), §2 design principles, §3.x two-level column-oriented partitioning and CSR/DCSR chunks, Table 2 caption, Table 3 datasets, §4 data-contention paragraph]
retrieved: 2026-11-30
area: r8-scale
cites: [kumar-2016-gstore]
cited_by: []
---
**Problem and contract.** Distributed and single-machine graph processing where neither
edges nor vertex data fit in memory (fully out of core), with NVMe SSDs.

**How it works.** Push-mode vertex programs. Vertices are cut into column batches per
node; an active source pushes messages that are filtered and buffered per destination
batch, then applied batch by batch. Sparse edge chunks use DCSR (doubly-compressed rows)
to avoid per-vertex offsets in near-empty chunks. Each batch applies its messages on one
thread, in a fixed order of source nodes (§4, "Data contention").

**Results, with their conditions.** Abstract: > 2.52× faster than GridGraph and 1.06×
FlashGraph on one machine; 4.76× slower than Gemini when data fits in memory. Datasets
(Table 3): twitter-2010, uk-2014 (787.8 M nodes, 47.6 B edges), RMAT-32, KRON-38
(2^38 nodes, 2^40 edges). Not re-checked at the tables.

**Limits.** Read in part. Focus on clusters.

**Takeaways for Everygraph.**
1. *GridGraph is not truly fully external.* It keeps vertex data in memory-mapped
   arrays, which thrash when memory is short (§1.1). Any claim that "2-D grids solve the
   fully external case" must say how the vertex blocks are moved; the m9-07 note does
   (explicit destination ranges), GridGraph does not.
2. *Sparse chunks need doubly compressed offsets.* A 2-D grid on a large n has many
   near-empty cells; per-cell offset arrays of n/P entries waste space (Seraph makes the
   same point for its grid indexes). Where: the grid artifact of m9-07.
3. A single thread per destination batch with a fixed source order gives a deterministic
   apply order for free.

**Safe claims and do-not-claim.** Safe: the GridGraph limitation as stated in §1.1. Do not
claim its speed ratios without the tables.

**Citation leads.** Chaos (SOSP 2015), HybridGraph, GraM; TurboGraph++ (SIGMOD 2018,
missing).

**Decision proposed.** monitor.
