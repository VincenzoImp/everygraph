---
id: tao-2021-kyrixs
title: "Kyrix-S: Authoring Scalable Scatterplot Visualizations of Big Data"
authors: Wenbo Tao, Xinli Hou, Adam Sah, Leilani Battle, Remco Chang, Michael Stonebraker
year: 2021
venue: IEEE TVCG 27(2):401–411 (VIS 2020)
doi: 10.1109/TVCG.2020.3030372
record: crossref doi:10.1109/TVCG.2020.3030372; arXiv 2007.15904
fulltext: https://arxiv.org/abs/2007.15904
local: /home/tux/graphlab/papers/r4-maps/2021-tao-kyrixs.pdf sha256:037021264ad83c3b2ea17fa93870cbd7d049a271d4141bd28c0f100b1734ad2d
code: https://github.com/tracyhenry/Kyrix (not cloned)
read: partial
read_parts: [abstract, §1–2, design goals G3 (density, overlap, zoom consistency, abstraction quality), layout algorithm (hierarchical clustering, KD-tree partition and split processing), offline indexing and online serving results (Tables 1–2)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Pan/zoom scatterplots of 10⁸–10⁹ objects with a bounded mark
density per view, no overlap, and **zoom consistency** ("if one object is visible on
zoom level i, it should stay visible on all levels j > i", G3-c), served from a database.

**How it works.** Offline: data is spatially partitioned (KD-tree) across a multi-node
database; the layout of marks per zoom level is a **bottom-up hierarchical clustering**:
start with one cluster per object below the deepest level; build level i by merging the
clusters of level i + 1, visiting them by the importance of their representative object
and merging when their distance is below θ. Consistency follows by induction. Partitions
cluster in parallel; clusters near partition borders are merged afterwards along KD-tree
splits, bottom-up, considering only clusters within θ of the split, greedily in
coordinate order. Online: a spatial index per level answers viewport queries.

**Results, with their conditions.** Online response under 500 ms at the 95th percentile
for 1 B Reddit comments and 178.3 M taxi trips (abstract, Table 1). Offline indexing
under 3 hours for every example; redistributing data to partitions (I/O) was the largest
part; indexing time roughly doubles when data doubles (Table 2, Fig. 10). Multi-node
database (machine details not checked in this pass).

**Limits.** Points, not graphs; needs a distributed database; θ and importance are
parameters.

**Takeaways for Everygraph.**
- *Zoom consistency by bottom-up construction* is the third independent design that
  reaches the same rule as our spec § 3 (with MSAGL.js and Been et al.): what is visible
  at a coarse zoom must stay visible deeper. Ours gets it from the hierarchy for free.
- *Partition-parallel, border-fix-up afterwards* is the bounded-memory form of a global
  greedy rule: process spatial partitions independently, then resolve only the items
  within a distance of each split. It is the pattern for our build-time labels (see
  blelloch-2012-greedymis), where conflicts are local to box size.
- *Offline cost is dominated by data movement* (repartitioning), as in our lab tracer:
  sort once, then stream.

**Safe claims and do-not-claim.** Safe: "Kyrix-S serves zoom-consistent scatterplots of
1 B points under 500 ms p95 from a multi-node database (Table 1)". Do not compare with a
single-machine graph map.

**Citation leads.** Kyrix (EuroVis/SIGMOD demo 2019); ForeCache (Battle 2016); Chen et
al. on overlap removal in scatterplots; "visual density budget" works (refs 15, 23, 43).

**Decision proposed.** adopt the partition-then-border-fix pattern for the label stage of
#69.
