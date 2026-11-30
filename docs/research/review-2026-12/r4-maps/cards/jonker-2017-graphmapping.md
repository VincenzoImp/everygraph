---
id: jonker-2017-graphmapping
title: "Graph mapping: Multi-scale community visualization of massive graph data"
authors: David Jonker, Scott Langevin, David Giesbrecht, Michael Crouch, Nathan Kronenfeld
year: 2017
venue: Information Visualization 16(3):190–204 (online 2016)
doi: 10.1177/1473871616661195
record: crossref doi:10.1177/1473871616661195
fulltext: owner download (SAGE), 2026-11-30
local: /home/tux/graphlab/papers/r4-maps/2017-jonker-graphmapping.pdf sha256:b15fa8bcd669502cbdd54d610941f96d1795d5d6828389f39708d0516f5f83db; workshop version: /home/tux/graphlab/papers/maps/2015-langevin-multiscale-community-tiles.pdf
code: https://github.com/unchartedsoftware/aperture-tiles @ ec24b6ef6828f84e5698df555001d8fac2f9dd60 (MIT, Oculus Info 2014); last commit 2018-05-24
read: full
read_parts: [journal §1–end, Tables 1–2, Figs. 1–10 (references skimmed); code: docs/src/docs/development/advanced/graph-tiling/readme.md (913 lines), tile-generation/.../graph/util/HierarchicFDLayout.scala lines 1–235, 320–400, graph/cluster/* file list]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** The closest published pipeline to ours: a Louvain community
hierarchy, a recursive force-directed layout of each community inside its parent's
circle, and tile pyramids served as a web map with separate node, intra-link,
inter-link, community and label layers.

**How it works.**
- *Hierarchy:* Louvain with per-community metadata; the label of a community is its child
  of highest weighted degree, so "this node labeling serves as a 'landmark' on each zoom
  level" (Labels). Code: `LouvainCore.scala`, `HDFSLouvainRunner.scala` (Spark GraphX).
- *Layout:* top-down, one Spark stage per level, each parent's children laid out in one
  task by a modified Fruchterman–Reingold with radius-aware repulsion (ForceAtlas2),
  quadtree approximation, adaptive cooling, then scaling into the parent's circle;
  sparsely connected communities go to an outer spiral (Hierarchical graph layout; code
  `HierarchicFDLayout.determineLayout`, lines 91, 176–212). Per-level radii set the zoom
  at which each level is "reasonably visible".
- *Tiles:* 256 × 256 bins per tile; values aggregated per bin; separate pyramids per
  element type. "Links that are too difficult to discern (e.g. links to off-screen nodes,
  to lower levels of the community hierarchy, or between two very close endpoints) can be
  omitted" (Graph tile generation); the code drops edges by on-screen length per zoom
  without a count (docs, "Edge Length Considerations").

**Results, with their conditions** (Table 1; clustering on one 2.3 GHz Opteron core with
4–32 GB; layout and tiles on 5 nodes × 32 cores, 256 GB each).
- Barabási 1 M / 10 M nodes: clustering 83 s / 780 s, layout 127 s / 520 s, tiles
  1,872 s / 5,598 s. Watts–Strogatz 1 M / 10 M: 594 / 4,231 s, 279 / 1,139 s, 385 / 887 s.
- **Amazon affinity graph (2.3 M nodes, 9.9 M links): layout 29,300 s**, two orders of
  magnitude above synthetic graphs of the same size. Cause: one task held one leaf
  community of hundreds of thousands of nodes, formed around hubs of degree 17,666, 69,007
  and 237,489; per-community force layout is quadratic in the number of children.
- Fix tried: ignore nodes of degree > B·N until hierarchy level N. Layout from over 8 h to
  under 30 min (> 90 %), clustering about 2× slower (8 → 16 min), largest community
  ≈ 250,000 → 40,000–50,000 elements, modularity 0.617 → 0.598 (Table 2). A cap on
  sub-clusters per community instead needed 35–40× more iterations and did not stop
  large communities.
- They propose about 25 children per community (from Miller's limit on distinguishable
  categories, cited, not tested) and a "variance from ideal size" measure as a secondary
  score beside modularity (Table 2).
- "On each level, the resulting proximity reflects strength of relationship"
  (Hierarchical graph layout) — stated, not measured. No user study; two qualitative
  applications (Chelsea FC Twitter, 554,430 accounts; Amazon).

**Limits.** No memory figures; one real graph for the timing problem; quality of the
hierarchy judged by modularity and evenness only; the code's experimental status
("considered experimental", docs line 15), abandoned in 2018.

**Takeaways for Everygraph.**
- *Prior art, unchanged:* hierarchy → recursive in-parent circles → tiles, with level
  visibility tied to radius — the same idea as our `zmin` from `open_px`. For the patent
  file (m8-10): journal 2016/2017, code 2014 under MIT.
- *New, measured evidence for bounded fan-out:* a single giant leaf community made the
  layout 50–100× slower than graphs of the same size, and the hubs caused it. Our map tree
  already splits large communities (`subcommunity` and `aggregate` kinds, egmap spec
  § 3.2), and r3-communities asks for bounded fan-out; this is the first published
  measurement of what happens without it. Keep the per-region child bound as a hard rule
  of the map tree (#63), and add the Amazon-like case (a few hubs of degree ≥ 10^5) to its
  test graphs.
- *Hub handling as an alternative:* delaying hubs to higher levels cut layout by > 90 % for
  a 3 % modularity loss. Our split is post hoc (map tree over the partition) and keeps the
  partition intact; that is preferable for a map whose regions must be honest. Not a
  change; a recorded alternative.
- *Cautionary design, unchanged:* omitting edges per zoom by length without a count is
  what our "omitted" counts and caption avoid. And the proximity sentence is a claim our
  m1-07 measurement contradicts at the top levels (synthesis § 11): never repeat it.

**Safe claims and do-not-claim.** Safe: "Uncharted's graph mapping (Jonker et al. 2017)
laid out a Louvain hierarchy as nested circles in tiles; on a 2.3 M-node Amazon graph one
hub-made community took the layout to 29,300 s on a 160-core cluster, and delaying hubs cut
it by over 90 % at a 3 % modularity cost (Tables 1–2)". Do not claim their proximity
sentence as evidence; it is unmeasured.

**Citation leads.** Wickramaarachchi et al. (parallel Louvain); Didimo and Montecchiani
2014 (space-filling + force layout of clusters); Chaturvedi et al. Fitted Rectangle /
donut layout; Rodrigues et al. Group-in-a-Box; Hu 2005 adaptive cooling.

**Decision proposed.** keep as prior art and as evidence for the fan-out bound; no
technique to adopt.
