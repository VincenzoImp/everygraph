---
id: jonker-2017-graphmapping
title: "Graph mapping: Multi-scale community visualization of massive graph data"
authors: David Jonker, Scott Langevin, David Giesbrecht, Michael Crouch, Nathan Kronenfeld
year: 2017
venue: Information Visualization 16(3):190–204 (online 2016)
doi: 10.1177/1473871616661195
record: crossref doi:10.1177/1473871616661195
fulltext: journal version closed (SAGE 403 on 2026-11-26; no OA copy known). Read instead the 2015 workshop version (Langevin et al., uncharted.software) and the code.
local: /home/tux/graphlab/papers/maps/2015-langevin-multiscale-community-tiles.pdf sha256:c55f135245d3783a692c4ab4ca17b960f938a1bd7e83e3e4396c86785331cb2a
code: https://github.com/unchartedsoftware/aperture-tiles @ ec24b6ef6828f84e5698df555001d8fac2f9dd60 (MIT, Oculus Info 2014); last commit 2018-05-24
read: code
read_parts: [2015 workshop paper read in full on 2026-11-25 (sota-maps.md); docs/src/docs/development/advanced/graph-tiling/readme.md (913 lines, read); tile-generation/src/main/scala/com/oculusinfo/tilegen/graph/util/HierarchicFDLayout.scala lines 1–235, 320–400; graph/cluster/* file list]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** The closest published pipeline to ours: a community hierarchy
(distributed Louvain), a recursive layout of each community inside its parent's circle,
and a tile pyramid served as a web map. The journal version is closed; this card reads
the system through its code.

**How it works (code).**
- *Hierarchy:* `graph/cluster/LouvainCore.scala`, `HDFSLouvainRunner.scala` (Spark GraphX),
  one directory `level_k` per level; a parent's id and label are those of its child with
  the highest weighted degree (docs, "Hierarchical Clustering").
- *Layout:* `HierarchicFDLayout.determineLayout` works top-down, one Spark stage per
  level (line 91 loop). For each level it `groupByKey`s the nodes by parent, joins the
  intra-community edges and the parent's bounding box, and runs a force-directed layout
  of the whole community inside one task (`forceDirectedLayouter.run`, lines 176–212).
  Communities are circles sized by internal node count; `nodeAreaPercent` (default 20 %)
  sets the share of the parent's area given to children; `communitySizeThres` drops small
  communities "to speed up layout of very large parent communities" (lines 47–49); leaf
  communities below `isolatedDegreeThres` go to an outer spiral. Per level it records radii
  and a "minimum recommended zoom level" so that a parent's radius is about one tile
  (docs, "a parent community radius to correspond to approximately one tile length").
- *Tiles:* `CSVGraphBinner` makes heat-map tiles of nodes and of edges separately. Edges
  are rasterized as line segments into bins; at each zoom, edges longer than 1,024 bins
  (4 tiles) or shorter than 2 bins are dropped unless `drawends` fades long lines near
  their ends (docs, "Edge Length Considerations"). Hierarchy levels are assigned to zoom
  ranges by configuration (`oculus.binning.source.levels.N`, `oculus.binning.levels.N`).
  `GraphAnalyticsBinner` adds per-tile records of the top communities with statistics.

**Results.** None with cost or quality in the material read (2015 paper: Amazon graph,
2.37 M nodes, 9.9 M links, no time or memory).

**Limits.** One task holds a whole community and its edges (a giant community is one
task); edges are dropped by length at each zoom without counting what was dropped;
experimental status ("considered experimental", docs line 15); abandoned in 2018.

**Takeaways for Everygraph.**
- *Prior art, again:* hierarchy → recursive in-parent circles → tiles, with the zoom of a
  level chosen so that a parent's radius is about one tile — the same idea as our `zmin`
  from `open_px`. For the patent file (m8-10), add the code and its 2014 MIT licence date.
- *A cautionary design:* dropping edges by on-screen length per zoom, silently, is what
  our "omitted" counts and caption exist to avoid. Keep it as the counter-example.
- *Pipeline:* top-down, level by level, each parent independent: the same parallel
  structure as ours, with Spark shuffles where we would use contiguous id ranges (if node
  ids follow the hierarchy DFS order). No technique here reduces our memory below what
  sota-maps Challenge 4 already proposed.

**Safe claims and do-not-claim.** Safe: "Uncharted's Aperture Tiles (MIT, 2014–2018) laid
out a Louvain hierarchy as nested circles and served it as tiles". Do not claim any
scale or speed for it beyond the 2015 paper's graph sizes.

**Citation leads.** The journal version's citers (OpenAlex); "Kyrix-S" and other
"scalable details-on-demand" systems; Uncharted's later "salt" library (Spark tiling).

**Decision proposed.** reject as a technique source beyond what is already adopted;
keep as prior art.
