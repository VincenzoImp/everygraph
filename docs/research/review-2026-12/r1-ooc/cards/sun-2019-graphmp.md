---
id: sun-2019-graphmp
title: "GraphMP: I/O-Efficient Big Graph Analytics on a Single Commodity Machine"
authors: Peng Sun, Yonggang Wen, Ta Nguyen Binh Duong, Xiaokui Xiao
year: 2019
venue: IEEE Transactions on Big Data (doi 10.1109/TBDATA.2019.2908384); read as arXiv 1810.04334v2
arxiv: 1810.04334
fulltext: https://arxiv.org/abs/1810.04334
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/graphmp-1810.04334.pdf sha256:7a41885efcb817e19bc7b1326a9f6b9a8fa0e4205ea5290a4a35d84dd1e5013a
code: none found
record: S2:26170c4e06b66e6381f04150889b84c2fc3d7237
read: partial
read_parts: [abstract, § 1, § 2.4.2 compressed edge caching, Table 2, evaluation of compressed edge caching (Fig. 8)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: []
---
**Problem and contract.** Semi-external processing with a vertex-centric sliding window
(VSW): all vertices in memory, edge shards on disk, BSP iterations.

**How it works.** Three techniques (abstract): VSW, selective scheduling with Bloom filters
to skip shards with no active source, and a **compressed edge cache**. The cache keeps
loaded shards "if the cache system is not full", and never evicts (§ 2.4.2). It picks one of
five modes (page cache only; raw; snappy; zlib-1; zlib-3) as the smallest i with
S/γᵢ ≤ C, where S is the graph size, γᵢ the mode's ratio and C the cache size; if none
fits, it uses zlib-3 and "caches as many shards as possible in memory, and reads other
shards from disk".

**Results, with their conditions.** EU-2015, PageRank, first 10 iterations: about 48,650 s
with the page cache only, 42,075 / 34,077 / 9,678 / 5,868 s with caches 1–4 (evaluation,
Fig. 8). With cache 0 about 20% of shards stay in memory, with cache 3 84.3%, with cache 4
all. Machine: 24 cores, 128 GB, a RAID-5 of HDDs at up to 310 MB/s (§ 2.4.2). The first
iteration is slower because it fills the cache.

**Limits.** HDDs: decompression at 903 MB/s per core beats the disk by far; on NVMe at
7 GB/s the trade differs. The mode rule is static; no cost model of compute.

**Takeaways for Everygraph.**
- A fixed resident set, never evicted, sized to the memory left: the simplest form of
  partial residency for repeated scans (synthesis § 2.2, lesson 1). Where: #45, #46. Our
  store is already compressed (codec 0), so a "cache mode" is only "decoded or not".
  Test: E-R2.
- A first pass that fills the resident set costs nothing extra if the first pass reads
  the store anyway.

**Safe claims and do-not-claim.**
- Safe: GraphMP keeps as many shards as fit in an in-application cache and chooses the
  cache's compression from graph size and cache size; on HDDs this cut PageRank time by up
  to 8.3×.
- Do not claim: any gain on NVMe; that its rule is a cost model of time.

**Citation leads.** GraphMP's earlier conference version (VSW); GraphZ; CLIP; selective
scheduling with Bloom filters.

**Decision proposed.** adopt the idea (fixed resident set in the ledger) through
experiment E-R2.
