---
id: gansner-2010-gmap
title: "GMap: Visualizing Graphs and Clusters as Maps"
authors: Emden R. Gansner, Yifan Hu, Stephen G. Kobourov
year: 2010
venue: IEEE PacificVis 2010 (preprint arXiv 0907.2585, "GMap: Drawing Graphs as Maps")
doi: 10.1109/PACIFICVIS.2010.5429590
record: crossref doi:10.1109/PACIFICVIS.2010.5429590 (pp. 201–208); arXiv 0907.2585v1
fulltext: https://arxiv.org/abs/0907.2585 (the copy read is the arXiv preprint)
local: /home/tux/graphlab/papers/maps/2010-gansner-gmap.pdf sha256:eebe63c64f73356034ce0b50ddc88d780af3b54d6cd54a5753e4bf67c472dde7
code: Graphviz gvmap (not read)
read: full
read_parts: [§1–6 of the arXiv preprint, Figs. 1–6; the label-only figure pages skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [auber-2013-gospermap, pang-2019-mapsvstreemaps]
---
**Problem and contract.** Draw a clustered graph as a geographic-looking map: countries
are clusters, borders irregular, lakes where points are far apart.

**How it works.** Embed (sfdp/MDS) → cluster (modularity or k-means) → Voronoi of the
nodes plus ≈ 40|V| points around label boxes and |V|–40|V| random points at distance ≥ r →
merge cells of a cluster (§ 3). Area is set by label size, not by data. O(|V| log |V|);
440,000 nodes in 4 min, one thread (footnote 2). Colouring: blend ColorBrewer base
colours into |clusters| shades, then permute them so that touching countries get distant
shades (spectral order on the country graph, then greedy swaps; § 5).

**Results, with their conditions.** Examples only (GD co-authorship 509 nodes, trade 209
countries, books 913 nodes); no user study, no metric. The paper itself shows a cluster
split into three disjoint regions coloured alike (§ 5).

**Limits.** Map shapes come from random points; area does not encode data; contiguity of
a cluster is not guaranteed; no nesting or zoom.

**Takeaways for Everygraph.**
- Colour in GMap is chosen to separate neighbours, so it carries no meaning — the
  opposite reading of what users infer (fabrikant-2006-regions, cited by r10-users: same
  hue read as related). If we keep "five reused colours" (approved), the legend must say
  colour only separates neighbours (r10 M1).
- Map-likeness here is decoration over a layout; it adds borders where the data have
  none. Evidence for not adding cartographic decoration (coastlines, lakes) to our map.

**Safe claims and do-not-claim.** Safe: "GMap colours adjacent clusters for contrast,
not meaning". Do not cite it for readability: no evaluation.

**Citation leads.** Mashima, Kobourov, Hu 2012 (dynamic maps); Gronemann & Jünger 2012
(topographic maps); Kobourov et al. 2014 (map-based visualization study, MapSets).

**Decision proposed.** reject (as a design); cite for the colour legend rule.
