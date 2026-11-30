---
id: li-2026-ncp
title: "NCP: Neighborhood-Preserving Non-Uniform Circle Packing for Visualization"
authors: Duan Li, Jun Yuan, Xinyuan Guo, Xiting Wang, Yang Liu, Weikai Yang, Shixia Liu
year: 2026
venue: Computational Visual Media (2026), arXiv 2602.00668
doi: 10.26599/cvm.2025.9450499
record: crossref doi:10.26599/cvm.2025.9450499; arXiv 2602.00668v1
fulltext: https://arxiv.org/abs/2602.00668
local: /home/tux/graphlab/papers/maps/2026-ncp-neighborhood-preserving-circle-packing.pdf sha256:0fc4c4ebc72e2f86c6c832d724dab079ca20784f588171f52f532c242dc0d1cf
code: https://github.com/NCP-2024/NCP (not read)
read: full
read_parts: [§1–7, Tables 1–2, Figs. 1–15; supplement not read]
retrieved: 2026-11-30
area: r4-maps
cites: [goertler-2018-bubbletreemaps, nocaj-2012-voronoitreemaps]
cited_by: []
---
**Problem and contract.** Pack non-overlapping circles with radius ∝ a value, one level of
clusters, so that similar items touch (neighbourhood), clusters are compact and convex.

**How it works.** t-SNE projection → Delaunay planar graph (the neighbourhoods to keep)
→ power-diagram compaction per k-means cluster (capacity-constrained cells; centroid
instead of inscribed-circle centre for speed) with moves that keep graph edges → Box2D
force refinement toward convex cluster hulls. A continuation method adds the objectives
one at a time (§ 4).

**Results, with their conditions.** Eight datasets, 151–1,083 circles (Table 1): NP₁ 0.360
(NCP) vs 0.318 (force only) vs 0.259 (front-chain), compactness 0.874 vs 0.880 vs 0.851,
convexity 0.811 vs 0.807 vs 0.538 (large radius variance). 0.2–2.0 s on an i9-13900K
(Table 2). User study, 16 visualization-experienced participants, 9 datasets, within
subjects: cluster and outlier identification better than the circle-packing baselines and
**not different from scatterplots**; value comparison no significant difference (Fig. 13).
Authors' caveat: compactness "potentially draw[s] outliers that originally deviated from
clusters back toward the cluster boundaries, making some of them harder to identify"
(§ 5.3.2). Expert E3: front-chain packing makes "arc-shaped clusters" that suggest an
inside-to-outside order that the data do not have (§ 6.1).

**Limits.** One level; ≤ 1,083 circles ("typically does not exceed one thousand");
parameters by grid search; t-SNE start is not deterministic as used.

**Takeaways for Everygraph.**
- A packing's artefacts are read as data: arcs read as order, compaction pulls outliers
  in. The same applies to our packing (spiral or front order of siblings). m5-12's
  caption must say that sibling order and the gaps inside a region carry no meaning,
  unless stress placement gives them one.
- Evidence that removing empty space does not by itself hurt cluster reading at ≤ 10³
  items — but it is one level, experts only, and no test of containment depth.

**Safe claims and do-not-claim.** Safe: "a 16-person study found compact neighbourhood-
preserving packing as good as scatterplots for cluster and outlier tasks at ≤ 10³ items".
Do not extend it to nested, deep or zoomable maps.

**Citation leads.** Zhao et al. (power-diagram circle packing); MosaicSets 2023; Liang et
al. (compactness measure); ArchExplorer.

**Decision proposed.** monitor.
