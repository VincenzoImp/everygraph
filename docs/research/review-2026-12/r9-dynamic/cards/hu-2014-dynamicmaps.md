---
id: hu-2014-dynamicmaps
title: "Embedding, Clustering and Coloring for Dynamic Maps"
authors: Yifan Hu, Stephen G. Kobourov, Sankar Veeramoni
year: 2014
venue: Journal of Graph Algorithms and Applications 18(1) (PacificVis 2012 conference version)
doi: 10.7155/jgaa.00315
record: crossref:10.7155/jgaa.00315
fulltext: http://yifanhu.net/PUB/HuKobourovVeeramoni2014.18.1.pdf
local: /home/tux/graphlab/papers/dynamic/2014-hu-dynamic-maps-jgaa.pdf sha256:5cd70e61c1fc496f3ca782036aeec2ef639bcb6b813f2d9264d8ccf7b42bdf82
code: none (Graphviz-based)
read: partial
read_parts: [§1, §3 clustering heuristic and Rand distance, §4 colour matching (Hungarian) and its evaluation, §5 Procrustes and the s = 0.5 blend, displacement numbers]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [mashima-2011-dynamicmaps]
---
**Problem and contract.** Keep a GMap-style map (clusters drawn as countries) stable
when the graph changes: positions, cluster membership and colours.

**How it works.** (1) Clustering warm-started from the previous one (the first modularity
level only merges pairs that were together before) (§3). (2) Colours: maximum-weight
bipartite matching between old and new clusters by overlap, solved by the Hungarian
algorithm (§4). (3) Layout: start from previous positions, then a Procrustes
transformation (rotation, scale, translation) to the previous drawing, with the scale
blended (s = 0.5) because scaling compounds (§5). New nodes start at their closest
surviving node.

**Results, with their conditions.** Rand distance between successive clusterings 0.0631
without the heuristic, 0.0252 with it (§3; DNA data, 39 nodes, 100 steps). Nodes keeping
their colour: 16.4 → 34.27 of 39 (DNA) and 4.55 → 78.27 of 100 (TV, 38 map pairs)
(§4). Mean node travel 21.41 → 13.19 → 8.43 pixels for independent, initialised, and
Procrustes-aligned layouts (§5). All confirmed at the text.

**Limits.** Graphs of tens to a hundred nodes; no user study.

**Takeaways for Everygraph.** The core recipe for C7 (anchored map update): match regions
by maximum overlap with a fixed tie-break, inherit identity and colour, align positions.
For the `.egmap` this needs a region identity that survives a rebuild: region ids today
are positional (breadth first, larger first; egmap § 3.2), so they change when sizes
change. A u64 `regions.key` array and an `anchor` metadata key can be added in a minor
version (egmap § 5.1: readers ignore unknown arrays; § 8: a minor version may add an
array or a key), so no reservation is needed now. Pass to r4.

**Safe claims and do-not-claim.** Safe: "Overlap matching kept 78 of 100 node colours
against 4.55 at random (Hu et al., TV data)." Do not generalize from ≤ 100-node graphs.

**Citation leads.** Mashima et al.; GMap (Gansner, Hu, Kobourov 2010); TwitterScope.

**Decision proposed.** adopt the recipe for the research issue on map updates (C7).
