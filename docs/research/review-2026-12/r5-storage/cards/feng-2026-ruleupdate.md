---
id: feng-2026-ruleupdate
title: "Enabling Efficient (Direct) Update on Rule-Based Compressed Graph"
authors: Lin Feng, Feng Zhang, Zheng Chen, Yuxin Tang, Jiawei Guan, Xiaowei Zhu, Xiaoyong Du
year: 2026
venue: Proc. ACM Manag. Data 4(1) (SIGMOD 2026), article 32, 27 pages
doi: 10.1145/3786646
record: crossref:10.1145/3786646
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2026-feng-ruleupdate.pdf sha256:361768de7dc9610a406d373465e638c6babc101d5f3a1ce6a7dcd40170e9b899
code: none found in the paper
read: full
read_parts: [§1–7, Axioms 1–3, Theorems 1–2, Alg. 1, Tables 1–6, Figs. 3, 8–13 text]
retrieved: 2026-12-01
area: r5-storage
cites: [chen-2023-compressgraph, dhulipala-2019-aspen, fuchs-2022-sortledton, su-2025-revisiting, boldi-2004-webgraph, brisaboa-2009-k2trees]
cited_by: []
---
**Problem and contract.** Insert and delete edges in a CompressGraph-style rule grammar
without decompressing it. The decompressed graph after updates must equal the updated graph
(Definition 1).

**How it works.** Adjacency lists stay separate in the root rule (Theorem 1). An index list
per vertex samples (neighbour, path of rule offsets) every I = 10 entries up to depth D = 10;
lookup is binary search, then a bounded scan (Theorem 2). Insertions go to an uncompressed,
sorted delta buffer; at 100,000 edges it is compressed into an L1 subgraph; 10 L1 subgraphs
merge into L2 (§5.3). Deletions copy-on-write the affected rules, then background "rule
folding" and recompression every 100,000 deletions (§5.4).

**Results, with their conditions.** i7-12700K, 128 GB, 20 threads for batch updates. Seven
graphs chosen for "degree ≥ 100" regularity (Table 1: pkustk14, coPapers DBLP and Citeseer,
dielFilterV3clx, RM07R, hollywood-2009, sk-2005), plus LDBC SNB SF10 and R-MAT.
- Compression ratio over CSR on those graphs: 2.30 (hollywood) to 11.40 (RM07R); sk-2005 5.67
  (Table 1).
- Peak RSS, 100,000 updates (Table 4): sk-2005 30,404 MB against WebGraph decompress-recompress
  34,020 MB, Aspen 45,568 MB, Sortledton 65,810 MB; "50.1% less than the best dynamic
  compressed system" on average.
- Batch of 100,000 updates: orders of magnitude faster than decompress-recompress; 2.86×
  faster than Teseo, 5.24× than Sortledton; Spruce is faster (Fig. 9).
- LDBC SF10 update workloads: 35.4× Sortledton's throughput at 62.7% of its memory, helped by
  "shallower compression rules" on that graph (§6, Fig. 12).

**Limits.** Dense graphs by selection; the authors advise compressing a delta only when its
edges exceed its vertices by about two orders of magnitude (§5.3). No social graph of our kind
for size. Rule ids and order inherit CompressGraph's non-determinism (`chen-2023-compressgraph`).

**Takeaways for Everygraph.** No change to r5's verdict on rule compression (monitor, § 3).
For r9 nothing changes either: its update design is a base plus an uncompressed sorted delta
plus periodic merges in two levels, which is the base-plus-segments shape already in T19 and
m9-04; the paper measures it only on a rule base. So r9 need not cite it.

**Safe claims and do-not-claim.** Safe: on graphs of average degree ≥ 100, direct updates on
a rule-compressed graph kept peak memory at 30.4 GB for sk-2005 against 45.6 GB for Aspen and
65.8 GB for Sortledton (Table 4). Do not claim: any compression ratio on sparse social graphs.

**Citation leads.** GraphZIP; ZipG; dynamic k²-tree; Spruce (carded by r9).

**Decision proposed.** monitor (with the rule tier).
