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
read: full
read_parts: [§1–7, Figs. 1–7 (TVCG version supplied by the owner, /home/tux/graphlab/papers/found/10_1109_TVCG_2007_70582.pdf sha256:4a838bb78eb94e924207a624e599c3206a401bcdcb14de1dd8c44e421bfcfb89); round 1 read the arXiv report partly]
retrieved: 2026-11-30 (full text read in round 2)
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Social networks are "globally sparse and locally dense";
node-link fails inside dense communities and around hubs, matrices waste space on sparse
parts. NodeTrix draws dense communities as adjacency matrices and the sparse links between
them as node-link edges attached to matrix rows and columns.

**How it works.** One level of aggregation: an underlying graph and an aggregated graph,
each underlying node in exactly one aggregate (§ 3.1). The aggregated graph gets a LinLog
layout; aggregates with more than one node are drawn as matrices; underlying links are
drawn from the member's row or column on any of the four sides, with a thickness slider
that merges them into aggregate bands (§ 3.2). Grouping is manual (lasso, drag in and
out); an animated node-link → matrix transition (§ 5). Matrix rows are not reordered
automatically.

**Results.** One case study: the largest component of the InfoVis 2004 co-authorship
network, 122 vertices and 311 edges (§ 6); "cross" and "block" collaboration patterns
found by the authors. No formal evaluation ("we plan to perform formal evaluations").

**Limits.** Manual grouping; one level; ≤ hundreds of nodes; no user study.

**Takeaways for Everygraph.** Our two "edge" views already split the same way: the
sibling matrix for dense coupling among a parent's children (the region level), and
selection links for sparse detail. NodeTrix suggests the third: *a region opened as a
matrix of its members* when it is small and dense (≤ ~200 nodes), ordered by the map
order. Cost: viewer-only from `adjacency.*` chunks (one region = one map-order range,
F2). Test: on lj, the share of finest regions with density above 0.3 and ≤ 200 nodes.

**Safe claims and do-not-claim.** Safe: the hybrid design and its motivation. Do not
claim a measured advantage at any scale: the paper has a 122-node case study only.

**Citation leads.** MatrixExplorer (Henry & Fekete 2006); ZAME; Okoe et al. 2017
(node-link vs matrix, read earlier); "TreeMatrix"; GD literature on hybrid drawings
(NodeTrix planarity, Di Giacomo et al.).

**Decision proposed.** experiment (cheap count on lj) before a viewer issue.
