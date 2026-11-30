---
id: wang-2026-chunkgraph
title: High-Performance Graph Processing on NVMe SSDs via Chunk-Based Representation and Access
authors: Rui Wang, Weixu Zong, Shuibing He, Songhua Zhou, Xinyu Chen, Zhenxin Li, Zheng Dang
year: 2026
venue: ACM Transactions on Storage
doi: 10.1145/3829357
fulltext: https://dl.acm.org/doi/pdf/10.1145/3829357 (CC BY; downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/wang-2026-chunkgraph.pdf sha256:eade18d3f20b7d1acf92ff18c6e5541999f82164ea7b8fbe142b204b523e6677; ATC'24 version /home/tux/graphlab/sota-2026-11-26/papers/ooc/chunkgraph-atc24.pdf
code: ATC'24 artifact on Zenodo (earlier review; licence not checked)
record: S2:92c3f07e1ba3e4b986f19b772f06efa39511b5c0
read: full
read_parts: [all 31 pages of the TOS version: §§ 1–7, Tables 1–5, Figs. 1–24 (figure values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [kim-2022-blaze, liu-2017-graphene, zheng-2015-flashgraph]
cited_by: [chen-2025-acgraph]
---
**Problem and contract.** Run an in-memory engine's algorithms (Ligra) on graphs whose
adjacency is on NVMe, with vertex metadata (about 20 B per vertex) in memory.

**How it works.** Lists of degree ≤ 2 stored **inside the in-memory index** (no I/O at all);
medium lists in aligned chunks of 4 KiB / 32 KiB / 256 KiB / 2 MiB so a list never straddles
two chunks; hubs on huge pages; a BFS-based reordering that also fills chunk gaps (§ 3).
TOS adds: SPDK user-space asynchronous I/O (device unbound from the kernel driver, about
2,000 lines), and a hotness-aware chunk cache (hotness = α·in/out-degree ratio + (1 − α)·
access count; evict by threshold or min-heap) (§ 4).

**Results, with their conditions.** 2 × Xeon Gold 5318Y (48 threads on one socket), 128 GB,
two Intel P5520 NVMe. Against Blaze 2.14–23.57×, against Ligra-mmap 1.45–3.65×, mostly on
sparse kernels; PageRank "sometimes even slightly slower" than both (§ 5.2). Blaze executed
up to 185.56× more CPU instructions than ChunkGraph (Fig. 13). SPDK: +1.12× read bandwidth,
1.17× run time on average; kernel software overhead up to 52.6% of I/O time but 9.47% of run
time (§ 5.3, Figs. 16–17). Hotness-aware cache: 1.08–1.18× on BFS; on CC and PR no gain,
up to 6% slower than FIFO/LRU (§ 5.3, Fig. 18). Memory budget 100% → 20% of Kron30: BFS
slows 3.43× (Ligra-mmap 7.44×); "a cache size of 20%–40% of the total edge data is
sufficient" (§ 5.5).

**Limits.** SPDK needs root and a dedicated device; io_uring was not measured against it.
Raw 4-byte lists. Baselines on default settings.

**Takeaways for Everygraph.**
- For whole scans (PR, CC) the **cache policy does not matter** (hotness ≈ FIFO ≈ LRU);
  only residency size does. This matches ACGraph's Fig. 2 and synthesis § 2.2 lesson 1.
- For frontier kernels, keep **tiny lists in memory with the index**: both ChunkGraph and
  ACGraph do it; it removes I/O for the most numerous vertices at nearly no memory cost.
  Candidate for the resident set of frontier kernels (§ 2.4), to be weighed against degree
  bins (IOE-Order) and GVS (Basc).
- SPDK is out for us (root); the kernel I/O software share (≤ 9.5% of run time) bounds what
  any I/O-stack change can give.

**Safe claims and do-not-claim.**
- Safe: on their NVMe machine, the hotness-aware cache helped BFS by up to 1.18× and did not
  help CC or PageRank.
- Do not claim: that ChunkGraph speeds up PageRank; an io_uring number.

**Citation leads.** TriCache; Blaze; Graphene; MBFGraph; XPGraph.

**Decision proposed.** chunk layout stays rejected (earlier review); adopt "tiny lists with
the index" as a candidate for frontier residency (experiment, § 2.4); reject SPDK.
