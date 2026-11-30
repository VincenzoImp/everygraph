---
id: linhares-2022-largenetvis
title: "LargeNetVis: Visual Exploration of Large Temporal Networks Based on Community Taxonomies"
authors: Claudio D. G. Linhares, Jean R. Ponciano, Diogenes S. Pedro, Luis E. C. Rocha, Agma J. M. Traina, Jorge Poco
year: 2022
venue: IEEE TVCG (VIS 2022)
doi: 10.1109/TVCG.2022.3209477
record: unpaywall doi:10.1109/TVCG.2022.3209477; arXiv 2208.04358
fulltext: https://arxiv.org/abs/2208.04358
local: /home/tux/graphlab/papers/r4-maps/2022-linhares-largenetvis.pdf sha256:f1f5ed0308f8051700c74171bb7245f5ee550349fe8e8bcfa868963c6c7dfa25
code: none read
read: partial
read_parts: [abstract, Fig. 1 caption, §1, §2 (taxonomies)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Overview of temporal networks through community taxonomies:
a temporal taxonomy (frequency × dispersion of intra-community edges), an evolution
taxonomy (grow, shrink, merge, split, …, after Pereira et al.), linked to a node-link view
and a temporal activity map.

**How it works.** Four linked views: a taxonomy matrix (summary), a global view of
evolution, a node-link diagram, a temporal activity map (Fig. 1).

**Results.** Designed for "temporal networks with up to a few thousand nodes and
timestamps" (Fig. 1 caption).

**Limits.** Small scale.

**Takeaways for Everygraph.** The scale is far below ours; the idea that carries is to
*classify communities and show the class counts as the overview* (a taxonomy matrix),
which scales with the number of communities, not nodes. For the time strip (#79) and
for comparing partitions over windows (#64), per-region classes (stable, growing,
splitting) are a cheap region layer. The earlier review flagged it as missed: the gap is
closed with "idea only".

**Safe claims and do-not-claim.** Safe: the design and the stated scale. Do not call it
a large-graph system.

**Citation leads.** Pereira et al. community evolution taxonomy; Ponciano temporal
taxonomy; r9-dynamic owns the temporal side.

**Decision proposed.** monitor; pass to r9-dynamic.
