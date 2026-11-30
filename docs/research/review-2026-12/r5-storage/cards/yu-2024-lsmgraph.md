---
id: yu-2024-lsmgraph
title: "LSMGraph: A High-Performance Dynamic Graph Storage System with Multi-Level CSR"
authors: Song Yu, Shufeng Gong, Qian Tao, Sijie Shen, Yanfeng Zhang, Wenyuan Yu, Pengxi Liu, Zhixin Zhang, Hongfu Li, Xiaojian Luo, Ge Yu, Jingren Zhou
year: 2024
venue: Proceedings of the ACM on Management of Data 2(6) (SIGMOD 2024), Article 243
doi: 10.1145/3698818
arxiv: 2411.06392
record: crossref:10.1145/3698818
fulltext: https://arxiv.org/abs/2411.06392v2
local: /home/tux/graphlab/papers/dynamic/2024-yu-lsmgraph.pdf sha256:31244be9caf373de6ecea2623d4813a47c6566f6584ef437ce266cc09828f9be
code: none named in the paper
read: full
read_parts: [pp. 243:1-243:24: §§1-7, Tables 1-3, Figs. 5-18 (Fig. 14 read off the page image, p. 21)]
retrieved: 2026-11-30
area: r5-storage
cites: [fuchs-2022-sortledton]
cited_by: []
---
**Problem and contract.** A disk-based (SSD) dynamic graph store that ingests edge inserts
and deletes and serves analytics on consistent snapshots under a memory limit (§1). It
combines an LSM tree's levels with a CSR per level.

**How it works.**
- *MemGraph* (§4.1, Fig. 5): a hash map from vertex to its edges; low-degree vertices get
  fixed segments of a shared edge array in arrival order, high-degree vertices a skip list.
  64 MB, two buffers alternate (§5.1).
- *Multi-level CSR* (§4.2.1): flushes go to L0 as whole CSR files; each level Li (i > 0)
  holds one CSR split into vertex-range segment files, capacity x10 per level (T = 10), at
  most 5 levels (§5.1). Each vertex's edges at a level sit in one segment; a hub may get a
  segment of its own. Compaction merges one segment of Li with the overlapping segments of
  Li+1 (partial leveling) by a k-way merge on (src, dst) (Fig. 7).
- *File format* (Fig. 6): per CSR segment, an edge file (header with counts, min/max src,
  creation time; a Bloom filter; sparse `<src, offset>` pairs; edge bodies
  `<dst, ts, offset into property file, delete marker>`) and a separate property file.
  Properties are stored as strings (§5.1). No compression.
- *Multi-level index* (§4.2.2, Fig. 8): per vertex, the first L0 file id plus two
  `(file, offset)` slots; more positions spill to 4 KiB pages per range of 1,024 vertices.
  It is updated in place and not persisted; after a crash it is rebuilt from the edge
  offsets in the CSR files (p. 243:13).
- *Versions* (§4.3): a version chain for MemGraph and L0 only; for deeper levels, the index
  itself is the version, with a per-vertex "minimum readable L0 file id"; snapshots filter
  edges by a per-edge timestamp.

**Results, with their conditions.** AliCloud ecs.i2.4xlarge, 16 vCPU, 128 GB limited to
16 GB by cgroup, 2 SSDs at about 500 MB/s; 8-byte vertex ids; 16 threads, half for
compaction in write tests; IT-2004, UK-2007, Twitter, Friendster (1.1-3.3 B edges,
Table 3); 80% loaded first, the rest inserted in random order (§5.1).
- Insert throughput: 2.85x LLAMA, 11.6x RocksDB, 50.6x LiveGraph (§5.2, Fig. 10).
- Analytics: 3.1x LLAMA, 30.8x RocksDB, 24.4x LiveGraph, 6.6x MBFGraph on average
  (§5.3, Fig. 12).
- Disk space (Fig. 14, read off the bar chart, approximate): about 70 GB for UK-2007
  (3.3 B edges) and 55 GB for Friendster (2.6 B edges), so roughly 21 B/edge, against
  50 GB and 39 GB for the 8-byte-id binary input (Table 3). RocksDB, with compression, is
  smallest (§5.4).
- Multi-level index against file-range lookup: fewer bytes read and shorter time on IT
  (Fig. 16); 1.05-1.32x over Bloom filters (Fig. 17).
What it counted and left out: no static CSR baseline, compressed or not, so the read cost of
levels against one compacted CSR is not measured. No run-count sweep. LLAMA ran with a 40 s
snapshot interval, not its default (§5.1). RocksDB ran without WAL; LSMGraph's own
durability (WAL, fsync) is not described. Compaction runs in the background, so the run
layout at query time depends on timing.

**Limits.** Authors: deletes need a lookup first (§5.2). Ours: many files per graph (edge
file and property file per segment, a vertex file, plus an in-memory index); no
compression; 21 B/edge on disk is about 8-10x the `.eg` base. Per-edge timestamps serve
snapshot isolation, which Everygraph does not need inside a committed file.

**Takeaways for Everygraph.**
(a) Container: LSMGraph does not persist to a single file and has no integrity hashes. Its
one container lesson: the per-vertex run index is derived data that can be rebuilt from
the runs; `.eg` can likewise store run indexes as ordinary sections and rebuild them on
`compact` or `verify`. (b) Property columns: properties live in a separate file reached by
an offset per edge, the "cold column behind an edge id" layout, here for every property.
(c) Base plus segments: the closest published design to m9-04. Parameters already quoted
in m9-04 (T = 10, <= 5 levels, 64 MB buffer) are correct per §5.1. Three details m9-04 can
take: segments split by vertex range with each node's list in one segment per level, so a
read touches at most one place per level; partial merges of one segment instead of a whole
level; a per-node "where are my runs" index so a scan skips runs that hold nothing for the
node (Figs. 8, 16). One detail m9-04 must not take: background, timing-driven compaction.
Everygraph needs results independent of how runs were merged (m9-11); merges should be
explicit commits that are pure functions of their inputs. Cheapest test: the m9-04
experiment (base 90% + 10 runs of 1%, PR and BFS on 1-11 runs vs compacted) plus a variant
with a per-node run bitmap, to measure what the multi-level index buys over a plain union.

**Safe claims and do-not-claim.** Safe: "LSMGraph stores each LSM level as a CSR split into
vertex-range segments, with T = 10 and at most 5 levels, and reports 2.9x LLAMA's insert
throughput and 3.1x its analytics speed on 1-3 B-edge graphs under 16 GB (Yu et al. 2024,
§5.1, Figs. 10, 12)". Do not claim it is single-file, compressed, durable by default, or
that its read amplification against a compacted CSR was measured (it was not).

**Citation leads.** LLAMA (Macko et al., ICDE 2015); GraphSSD (ISCA 2019); MBFGraph;
Bentley-Saxe transformation (refs. [20, 71] there); Chucky and SlimDB for level-locating
filters (§6); Spruce (SIGMOD 2024, ref. [74]) for vertex-grained buffers; citers 2025-2026
(pending, OpenAlex budget spent).

**Decision proposed.** experiment within m9-04: adopt vertex-range segmentation per level
and a per-node run index as candidates; reject background compaction.
