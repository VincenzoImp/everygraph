---
id: rosvall-2010-alluvial
title: "Mapping Change in Large Networks"
authors: Martin Rosvall, Carl T. Bergstrom
year: 2010
venue: PLoS ONE 5(1):e8694
doi: 10.1371/journal.pone.0008694
record: crossref doi:10.1371/journal.pone.0008694
fulltext: https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0008694
local: /home/tux/graphlab/papers/r4-maps/2010-rosvall-alluvial.pdf sha256:667c7c31282b571ec80f5b54acdf5eed13fa0acf32172c7832c1d6e09db76782
code: none read (MapEquation alluvial generator, web)
read: partial
read_parts: [abstract, introduction (bootstrap of link weights, significance clustering, alluvial diagrams)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Compare community partitions of a network across time (or
across runs) and tell real structural change from noise.

**How it works.** A parametric bootstrap resamples link weights (not nodes) to build
bootstrap networks; each is partitioned; a module is "significant" when its core nodes
stay together in most bootstrap partitions (significance clustering). An **alluvial
diagram** draws each partition as a column of stacked blocks (modules, height ∝ size)
and the flows of nodes between columns as bands, highlighting splits, merges and the
significant cores (introduction and figures).

**Results.** Applied to citation networks of science over time (case study, not a
benchmark).

**Limits.** Bootstrap cost is one full community detection per sample; the alluvial
diagram is readable for tens of modules per column, not thousands.

**Takeaways for Everygraph.**
- *The comparison view for #64 (NMI/ARI/contingency) is the alluvial diagram* of the
  contingency table, at one hierarchy level and restricted to the top-k blocks per column
  with an "other" block; exact flows come from the contingency table, no layout needed.
- *Significance by resampling* is the statistical counterpart of #78's degree-preserving
  shuffle and of #117's seed stability: the three answer different questions (is the
  structure above chance; is it robust to noise in weights; is it robust to the seed).
  The map's "weak level" flag (F3) should say which one it used.

**Safe claims and do-not-claim.** Safe: the method and the diagram. Do not claim it
scales to a bootstrap of Friendster (cost not measured here).

**Citation leads.** Infomap-based alluvial generator; later "significance clustering"
works; Sankey/alluvial evaluations in VIS.

**Decision proposed.** adopt the alluvial diagram as the visual of #64's comparison
(viewer or notebook), top-k bounded.
