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
read: full
read_parts: [the whole text of arXiv v2: §§ 1–5, Tables 1–8, Figs. 1–11 (figure text as extracted; plot values only where the text states them); reference list skimmed]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 2)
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
with the page cache only, 42,075 / 34,077 / 9,678 / 5,868 s with caches 1–4 (§ 4.2,
Fig. 8). The text says "Cache-0 could cache about 20% of edge shards in memory without
data compressing" (§ 4.2); since cache 0 is the page cache only, this is most likely
cache 1. Cache 3 holds 84.3%, cache 4 all of them. Machine: 2 × Xeon E5-2620 (12 cores),
128 GB, a RAID-5 of four HDDs at up to 310 MB/s (§ 1 footnote, § 2.4.2). The first
iteration is slower because it fills the cache and the Bloom filters.

Arithmetic from these numbers: with about 20% resident, time is 0.86 of no cache; with
84.3% resident, 0.20; with all resident (but zlib-3 decode), 0.12. On this I/O-bound HDD
machine the time follows the non-resident fraction (1 − f) closely, which is what
synthesis § 2.3's model predicts when C·B ≪ S. It is the only published curve of time
against resident fraction found so far in this area, and it is on HDDs.

Other results:
- Selective scheduling (§ 4.1, Fig. 7, UK-2007): turned on only below 0.1% active
  vertices; total gain 5.8% (PageRank), 50.1% (SSSP), 9.5% (CC).
- Against in-memory GraphMat on Twitter (§ 4.3, Fig. 10), load time excluded: PageRank
  22 s against 28 s for 120 iterations, but SSSP 9.9 s against 1.3 s and CC 2.1 s against
  1.5 s. Shard-level skipping is coarse; a vertex-level frontier wins on sparse kernels.
- Tables 5–7 (minutes, first 10 iterations, load included): on Twitter, which fits the
  page cache of the 128 GB machine, NoCache and Cache differ little (PageRank 0.76 against
  0.67); on EU-2015 PageRank 797.98 against 94.48. Memory (Fig. 11, EU-2015 PageRank):
  23.53 GB without the cache, 91.37 GB with it (about 68 GB of cache).

**Limits.** HDDs: decompression at 903 MB/s per core beats the disk by far; on NVMe at
7 GB/s the trade differs. The mode rule is static; no cost model of compute. The cache
admits shards first come, first served, and never evicts; which shards stay is the order
of the first pass, not a choice. The comparison with other out-of-core systems counts
the first iteration with load; the comparison with GraphMat leaves preprocessing out in
one case and in in the other (§ 4.3), and the authors report both.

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
  to 8.3× (EU-2015, 10 iterations), and the time fell with the resident fraction.
- Do not claim: any gain on NVMe; that its rule is a cost model of time; that the cache
  chooses its resident shards (it keeps the first ones loaded).

**Citation leads.** GraphMP's earlier conference version (VSW); GraphZ; CLIP; selective
scheduling with Bloom filters.

**Decision proposed.** adopt the idea (fixed resident set in the ledger) through
experiment E-R2.
