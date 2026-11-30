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
read: full
read_parts: [§1–10 (all), Figs. 1–10, Tables 1–3; round 2 read §1–2, §6 and the tables, round 3 (2026-11-30) read the rest and re-read §6.3]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [heer-2024-mosaic]
---
**Problem and contract.** Pan/zoom scatterplots ("SSV") of 10⁷–10⁹ objects with a
declarative grammar. Layout goals (G3): no or bounded overlap (θ), a mark budget K per
viewport, **zoom consistency** ("if one object is visible on zoom level i … it should
stay visible on all levels j > i", G3-c), and abstraction quality (G3-d). Interactive goal:
response under 500 ms (G4-b).

**How it works.**
- *Single node (§6.2).* Distance between marks is the normalized chessboard distance
  (ncd); every pair must have ncd ≥ θ; θ also enforces the budget K by a binary search.
  Bottom-up clustering: start one cluster per object below the deepest level; build level
  i by visiting the clusters of level i + 1 **in importance order** and merging each into
  its nearest cluster of level i if their ncd < θ, else adding it. Zoom consistency
  follows by induction. O(n log n) per level with an R-tree.
- *Distributed (§6.3).* KD-tree partitions with about M = 2 M objects each (Step 1);
  the single-node algorithm runs on each partition in parallel (Step 2); then the KD
  splits are processed bottom-up (Step 3): only clusters within θ of a split are
  visited, **in coordinate order along the split**, each compared with the last added
  cluster; when two are closer than θ the less important one merges into the other.
  The partitioning is computed once at the bottom level and reused for all levels.
- *Serving (§6.4).* One PostgreSQL/Citus table per partition and level, a GiST index on
  the mark box, viewport queries to the partitions that intersect it; the top L levels
  are merged into one table.

**Results, with their conditions.** Google Cloud Kubernetes, n1-standard-8 nodes (8 vCPU,
30 GB), 8 partitions per node (§8.1).
- Serving, 95th percentile (Table 1): data fetch 14–32 ms; network 1 ms, but 223–254 ms
  for the taxi heatmap/contour (small θ, many marks). Synthetic SYN: under 20 ms from
  32 M to 1 B objects (Fig. 9).
- Indexing (Table 2): 1 B Reddit comments 133.8 min (circles) and 179.7 min (text);
  178.3 M taxi trips 20–22 min; 17.3 M liquor 8.2 min. **Redistributing data** is the
  largest part (94–100 min of the 1 B cases). **Border merge (Step 3) is not always
  cheap**: 61.3 min of 179.7 for Reddit text (20 zoom levels, larger marks), 18.2 min for
  Reddit circles; the largest number of clusters along one split was 16,647. Time about
  doubles when data doubles (Fig. 10).
- Authoring: 3.7–9.2× fewer specification lines than Kyrix (Table 3); the layout
  generator is 1,439 lines.

**Limits.** Points, not graphs; mark position = one object's position; a multi-node
database; static data (no incremental update); discrete levels with possible abrupt
changes; no user study.

**Takeaways for Everygraph.**
- *Zoom consistency by construction* is the same rule as our spec § 3.1 (with MSAGL.js
  and Been et al.). Ours comes from the hierarchy and `zmin`, so it needs no clustering.
- **Correction (round 3).** Round 2 called Kyrix-S's "partition, then fix the borders"
  the bounded-memory form of our global greedy label rule. It is not. Step 3 resolves
  border conflicts in coordinate order against the last added cluster, not in the global
  importance order, so the result depends on where the KD splits fall — and the splits
  depend on M, the memory per partition. For us that would make labels depend on the
  memory budget, which spec § 3 forbids ("never on which tile … or which budget").
  The pattern that keeps our bytes is blelloch-2012's schedule with a border exchange.
- *Data movement dominates offline cost* (Table 2), as in the lab tracer: sort once,
  reuse the partitioning across levels, then stream. This supports one Hilbert sort for
  all zooms (synthesis § 1.2 item 2).
- *Merge top levels into one table* is the same idea as PMTiles' small top zooms in the
  root directory: few, small, always-fetched tiles.

**Safe claims and do-not-claim.** Safe: "Kyrix-S serves zoom-consistent scatterplots of
10⁹ points with p95 fetch ≤ 32 ms from a multi-node database (Table 1), built offline in
under 3 hours (Table 2)". Do not say its border fix-up preserves a global greedy order;
do not compare its times with a single-machine graph map.

**Citation leads.** Kyrix (EuroVis 2019, row 136 of the second citation graph);
ForeCache (Battle 2016); Guo et al. and Chen et al. (blue-noise overlap removal, refs 11,
23); Das Sarma et al. (ref 15: layout with a subset of G3 is NP-hard).

**Decision proposed.** keep as evidence for zoom consistency and for "sort once, reuse
the partition"; **reject** its border fix-up as the model for our label stage.
