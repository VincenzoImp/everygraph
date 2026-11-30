---
id: woodburn-2019-hierarchyeval
title: "Interactive Visualisation of Hierarchical Quantitative Data: An Evaluation"
authors: Linda Woodburn, Yalong Yang, Kim Marriott
year: 2019
venue: IEEE VIS 2019 (short paper)
doi: 10.1109/VISUAL.2019.8933545
record: openalex search 2026-11-30 (doi 10.1109/visual.2019.8933545); arXiv 1908.01277v3
fulltext: https://arxiv.org/pdf/1908.01277
local: /home/tux/graphlab/papers/r4-maps/round2/2019-woodburn-hierarchyeval.pdf sha256:92e130659f5be49b3d644cb9dc46f077af0a95de8463346b02ddb44c7f7e7324
code: https://github.com/ProcessFit/DataVis (not read)
read: full
read_parts: [§1–5, Figs. 1–3]
retrieved: 2026-11-30
area: r4-maps
cites: [kong-2010-treemapperception]
cited_by: []
---
**Problem and contract.** Compare treemap (containment), icicle plot and sundown chart
(adjacency) for hierarchical quantitative data with the same navigation (overview +
detail, zoom in place, breadcrumbs), WebGL, 7,548-node CHI Browse-Off tree, 15 levels.

**How it works.** Pilot n = 6 (sunburst dropped). Controlled study n = 12, within
subjects, counterbalanced, 26-inch 2560×1440 display; tasks: navigate to a node (Q1),
compare two sizes (Q2), name the relation of two nodes (Q3), find the least common
ancestor (Q4).

**Results, with their conditions.** Q3 accuracy 97.2 % (icicle, sundown) vs 91.4 %
(treemap), Friedman p = .0498 (post hoc p = .0855). Times: Q1 32.6 / 35.2 / 53.0 s;
Q3 20.0 / 20.6 / 44.2 s (treemap slower, p < .0001); Q4 20.3 (icicle) vs 33.0 s
(treemap). Q2 size comparison: no difference — all views had a scale. Treemap least
preferred. Leaf values were random.

**Limits.** n = 12, students and staff, one dataset, random values.

**Takeaways for Everygraph.**
- Containment layouts (treemaps, and by extension nested discs) are slower for
  structure tasks (relation, common ancestor) than adjacency layouts. Our map is a
  containment layout; the coverage-table row "treemap / icicle / sunburst" (NONE) should
  be an icicle beside the map for structure questions, fed by the region table. Cost
  small; where: m5-06 or after 0.1 (m4-08 visual side).
- A scale or exact count removes the size-comparison gap: put counts in labels.

**Safe claims and do-not-claim.** Safe: "in a 12-person study, a treemap was about 2×
slower than an icicle plot for hierarchy-relation tasks". Do not claim nested discs were
tested.

**Citation leads.** Barlow & Neville 2001; Stasko et al. 2000; Lu & Fogarty 2008
(cascaded treemaps).

**Decision proposed.** adopt (icicle view of the region tree as a linked view).
