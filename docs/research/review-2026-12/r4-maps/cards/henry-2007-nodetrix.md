---
id: henry-2007-nodetrix
title: "NodeTrix: a Hybrid Visualization of Social Networks"
authors: Nathalie Henry, Jean-Daniel Fekete, Michael J. McGuffin
year: 2007
venue: IEEE TVCG 13(6) (InfoVis 2007); INRIA research report 6183
doi: 10.1109/TVCG.2007.70582
record: unpaywall doi:10.1109/TVCG.2007.70582 (OA copies: arXiv 0705.0599, HAL)
fulltext: https://arxiv.org/abs/0705.0599 (research report version)
local: /home/tux/graphlab/papers/r4-maps/2007-henry-nodetrix.pdf sha256:7bac99194e5ca1b9bde012355310989206a8f0910cd1827145e01388ad7003d0
code: none
read: partial
read_parts: [abstract, §1–2 (motivation: globally sparse, locally dense), the aggregation model (§3 start)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Social networks are "globally sparse and locally dense";
node-link fails inside dense communities and around hubs, matrices waste space on sparse
parts. NodeTrix draws dense communities as adjacency matrices and the sparse links between
them as node-link edges attached to matrix rows and columns.

**How it works.** An underlying graph and an aggregated graph of aggregate nodes (§3);
the user drags nodes into matrices, merges and splits them; links between matrices
attach to the row or column of the member (report §3–4, skimmed).

**Results.** Case studies on co-authorship networks (InfoVis); scale of hundreds to a few
thousand nodes (not checked at a table).

**Limits.** Manual grouping; small graphs.

**Takeaways for Everygraph.** Our two "edge" views already split the same way: the
sibling matrix for dense coupling among a parent's children (the region level), and
selection links for sparse detail. NodeTrix suggests the third: *a region opened as a
matrix of its members* when it is small and dense (≤ ~200 nodes), ordered by the map
order. Cost: viewer-only from `adjacency.*` chunks (one region = one map-order range,
F2). Test: on lj, the share of finest regions with density above 0.3 and ≤ 200 nodes.

**Safe claims and do-not-claim.** Safe: the hybrid design and its motivation. Do not
claim a measured advantage at our scale.

**Citation leads.** MatrixExplorer (Henry & Fekete 2006); ZAME; Okoe et al. 2017
(node-link vs matrix, read earlier); "TreeMatrix"; GD literature on hybrid drawings
(NodeTrix planarity, Di Giacomo et al.).

**Decision proposed.** experiment (cheap count on lj) before a viewer issue.
