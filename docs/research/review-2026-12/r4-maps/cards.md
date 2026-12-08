# r4-maps: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## abello-2021-graphcities

```yaml
title: "Graph Cities: Their Buildings, Waves, and Fragments"
authors: James Abello, Daniel Nakhimovich, Chengguizi Han, Mridul Aanjaneya
year: 2021
venue: BigVis workshop at EDBT/ICDT 2021 (CEUR Vol-2841)
doi: none
record: CEUR-WS Vol-2841 landing page (no DOI); OpenAlex lookup pending (rate-limited 2026-11-30)
fulltext: https://ceur-ws.org/Vol-2841/BigVis_5.pdf
local: /home/tux/graphlab/papers/maps/2021-abello-graph-cities.pdf sha256:bde07b6534d9e1c29cc5e50261b1b4ba5d5b9aa4779113533a57bd0bcb87cb0b
code: https://github.com/endlesstory0428/Graph-Cities @ 483c6cbf426511abc86aa950c30b3e8693b6cf6d (no top-level licence file; wave-decomposition/LICENSE.md is MIT; the decomposition ships as prebuilt static binaries, no source in the repository)
read: full
read_parts: [paper §1–11 and Table 1; repository README.md, wave-decomposition/README.md, wave-decomposition/LICENSE.md, Graph_City_Web/app_addon.js lines 150–160, 313–340, 520–535, 1580–1830 (data serving)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [abello-2022-gigacities]
```

**Problem and contract.** A visual abstraction of a graph too large to lay out: the edge
set is partitioned into maximal connected "fixed points of degree peeling" (an iterated
edge-peeling decomposition related to k-cores). Each connected fixed point is a 3D
building; a building's floors are "fragments" of its "wave" decomposition. Buildings are
bucketed by a poly-log function of their edge count and placed on a spiral; a street
network is the Delaunay triangulation of bucket positions, weighted by the vertex-set
intersection of buildings. It is not a node-link map and does not place nodes.

**How it works.** Pipeline (README "Commands"; paper §1.1, §4–7): sanitize the edge list
to a binary undirected list with union-find components (`make union`); iterative edge
fixed-point decomposition, writing `layer-X-Y.csv` files whenever a write-out buffer fills
(`wave-decomposition/README.md`, "Peel Layers"); wave and fragment decomposition per fixed
point; connected fixed points by union-find; log bucketization; per-building geometry;
the vertex-intersection "meta graph" for streets. The browser (Three.js) receives only
buildings, bushes and streets; inside a building it shows fragments. A Node.js server
(`app_addon.js`) serves precomputed JSON and, for some views, runs `make` jobs on demand
(`exec(... make GRAPH=${filename} ...)`, line ~524) — a live-mode design with the heap set
to 64 GB (`NODE_OPTIONS=--max-old-space-size=65536` in README).

**Results, with their conditions.** Friendster (65,608,366 nodes, 1,806,067,135 edges):
29,692 connected fixed points, peel value of the core 304, up to 212 waves and 3,279
fragments; the city renders in 11.82 s (Table 1). "All the elements … are built in a few
minutes (excluding I/O time)" (§1.1): no table backs this, no machine is named. The
README says the whole computation "takes about 2 hours on a 64 GB RAM commodity
computer": a project claim with no protocol.

**Limits.** No node positions, so no "where is this node" view; the street network is a
spanning tree from the selected building; the decomposition source is not public (only
static binaries); I/O excluded from the timing; no memory figure for the decomposition.

**Takeaways for Everygraph.**
- *A second hierarchy for the map is possible and cheap: the peeling (k-core-like)
  decomposition.* We already have k-core in the kernels. Fixed points give "dense core vs
  periphery" structure that our community map hides (hubs and periphery, G9 of
  sota-2026-11-26). Where: a results-as-layers overlay (core number per node, per-region
  core histogram), not a second map. Cost: small if k-core results become a layer. Test:
  on lj, the share of regions whose members span ≥ 3 core shells.
- *Summary views at building level need no layout at all*: a poly-log bucket chart of
  community sizes (our region-size distribution) answers "what sizes exist" for 10⁹ edges
  in a few KB. Where: the statistical views of the viewer.
- The on-demand `exec` of `make` with request data in the command string is a command
  injection pattern: a reminder for our live mode (#74) to never build shell commands
  from requests.

**Safe claims and do-not-claim.** Safe: "Graph Cities draws Friendster as 29,692
buildings (paper Table 1)". Do not claim "Graph Cities computes Friendster in a few
minutes" (excludes I/O, no table) or "in 2 hours on 64 GB" as a measurement.

**Citation leads.** Abello & Queyroi, "Fixed points of graph peeling" (ASONAM 2013);
Abello & Nakhimovich, "Graph Waves" (Big Data Research 2022); Graph Thumbnails; the
CG&A 2022 version (abello-2022-gigacities, closed).

**Decision proposed.** monitor; adopt only the idea of core-number layers and size-bucket
summaries.

## abello-2022-gigacities

```yaml
title: "Giga Graph Cities: Their Buckets, Buildings, Waves, and Fragments"
authors: James Abello, Haoyang Zhang, Daniel Nakhimovich, Chengguizi Han, Mridul Aanjaneya
year: 2022
venue: IEEE Computer Graphics and Applications 42(3):53–64
doi: 10.1109/MCG.2022.3172650
record: crossref doi:10.1109/MCG.2022.3172650; PubMed 35511855
fulltext: supplied by the owner (review-2026-12/found.tsv, status found)
local: /home/tux/graphlab/papers/found/10_1109_MCG_2022_3172650.pdf sha256:20ac1ce6967db66b026f656b1163bc697a7da156b44165927212b26fb761f309
code: see abello-2021-graphcities
read: full
read_parts: [all sections, Table 1, Figs. 1–4]
retrieved: 2026-11-30 (full text read in round 2)
area: r4-maps
cites: [abello-2021-graphcities]
cited_by: []
```

**Problem and contract.** An overview of a graph too large to lay out: partition the
edges into fixed points of degree peeling, decompose each into waves and fragments, and
draw each connected fixed point as a 3-D building on a spiral, grouped in log-size
buckets, with a street network between buildings that share vertices.

**How it works.** Input: an edge partition into fixed points, "assumed" given (the
"Problem Formulation" and "What is a Graph City" sections; the iterative edge
decomposition of Abello–Queyroi 2013). Waves from minimum-degree seed sets; floors =
fragments; a Meta-DAG of fragment components per building. Buckets i hold fixed points of
size log^{i−1} n < s ≤ log^i n; one building per (bucket, peel) sub-bucket, others as
L-system bushes. Streets = Delaunay triangulation of building positions, weighted by
Jaccard overlap of vertex sets. A 2-D glyph map indexes every (peel, bucket) cell.
"All the algorithms used here are linear both in time and storage."

**Results, with their conditions.** Table 1, Friendster = SNAP com-Friendster
(65,608,366 nodes, 1,806,067,135 edges): 29,692 connected fixed points, core peel 304,
max 212 waves, max 3,279 fragments; wave decomposition 501.45 s; city render 11.82 s.
Movies 115 M edges: 15.42 s and 3 s. Patents 16.5 M: 1.93 s and 3.3 s. No machine, no
memory, no I/O time, and the edge decomposition itself is not timed. No user study:
"we are currently identifying a list of basic tasks … to conduct … user experiments".

**Limits.** The decomposition source is not public (abello-2021-graphcities); times
exclude I/O and the peeling; no evaluation of what users learn.

**Takeaways for Everygraph.**
- Confirms the earlier card: Graph Cities is an alternative overview (core structure),
  not a node map. The cheap parts to take stay the same: a size-bucket chart of regions
  and a core-number layer (§ 4 rows). The new number: a wave pass over Friendster takes
  about 8 minutes on their (unstated) machine after peeling.
- The "glyph map" (peel × log-size grid, one glyph per cell) is a compact index of a
  billion-edge graph's dense parts; it fits our "graph profile charts" (m6-09).

**Safe claims and do-not-claim.** Safe: "Graph Cities decomposed Friendster into 29,692
connected fixed points; the wave step took 501 s (machine not stated)". Do not claim
"a few minutes end to end": peeling and I/O are excluded.

**Citation leads.** Abello & Queyroi 2013 (fixed points of graph peeling); Abello &
Nakhimovich 2020 (graph waves); Yoghourdjian et al. 2018 (graph thumbnails); Zhang,
Wang, Parthasarathy 2017 (terrain metaphor).

**Decision proposed.** monitor; take the glyph-map idea for m6-09.

## aichholzer-2025-graphtiles

```yaml
title: "Graph Tiles (Poster Abstract)"
authors: Oswin Aichholzer, Robert Ganian, Phillip Keldenich, Maarten Löffler, Gert Meijer, Alexandra Weinberger, Carola Wenk
year: 2025
venue: GD 2025, LIPIcs 357, 51:1–51:5
doi: 10.4230/LIPIcs.GD.2025.51
record: datacite doi:10.4230/LIPIcs.GD.2025.51
fulltext: https://drops.dagstuhl.de/storage/00lipics/lipics-vol357-gd2025/LIPIcs.GD.2025.51/LIPIcs.GD.2025.51.pdf
local: /home/tux/graphlab/papers/r4-maps/2025-graphtiles.pdf sha256:2d39eba7ad450464ac53bff7161824698879abafc6fd043326c4af31dabd22d8
code: none
read: full
read_parts: [all 5 pages]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A combinatorial tiling problem from materials engineering:
unit-square tiles with a central vertex and half-edges to some sides; given multiplicities
of six tile types, can they form an n × n grid with matching sides?

**Results.** A characterization of compatible multiplicities for sets of at most three
tile types (Table 1).

**Takeaways for Everygraph.** None. The coverage audit of 2026-11-25 flagged it for
its name only; it has nothing to do with map tiles, so it does not touch the novelty
claims of sota-maps § 5. The gap is closed.

**Safe claims and do-not-claim.** Do not cite it in any map context.

**Citation leads.** None for this area.

**Decision proposed.** reject (out of scope).

## angelini-2018-pvareview

```yaml
title: "A Review and Characterization of Progressive Visual Analytics"
authors: Marco Angelini, Giuseppe Santucci, Heidrun Schumann, Hans-Jörg Schulz
year: 2018
venue: Informatics 5(3):31 (MDPI)
doi: 10.3390/informatics5030031
record: crossref doi:10.3390/informatics5030031
fulltext: https://www.mdpi.com/2227-9709/5/3/31/pdf
local: /home/tux/graphlab/papers/r4-maps/2018-angelini-pvareview.pdf sha256:1abc244320ba116f33d70753c72f925307879659824f3ac530939ff3bc5b8328
code: none
read: partial
read_parts: [abstract, §1, §3 (review procedure), §4 (characterization: reasons, benefits, challenges) skimmed, §5–5.1 (45 requirements, process-driven grouping)]
retrieved: 2026-11-30
area: r4-maps
cites: [fekete-2016-progressive]
cited_by: []
```

**Problem and contract.** Consolidate the scattered definitions and requirements of
progressive visual analytics (PVA).

**How it works.** A review of PVA publications; a characterization by reasons, benefits
and challenges; 45 requirements collected from eight sources (Hellerstein 1999, Hetzler
2005, Chandramouli 2013, Ferreira 2014, Stolper 2014, Mühlbacher 2014, Turkay 2017,
Badam 2017; Appendix A1), grouped by data, processing, visualization and interaction
(§5.1), and nine recommendations (one per benefit).

**Results.** A consolidated list; no new experiment.

**Limits.** Secondary; the requirements carry the weight of their sources.

**Takeaways for Everygraph.** The requirement groups give the acceptance checklist for
any progressive feature we add: visual feedback about the running process and its
stability; the ability to stop, steer or reprioritize; meeting human time constraints;
and signalling when a partial result is still unstable. Our ux-contract § 4 already
covers feedback and stopping; "stability of the current result" is the part to add if
anything approximate is ever shown before it is exact (synthesis § 5).

**Safe claims and do-not-claim.** Safe: "a 2018 review collects 45 PVA requirements from
eight sources". Do not cite it as evidence that progressive views help users (that is
Zgraggen 2017, still queued).

**Citation leads.** Mühlbacher et al. 2014 (opening the black box, TVCG); Turkay et al.
2017 (designing progressive and interactive analytics, TVCG); Badam et al. 2017
(InsightsFeed); Stolper 2014 (missing.md M6).

**Decision proposed.** adopt as the checklist for progressive features.

## auber-2013-gospermap

```yaml
title: "GosperMap: Using a Gosper Curve for Laying Out Hierarchical Data"
authors: David Auber, Charles Huet, Antoine Lambert, Benjamin Renoust, Arnaud Sallaberry, Agnès Saulnier
year: 2013
venue: IEEE TVCG 19(11)
doi: 10.1109/TVCG.2013.91
record: crossref doi:10.1109/TVCG.2013.91 (19(11):1820–1832)
fulltext: https://hal.science/hal-00959383 (stored by the earlier review)
local: /home/tux/graphlab/papers/maps/2013-auber-gospermap.pdf sha256:d317ec7570c8a41851fc14bada1a51c49b78f08c0bce0feb7c8c000a8dd4c3e0
code: Tulip plug-in (not read)
read: full
read_parts: [§1–6, Tables 1–2, Figs. 1–10]
retrieved: 2026-11-30
area: r4-maps
cites: [muelder-2008-treemaplayout, gansner-2010-gmap]
cited_by: [paetzold-2025-npvoronoi]
```

**Problem and contract.** A map-like treemap: leaves in DFS order along a Gosper curve,
hexagonal Voronoi cells merged into nested irregular regions with area ∝ value, order of
siblings kept, labels inside concave regions.

**How it works.** DFS leaf order → points on the Gosper flowsnake (locality constant
c = √6.35) → Voronoi (hexagons, O(n)) → merge cells bottom-up (§ 3). Region boundaries
separated by a triangulated graph relaxed with Tutte's barycentric method (§ 4.1). Labels
on a medial-axis path (§ 4.2).

**Results, with their conditions.** 990-node "What We Pay For" tree (Table 2): area
correlation 0.99 (Squarified 0.97, Sunburst 0.92); aspect ratio better than Squarified;
stability between the two; slower than both because of the triangulated graph (33,059
nodes, 88,846 edges for that tree). Usability study: 6 professionals at INA on a
9,420-term thesaurus, 2 h each, no control condition; all tasks completed "with
approximations"; depth hard to read without a lifeline; "the labels in their difference
of sizes confuse the users, with the largest labels attracting them regardless of their
node characteristics" (§ 5.2). Authors: "The irregularity of the concave regions makes it
more difficult to accurately compare areas" (§ 5.1).

**Limits.** n = 6, no baseline; memorability claimed from observation only.

**Takeaways for Everygraph.**
- Two misreadings of map-like regions, from the authors: irregular regions make area
  comparison harder, and label size draws attention regardless of the data. Our labels
  scale with region size (spec § 3.4); m5-12's caption or legend should say label size
  follows node count, nothing else.
- Map order along a space-filling curve gives region locality for free; our F2 (map
  order) and Hilbert tile order are the same idea.

**Safe claims and do-not-claim.** Safe: "a map-like treemap keeps area correlation ≈ 0.99
with ordered, contiguous regions". Do not cite its user study as evidence of better
memory or comprehension.

**Citation leads.** Fabrikant & Skupin (cognitive basis of spatialization); Skupin 2002;
Wattenberg 2005 (space-filling curves); Rooke et al. 2011 (AppMap).

**Decision proposed.** monitor.

## been-2006-dynamiclabeling

```yaml
title: Dynamic Map Labeling
authors: Ken Been, Eli Daiches, Chee Yap
year: 2006
venue: IEEE TVCG 12(5):773–780 (VIS 2006)
doi: 10.1109/TVCG.2006.136
record: crossref doi:10.1109/TVCG.2006.136
fulltext: owner download (IEEE Xplore, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/2006-been-dynamiclabeling.pdf sha256:3b50660d2f07cb1829657f5de82c79ca3962135d9960230a205bc9a304e259ad
code: none (G-Vis demo, 2002, not checked)
read: full
read_parts: [§1–§6, Lemma 1 and proof, Appendix A (Theorem 2, Lemma 3), Figs. 1–5]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [been-2010-activeranges]
```

**Problem and contract.** Labels on a map with continuous zoom and pan, chosen at
interactive speed and without "popping". Four desiderata (§1): (D1) labels do not vanish
when zooming in or appear when zooming out (a relaxed form lets a country label vanish when
zooming in); (D2) a visible label moves and scales continuously; (D3) no label appears or
vanishes during panning; (D4) placement and selection depend on the current state only,
not on the history of navigation.

**How it works.**
- Scale is the third dimension. A label's placement over all scales is an extrusion; with
  *invariant point placement* (a fixed anchor point, constant screen size) it is a cone
  (§3, §4, Fig. 5). Selection is one *active range* [s_min, s_max] of scales per label.
- Inverted order (§3): place, then select, both in preprocessing; at interaction time only
  filter (by bucket grid) and show a label iff the scale is in its active range. No
  conflict test runs during interaction.
- **Algorithm G** (§3): labels in a global priority order, highest first; each label gets
  s_max = the smallest scale at which a higher-priority label blocks it, else s_max of the
  map; s_min = 0 (strict D1). **Lemma 1** (§4): under the priority rule ("a blocked label is
  blocked by a higher-priority one") and strict D1, G maximizes Σ s_max.
- Without priorities, choosing optimal active ranges is NP-complete for star-shaped labels
  (Appendix, Theorem 2; conjectured for rectangles).
- **§5, levels of detail.** The relaxed D1 (labels that vanish when zooming in) is handled
  by h levels (h = 8), each labelled separately with G. Popping across level boundaries is
  avoided by labelling from the coarsest level down and giving every label active at the
  boundary a priority high enough to stay active in the next finer level. The authors
  state that this inter-level coordination was **not implemented**.
- Several candidate placements per label: keep the one with the widest active range.
- O(n²) pairs naively; buckets per level cut it; ~12 M labels, ~0.5 M buckets in the
  finest level, 24 labels per bucket on average (§5).

**Results.** A working web demo on TIGER data (USA). No timing table, no user study.

**Limits.** No measurement; no study that the desiderata help users; labels cannot slide.

**Takeaways for Everygraph** (spec `egmap.md` § 3.1, § 3.4; checked against the spec text).
- **The spec's rule is Been's § 5 level scheme, not Algorithm G.** Our builder visits
  zooms coarse to fine, one level per zoom; "a candidate already on stays on" is exactly
  the inter-level coordination of § 5 (carried labels outrank new ones); within a zoom it
  adds candidates in a fixed order, a single-scale greedy. The consistency claims hold:
  D1 (relaxed, through `z_off`), D2–D4 (selection is fixed at build time).
- **Lemma 1 does not apply to our rule.** G processes labels in one global priority order.
  Our rule lets a lower-priority label that is drawn at a coarser zoom keep its place
  against a higher-priority label drawn later: the spec's order is (depth, size, id), but
  `zmin` depends on radius and parent (§ 3.1), so a deep, large region can have a smaller
  `zmin` than a shallow, small one. Under G the shallow label would win. Our region labels
  also end at `z_off`, which Lemma 1 (s_min = 0) does not cover.
- Wording for § 3.4 (#69): "This is the level scheme of Been et al. 2006 § 5 with one level
  per zoom and precedence for labels already shown. It meets their consistency
  desiderata. It does not have the optimality of their global-priority greedy."
- Option, not a decision: Algorithm G with a global priority, restricted to node labels
  (strict D1), would give the priority-optimal result. Each label's `z_on` is the coarsest
  zoom from its `zmin` at which it overlaps no higher-priority label active there; by the
  cone property one check per higher-priority neighbour at max(z, its `z_on`) suffices.
- Cheapest test: add to X8 a count, on lj, of the labels whose `z_on` the two rules set
  differently, and of the shallow labels that a deeper label blocks. If it is near zero,
  keep the spec rule.

**Safe claims and do-not-claim.** Safe: "our labels follow Been et al.'s framework:
placement and selection at build time, one active range per label, invariant anchors,
hence no popping and no dependence on navigation history (2006 § 3)". Do not claim that
our label choice is optimal in their sense (Lemma 1 is for a global priority order and
labels that never vanish when zooming in).

**Citation leads.** Petzold et al. 1999–2003 (reactive conflict graph); Poon and Shin
2005 (adaptive zooming); been-2010-activeranges (read).

**Decision proposed.** adopt the wording fix in § 3.4; experiment (inside X8) on whether
Algorithm G changes the labels enough to matter.

## been-2010-activeranges

```yaml
title: Optimizing active ranges for consistent dynamic map labeling
authors: Ken Been, Martin Nöllenburg, Sheung-Hung Poon, Alexander Wolff
year: 2010
venue: Computational Geometry: Theory and Applications 43(3):312–328 (online 2009)
doi: 10.1016/j.comgeo.2009.03.006
record: crossref doi:10.1016/j.comgeo.2009.03.006 (as recorded in missing.md M12)
fulltext: owner download (ScienceDirect), 2026-11-30
local: /home/tux/graphlab/papers/r4-maps/2010-been-activeranges.pdf sha256:04f3bb7574e29cf084e0f433859a16462cf6df6d09a5d79045118c7ac89f3f3a
code: none
read: full
read_parts: [§1 (model, objective, related work), §2 statements and proof outlines (Theorems 1–3), §3 (Theorem 4; §3.2–3.4 statements; §3.5 Algorithm 1, Lemmas 3–5, Theorems 9–12, Corollary 1; §3.6 Algorithm 2, Lemmas 6–7, Theorems 13–14), §4 open problems; appendix skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Labels on a map with continuous zoom and pan, without popping or
jumping and without dependence on the user's navigation history (desiderata of Been et al.
2006). Model: a label is a solid in (x, y, scale); its **active range** is one interval of
scales in which it is shown; active labels must not intersect at any scale. Active range
optimization (ARO) maximizes the total height of active ranges (the integral over scales of
the number of labels shown). *Simple* ARO: a label, once shown, is never removed when
zooming in.

**How it works / Results.**
- Label shapes studied: axis-aligned rectangles with a fixed anchor ("invariant point
  placement"), never sliding or rotating; dilation constant in world coordinates
  (straight extrusions) or **constant on screen (cones with apex at the anchor)**, or a
  mix (frusta). With constant screen size the trace of a label at scale s is its box
  scaled by s about its anchor, so two labels disjoint at one scale stay disjoint when
  zooming in (the cone "contains the vertical line through its apex", § 1).
- Hardness (§ 2): general 1d-ARO with constant dilation is NP-complete even for squares of
  two sizes; **simple 2d-ARO with constant screen size is NP-complete even for congruent
  square cones** (Planar 3SAT reductions).
- Algorithms (§ 3, Table 1): simple 1d-ARO exactly in O(n³); constant-factor
  approximations otherwise. Top-to-bottom fill-down sweep (Algorithm 1, O(n²) generic):
  when a label can be shown without conflict, show it down to the end of its selectable
  range; ties go to the label whose range ends higher; tie order changes the result
  (Fig. 9). 1/4 for congruent square cones (Corollary 1). Level-based small-to-large greedy
  (Algorithm 2): O(log n) levels at scales S_max/2^i; at each level keep active labels and
  add the smallest remaining label that fits; 1/24 for arbitrary square cones (Theorem 13),
  1/4 − ε for congruent ones with denser levels (Theorem 14).
- Open (§ 4): labels of different lengths and fonts, non-rectangular or sliding labels;
  whether any variant has an approximation scheme.

**Limits.** Theory only: no implementation, no data, no user study. Objective = number of
labels integrated over scale, not importance. Guarantees are for squares (or rectangles of
one shape after rescaling), not for text boxes of varied sizes.

**Takeaways for Everygraph** (checked against `docs/spec/egmap.md` § 3.1, § 3.4).
- **Spec § 3.4's consistency argument is sound in this model.** Our labels have fixed
  anchors and constant pixel size: cones in Been et al.'s sense. The spec's sentence "two
  boxes that do not overlap at z do not overlap deeper. A label once on therefore never
  collides again" is the cone property of § 1. The `below` anchor (box hanging under the
  disc's lowest point) is a slanted cone with the anchor on its edge (Fig. 3c): same
  property.
- **Our rule is a variant of Algorithm 2, with a different order and objective.** We
  visit zooms coarse to fine at factor 2 (their levels with α = 2), keep labels already
  on, and add candidates in a fixed order (depth, size, id). Algorithm 2 adds the
  *smallest* trace first; our order favours shallow, large regions. So **no approximation
  guarantee of this paper applies to our rule**, and none could: we maximize importance
  in a fixed order, not label count, and region labels end at `z_off` (not simple ARO).
  Maximizing the count is NP-complete anyway. The spec should cite Been et al. 2010 for
  the model (single active interval, no popping, consistency), not for the quality of the
  selection.
- **The tie order matters** (Fig. 9). Ours is total (id last), so the result is
  deterministic; that is what ARO's history independence needs.
- § 3.1 cites this paper for "an entity drawn at one zoom is drawn at every deeper zoom".
  The paper is about labels; it supports the no-popping desideratum and states it as
  coming from Been et al. 2006 (M11, still unread). Fair as a citation of the desideratum.
- Nothing here changes the frozen spec text. A one-line wording fix is proposed: in § 3.4,
  say that the rule is a greedy in a fixed importance order within the active-range model,
  with no optimality claim.

**Safe claims and do-not-claim.** Safe: "our labels follow the active-range model of Been
et al. (2010): one zoom interval per label, fixed anchors, constant screen size, hence no
popping"; "maximizing the number of labels in this model is NP-complete even for congruent
squares". Do not claim our label choice is optimal or approximately optimal.

**Citation leads.** Been, Daiches, Yap 2006 (M11, the desiderata and the original
heuristic); Gemsa, Nöllenburg, Rutter, consistent labeling of rotating maps (arXiv
1104.5634); Gemsa, Niedermann, Nöllenburg, trajectory-based dynamic labeling (arXiv
1309.3963); Petzold et al. (precomputed label structures, which pop).

**Decision proposed.** adopt as the model behind spec § 3.4; propose the wording fix above
to the spec owner (#69); no algorithm change.

## blelloch-2012-greedymis

```yaml
title: "Greedy Sequential Maximal Independent Set and Matching are Parallel on Average"
authors: Guy E. Blelloch, Jeremy T. Fineman, Julian Shun
year: 2012
venue: SPAA 2012
doi: 10.1145/2312005.2312058
record: crossref doi:10.1145/2312005.2312058; unpaywall (OA copy arXiv 1202.3205)
fulltext: https://arxiv.org/abs/1202.3205
local: /home/tux/graphlab/papers/r4-maps/2012-blelloch-greedymis.pdf sha256:43c6a1749861b0768515b62a54b63b527766152f25087d2f581c2c29e1680fcd
code: none read (PBBS has implementations)
read: full
read_parts: [§1–7 (all), Figs. 1–4; round 2 read §1–2 only, round 3 (2026-11-30) read the rest]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** The sequential greedy MIS visits vertices in a fixed order π and
takes a vertex if no earlier neighbour was taken: the *lexicographically first MIS*.
Can it run in parallel and return **the same set**?

**How it works.** Algorithm 2 takes, in each step, every vertex with no earlier
undecided neighbour (the roots of the "priority DAG"), adds them to the MIS and removes
them and their neighbours (§3). It returns the sequential result for *any* order and any
schedule that respects the dependences (induction on the order, §3). The number of steps
is the *dependence length*; it is at most the longest path in the priority DAG and can be
far less (a complete graph has an Ω(n) path but dependence length O(1), §3). Algorithm 3,
the one implemented, processes a **prefix** of the remaining order at a time: prefix 1 is
the sequential loop, prefix n is Algorithm 2; the prefix size trades redundant work for
parallelism (§4). A linear-work version keeps the root set and checks parents lazily
(Lemmas 4.1–4.2).

**Results, with their conditions.**
- Theorem 3.5: for a **uniformly random** order, the dependence length is
  O(log Δ · log n) = O(log² n) w.h.p., for any graph. The proof needs the randomness of
  the order in both lemmas (degree reduction, Lemma 3.1; short paths in a prefix,
  Lemma 3.3).
- For an arbitrary order the lexicographically first MIS is P-complete, even to
  approximate its size (§1, refs 6, 13).
- Experiments (§6): random graph n = 10⁷, m = 5 × 10⁷ and rMat n = 2²⁴, m = 5 × 10⁷;
  32-core Nehalem, 64 GB, Cilk++. Prefix MIS is 4–8× faster than their best Luby and
  14–17× faster at 32 cores than at 1; it beats the serial loop from 2 cores up. The
  orders in the experiments are random.

**Limits.** No bound and no experiment for a structured, non-random order. Shared memory
only; nothing on out-of-core or partitioned execution.

**Takeaways for Everygraph.** Our label rule (spec § 3.4) is a lexicographically first
MIS on the overlap graph of the label boxes of one zoom, in a fixed order: labels already
on first, then depth, size, id. So:
- *Same bytes in parallel: yes.* Algorithm 2 or 3 (prefixes of our fixed order) returns
  exactly the sequential labels, whatever the thread count. This is a property of the
  schedule, not of the order, so it holds for us (§3, the induction argument).
- *Bounded rounds: not shown.* The O(log² n) bound needs a random order. A row of
  equal-size labels in id order is a chain. Whether our overlap graphs have long chains
  is an empirical question: count the dependence length per zoom on lj (X8 below).
- *Zooms stay sequential.* Each zoom starts from the labels already on, so zoom z needs
  z − 1. Parallelism is inside a zoom.
- *Bounded memory.* The paper is shared-memory. For a tile-partitioned builder the same
  result needs Algorithm 2's rounds with an exchange of decided boxes across tile borders
  each round (a halo of one box size), not an independent pass per tile. Contrast
  tao-2021-kyrixs, whose border fix-up does **not** reproduce the global greedy result.
- *Random tie-break.* A seeded random order *inside* equal (depth, size) keeps
  determinism and makes ties behave like the theorem's case. It changes which labels win
  among equals; decide in #69 only if X8 finds long chains.

**Safe claims and do-not-claim.** Safe: "a parallel greedy MIS returns the sequential
result for any fixed order; for random orders in O(log² n) rounds w.h.p. (Thm 3.5);
4–8× faster than Luby on 32 cores (§6)". Do not claim a round bound for our fixed order,
and do not claim it applies to a partitioned or out-of-core builder without the border
exchange.

**Citation leads.** Fischer–Noever (tight O(log n) analysis, SODA 2018); Blelloch et al.
"Internally deterministic parallel algorithms can be fast" (PPoPP 2012, ref 2); PBBS.

**Decision proposed.** adopt for #69's label stage: Algorithm 3 over our fixed order,
same bytes as the serial rule; measure the dependence length per zoom on lj (X8) before
claiming a speed-up.

## bugscope-2026

```yaml
title: "Bugscope Graph Visualizer (LadybugDB)"
authors: LadybugDB
year: 2026
venue: software
doi: none
record: GitHub LadybugDB/bugscope, last commit 2026-10-29
fulltext: https://github.com/LadybugDB/bugscope
local: none
code: https://github.com/LadybugDB/bugscope @ d4267b3d151160460469cd67cf59f0cc5cacbce4 (no LICENSE file and no licence field in Cargo.toml: all rights reserved by default; read only)
read: code
read_parts: [README.md (whole), src/backend.rs lines 1–100, 420–660 (limits and loaders), file list of src/]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A native desktop explorer (Rust, GPUI from Zed; no webview) for
LadybugDB databases: a live force layout of the edges returned by a scan or a Cypher
query, a squarified treemap and a sunburst of Leiden communities, an "insights" pane
(top 10 by PageRank, Leiden summary), substring search, 1-hop neighbourhood focus with a
breadcrumb trail, and a schema view.

**How it works.** `backend.rs` loads edges with `MATCH (a)-[r]->(b) RETURN … LIMIT n`
through three tiers (CSR, Arrow, rows). Constants: `EDGE_SCAN_LIMIT = 10_000`,
`SEARCH_SCAN_LIMIT = 50_000`, `SEARCH_RESULT_LIMIT = 50`, `NEIGHBOR_LIMIT = 120`
(lines 91–94). Analytics run in process on what is displayed (icebug PageRank and
Leiden), or through the database's `GDS_*` table functions. The view switches between
graph, treemap and sunburst; graphs with more than 64 edges open in the treemap (README).

**Results.** None published. The scale is set by the constants: 10⁴ edges on screen.

**Limits.** Not a large-graph viewer: everything shown is a bounded query result. No
licence.

**Takeaways for Everygraph.**
- *The database explorer pattern*: the view is a bounded query result plus a breadcrumb
  of drill-downs (`Root › A › B`), and the hierarchy views (treemap, sunburst) are
  computed on what is displayed. Our live mode (#74) and the local view of a selection
  (#312) are the same pattern with a map around it. The breadcrumb as navigation state is
  the same as our hierarchy path.
- *Default to the treemap above 64 edges*: the same judgment as ours — node-link only for
  small sets.
- Nothing to copy at scale; licence forbids reuse anyway.

**Safe claims and do-not-claim.** Safe: "Bugscope shows at most 10,000 edges per view
(backend.rs line 91)". Do not call it a competitor at 10⁹ edges.

**Citation leads.** bugscope-tauri (the web predecessor with "summary-space PageRank
sidecars" and a Voronoi overlay, README "out of scope"); icebug; disktree (treemap code).

**Decision proposed.** reject as a technique source; monitor as the LadybugDB ecosystem's
viewer (r6-systems shares it).

## chen-2026-snaptfdp

```yaml
title: "SNAP-tFDP: Massively Scalable Graph Layouts via Sparse Negative Sampling"
authors: Xin Chen, Shuowei Hou, Yifan Wang, Mingliang Xue, Zezheng Feng, Oliver Deussen, Weidong Huang, Yunhai Wang
year: 2026
venue: IEEE VIS 2026 (accepted); arXiv preprint
arxiv: 2608.01907
record: arXiv API 2608.01907v1
fulltext: https://arxiv.org/abs/2608.01907 ; supplement https://www.yunhaiwang.net/vis2026/SNAP-tFDP/files/supp-snap-tfdp.pdf
local: /home/tux/graphlab/papers/maps/2026-snap-tfdp.pdf sha256:d72b25741e8a2e8010f8d165ce43c9a062d9042426680710692e6faa33c4f20b ; /home/tux/graphlab/papers/r4-maps/2026-chen-snaptfdp-supp.pdf sha256:91383d967c605a50c2fbae429f0b0e59fc08798fedd8dc666145878822ef3c01
code: https://github.com/Ideas-Laboratory/SNAP-tFDP @ a3d1d841b7a63cce8f043bb947140b847447fe8f (MIT)
read: full
read_parts: [paper read in full on 2026-11-25 (sota-maps.md); re-read §3.3, §4, Table 3, Friendster case study; code include/graph.h, src/graph/graph.cpp, src/layout/snap_tfdp_parallel.cpp, scripts/case-study/run.sh]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A global force-directed layout (t-distribution forces, as t-FDP)
of a whole graph in O(|E|) time per epoch, with no spatial tree and no multilevel
coarsening. Repulsion comes from k random negative samples per edge. The result is
stochastic: HOGWILD-style parallel SGD with per-thread seeds.

**How it works.** `include/graph.h` holds the whole graph as
`std::vector<std::pair<int,int>> edges` plus `double* Y` (2 doubles per node) and an
`int` degree per node. `src/graph/graph.cpp` lines 23–35 store each undirected edge
twice. `snap_tfdp_parallel.cpp`: (1) a greedy partition of nodes to threads by degree
(a min-heap of thread loads); (2) a sort of the edge array by the owner thread of the
source; (3) a per-thread shuffle with `mt19937(seed + thread)`; (4) per epoch, each
thread walks its edge range once, in order: one attractive update of `u` and `v`, then
`k` negative samples with a per-thread `pcg64`. The comment at line 161 says "each edge
(u, v) only updates u to avoid cross-thread write conflicts", but the code also writes
`Y[v]` (line 202) and `Y[other_id]` (line 225): the threads do race on shared positions. The
step size decays geometrically from 1.0 to 0.01 over `n_epoch` epochs. The Friendster
case study uses `--k 3 --n-epoch 50` (`scripts/case-study/run.sh`).

**Results, with their conditions.** com-friendster (65.6 M nodes, 1.8 B edges): 4,287.3 s
with 16 CPU threads and a 29.48 GB peak, on a Threadripper 3990X (64 cores) with 220 GB
of RAM (case-study paragraph next to Table 3). com-orkut: 1,898 MB for SNAP-tFDP against
18,393 MB for DRGraph and 55,630 MB for PivotMDS (Table 3, same machine). Our arithmetic:
the edge array alone is 2 × 1,806,067,135 × 8 B = 28.9 GB, so the 29.48 GB peak is
almost all edge list. The positions are 65.6 M × 16 B = 1.05 GB.

**Limits.** Not deterministic (races and per-thread seeds); not thread-count invariant.
The whole edge list is in RAM. Quality on social graphs: NP at r = 2 is ≤ 0.04 for every
method on orkut and LJ (paper), so it does not separate methods there.

**Takeaways for Everygraph.**
- *The algorithm is semi-external by nature.* Each epoch reads the edges in one fixed
  order, sequentially, and touches positions at random. Positions (1.05 GB in f64, 0.5 GB
  in f32) fit any budget; the edges could stream from the `.eg` adjacency once per epoch.
  50 epochs × ~14.4 GB (u32 CSR) ≈ 0.7 TB of sequential reads (arithmetic, not measured).
  Where: the "global view" candidate (sota-2026-11-26 P7), not the nested-disc map.
  Cost: a deterministic variant needs a counter-based RNG keyed by (seed, edge, epoch) and
  a race-free update (Jacobi double buffer, +0.5–1 GB, or a fixed edge-block schedule);
  both change the method, so its quality must be re-measured. Licence MIT. Cheapest test:
  run the released code on lj under `MemoryMax=8G` with the edge file memory-mapped and
  compare NP@10 and Spearman with DRGraph (same metric script as `lab/m1-18`).
- *Smooth budget use.* A streamed edge order allows partial residency: keep the
  hub-heavy edge blocks resident, stream the rest; the cost model is bytes read per epoch.
- Not a reason to change ADR 0017: the map stays hierarchy-contained (G1 of
  sota-2026-11-26).

**Safe claims and do-not-claim.** Safe: "SNAP-tFDP laid out com-friendster in 4,287 s on
16 threads with a 29.5 GB peak on a 220 GB machine (paper)". Do not claim it "fits
16 GB" or "is deterministic"; do not compare its time with our layout (different
algorithm, machine and output).

**Citation leads.** t-FDP (Zhong 2023), DRGraph (Zhu 2020), HOGWILD! (Niu 2011),
Force2Vec (Rahman 2020), LargeVis; citers of 2608.01907 after VIS 2026.

**Decision proposed.** experiment (only if the global view of P7 is opened): a
deterministic streamed variant, measured against DRGraph on lj; otherwise monitor.

## cosmograph-2026

```yaml
title: "Cosmograph application and library (DuckDB-backed graph explorer)"
authors: Cosmograph (Nikita Rokotyan, Olya Stukova and team)
year: 2026
venue: software (documentation)
doi: none
record: https://cosmograph.app/docs-lib/ (navigation and front page read 2026-11-30)
fulltext: https://cosmograph.app/ ; https://cosmograph.app/docs-lib/
local: none
code: library source not read; engine is cosmosgl-2026
read: secondary
read_parts: [cosmograph.app front page text; docs-lib navigation (Histogram, Timeline, Range/Color/Size legends, External DuckDB connection, WasmDuckDBConnection type)]
retrieved: 2026-11-30
area: r4-maps
cites: [cosmosgl-2026]
cited_by: []
```

**Problem and contract.** A graph explorer for the browser and Jupyter built on cosmos.gl,
"built on top of DuckDB", with filtering "through histograms", a timeline, search and
legends (front page; docs navigation).

**How it works.** Not verified in code. The docs list an external DuckDB connection and a
`WasmDuckDBConnection` type, histogram and timeline components, and colour/size/range
legends. That points to the Mosaic-like pattern (heer-2024-mosaic): data in DuckDB,
charts as filters, the graph view as one client. Whether Cosmograph uses Mosaic itself
was not confirmed (pages are rendered by script; not fetched).

**Results.** Vendor claims only.

**Limits.** Whole graph in GPU memory (cosmos.gl).

**Takeaways for Everygraph.** The market's current answer to "linked views for a graph"
is: a table engine (DuckDB) + histogram and timeline filters + a graph view. Ours can be
the same with the `.eg` engine (live) or region aggregates (static) as the table engine.

**Safe claims and do-not-claim.** Safe: "Cosmograph documents histogram and timeline
filters and a DuckDB connection". Do not claim it uses Mosaic or crossfilter until read.

**Citation leads.** Cosmograph library source (npm `@cosmograph/cosmograph`); its
changelog for DuckDB/Mosaic.

**Decision proposed.** monitor; read the library code in the next pass.

## cosmosgl-2026

```yaml
title: "cosmos.gl: GPU force graph simulation and rendering (engine of Cosmograph)"
authors: cosmos.gl contributors (OpenJS Foundation incubation)
year: 2026
venue: software
doi: none
record: GitHub cosmograph-org/cosmos
fulltext: https://github.com/cosmograph-org/cosmos
local: none
code: https://github.com/cosmograph-org/cosmos @ 8c9d2ca91f77337cc256f56f35e19347389ac67f (MIT)
read: code
read_parts: [README.md opening; src/index.ts public API list (lines 31–1666); src/helper.ts lines 40–90; grep of readPixels uses in src/simulation.ts and src/modules/Points/index.ts]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [cosmograph-2026]
```

**Problem and contract.** Simulate and draw a force layout of a whole graph on the GPU
("hundreds of thousands of points and links on modern hardware", README).

**How it works.** All state is GPU textures driven through luma.gl 9 (a peer dependency,
shareable with deck.gl). The public API (index.ts) is attribute arrays:
`setPointPositions`, `setPointColors`, `setPointSizes`, `setPointRingColors`,
`setLinkColors`, `setLinkWidths`, `setPointClusters`, pinning, plus queries
`findPointsInRect`, `findPointsInPolygon`, `getNeighboringPointIndices`,
`getConnectedLinkIndices`. Positions return to the CPU by blocking `readPixels`
(helper.ts 80–83, simulation.ts 624). There is no selection object in the engine: the
host application decides what is selected and writes colour or size arrays.

**Results.** None read (vendor claims only).

**Limits.** The whole graph is on the GPU; no tiling, no hierarchy; float blending needs
extensions (earlier review: `EXT_float_blend` missing on iOS).

**Takeaways for Everygraph.**
- *Results as layers are attribute arrays indexed by point.* The engine's whole styling
  API is "give me a typed array per channel". For our viewer, a result layer for the
  nodes of the loaded tiles is a typed array per tile, aligned with the tile's node
  column: the same shape. A region-level layer is an array aligned with region ids.
- *Selection is the host's business*: spatial queries (rect, polygon) and neighbourhood
  queries are engine services; the selection state lives above. The same split fits our
  viewer: the renderer answers "which entities are in this lasso", the selection model
  (clauses) lives in the app state.

**Safe claims and do-not-claim.** Safe: API facts above. Do not quote vendor sizes.

**Citation leads.** Cosmograph app and library (cosmograph-2026); luma.gl 9; deck.gl
interop.

**Decision proposed.** adopt the API shape (per-channel typed arrays; spatial queries as
renderer services); reject the engine (no tiles).

## cytoscapejs-2026

```yaml
title: "Cytoscape.js: collections, selectors and selection options"
authors: Cytoscape Consortium (Max Franz and contributors)
year: 2026
venue: software (documentation)
doi: none
record: https://js.cytoscape.org/ (read 2026-11-30)
fulltext: https://js.cytoscape.org/
local: none
code: https://github.com/cytoscape/cytoscape.js (MIT; not cloned)
read: secondary
read_parts: [documentation: core options (boxSelectionEnabled, selectionType), collection building (union, difference, intersection, absoluteComplement), selector syntax]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A JavaScript graph library for small and medium graphs, and the
web sibling of Cytoscape desktop.

**How it works.** Every query returns a *collection*; collections compose with
`union`, `difference`, `intersection`, `absoluteComplement` (alias `complement`); a
selector language (`node[degree > 3]`, `:selected`) filters them. Selection is a state
on elements: `selectionType: 'single'` or `'additive'`, box selection on by default.
Styles map data fields to visual properties (mappers in the stylesheet).

**Results.** None read.

**Limits.** In-memory, per-element objects: small graphs.

**Takeaways for Everygraph.**
- *Set algebra on selections* (union, difference, intersection, complement) is the
  baseline users of graph tools expect; our Selection (api-sketch § 3.8) has none. With
  selections stored as interval lists over hierarchy-ordered ids (see the proposal in
  synthesis.md), these operations are linear merges.
- *`single` vs `additive`* is the toggle choice to state in the viewer (Vega-Lite's
  `toggle`).

**Safe claims and do-not-claim.** Safe: API facts. Do not claim scale.

**Citation leads.** Franz et al., "Cytoscape.js 2023 update" (Bioinformatics); Cytoscape
desktop's `selected` column and visual styles.

**Decision proposed.** adopt set operations in the selection model.

## datashader-2026

```yaml
title: "Datashader: exact rasterization by aggregation"
authors: HoloViz contributors (Anaconda)
year: 2026
venue: software
doi: none
record: GitHub holoviz/datashader
fulltext: https://github.com/holoviz/datashader
local: none
code: https://github.com/holoviz/datashader @ 0e9b2566803ab94e5b37c00c4ef34377af672d01 (BSD-3-Clause)
read: code
read_parts: [datashader/core.py `Canvas.points` (line 187) and `Canvas.line` (line 234) signatures and docstrings; datashader/reductions.py class list (count 533, by 697, any 826, sum 1031, count_cat 1264, summary 2170); datashader/bundling.py function list]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Render very large point and line data exactly: each pixel holds
an aggregate (count, sum, any, by-category counts, summaries) of the records that fall in
it; colour mapping ("shading") happens after aggregation, so nothing is overplotted.

**How it works.** Canvas → aggregate (a reduction per pixel over points or line segments)
→ shade (a colour map, often histogram-equalized). Graphs are drawn as line segments from
an edge table (`connect_edges`, or `hammer_bundle` for bundled paths in
`bundling.py`). Out of core and in parallel through Dask (not read).

**Results.** None read.

**Limits.** Raster output: no picking of individual edges; bundling changes geometry.

**Takeaways for Everygraph.**
- *Exact per-pixel edge counts are the honest "fog".* A per-tile raster of exact edge
  counts (or weights) at a fixed resolution, computed at build time, shows where edge
  mass is without drawing lines that read as individual edges. It fits D18's "exact
  numbers" and the "omitted" accounting. Cost: one pass over the edges per zoom, or one
  pass emitting (tile, pixel) keys and a sort (the tippecanoe/planetiler pattern);
  size ≈ tiles × pixels × 2–4 B before compression. Unknown at Friendster scale: to
  measure on lj first (proposed already as sota-2026-11-26 G7; still not run).
- *Aggregate first, colour later* is the rule our legends follow already (stepped ramps
  over exact counts).

**Safe claims and do-not-claim.** Safe: the pipeline and reductions (code). Do not claim
edge rasters are cheap at 10⁹ edges until measured.

**Citation leads.** "Hammer bundling"; Bokeh/HoloViews integration; Graphistry's
edge-density modes.

**Decision proposed.** experiment (edge-density raster tiles on lj; bytes and build time).

## deckgl-2026

```yaml
title: "deck.gl: data filtering on the GPU, picking, tile layers"
authors: vis.gl contributors (OpenJS Foundation)
year: 2026
venue: software
doi: none
record: GitHub visgl/deck.gl
fulltext: https://github.com/visgl/deck.gl
local: none
code: https://github.com/visgl/deck.gl @ c9f5951a4fae62fe4b5ddfa82d0b36da290d6b3e (MIT; sparse checkout of modules/extensions/src/data-filter, modules/core/src/lib/picking, modules/geo-layers/src/tile-layer)
read: code
read_parts: [modules/extensions/src/data-filter/data-filter-extension.ts lines 20–175; file lists of picking/ and tile-layer/]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A WebGL 2 / WebGPU layer framework; this card reads only the
parts that bear on filters as layers and on selection.

**How it works.** `DataFilterExtension` adds per-object filter values as GPU attributes:
`filterSize` 0–4 numeric channels and `categorySize` 0–4 category channels
(lines 95–118). The shader hides objects outside `filterRange` and fades those between
`filterSoftRange` and `filterRange` (size and opacity, lines 56–70). With `countItems`,
it counts the objects that pass, read back asynchronously on WebGPU (lines 79, 111,
169). Filtering never touches the CPU data. Picking is by a colour-coded offscreen
buffer (picking/ module; not read line by line).

**Results.** No numbers read.

**Limits.** Four numeric and four category channels per layer; counts are of drawn
objects, not of the data behind them.

**Takeaways for Everygraph.**
- *Filter as a shader uniform over per-entity attribute columns* is the cheapest way to
  apply a display filter ("PageRank in [a, b]", "label ∈ {A, B}") to everything drawn, at
  frame rate, with a soft range that fades instead of hiding. Where: #71/#72. Cost: one
  attribute column per filter channel per tile; ~20 lines of shader. Our tile columns are
  already typed arrays (spec § 4.2). Test: frame time with 0 vs 4 filter channels on lj's
  densest view under SwiftShader.
- *The count must come from data, not pixels:* deck.gl counts drawn objects; our caption
  needs exact counts of nodes passing the filter, which come from region pre-aggregates
  (static) or the engine (live).
- The bundle-size verdict of the earlier review (deck.gl core 219 KB gz vs our 150 KB
  budget) stands; borrow the idea, not the library.

**Safe claims and do-not-claim.** Safe: API facts above. Do not claim deck.gl counts
filtered data exactly.

**Citation leads.** luma.gl; kepler.gl's filter model; loaders.gl Arrow.

**Decision proposed.** adopt the technique (GPU attribute filter with soft range) for
display filters; keep our renderer.

## dibartolomeo-2024-layouteval

```yaml
title: "Evaluating Graph Layout Algorithms: A Systematic Review of Methods and Best Practices"
authors: Sara Di Bartolomeo, Tarik Crnovrsanin, David Saffo, Eduardo Puerta, Connor Wilson, Cody Dunne
year: 2024
venue: Computer Graphics Forum
doi: 10.1111/cgf.15073
record: unpaywall doi:10.1111/cgf.15073 (OA copies: Wiley pdfdirect, OSF ms27r)
fulltext: https://osf.io/ms27r/download
local: /home/tux/graphlab/papers/r4-maps/2024-dibartolomeo-layouteval.pdf sha256:710469a9e0a6d5d1cdbe957399f456c755d9ab12bda5ae1c2faba67dda4db318
code: website https://visdunneright.github.io/gd-comp-eval/ (not read)
read: partial
read_parts: [abstract; the recommendations on evaluation type (around "Quantitative Aggregated or Quantitative Individual … supplement with a case study"), graph features and "large" graphs, dataset reporting, metric choice]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A systematic review of how graph layout papers evaluate their
algorithms: evaluation types, metrics, datasets, reporting.

**How it works.** Coding of the surveyed papers by evaluation type (quantitative
aggregated/individual, case study, visual comparison, user study), graph features,
datasets and metrics.

**Results, with their conditions.** Running time is reported in 84.2 % of papers tagged
"large" against 53 % overall; "large" ranges from 256 nodes to 7.5 M nodes in the corpus;
large-graph papers report edge length or stress, rarely crossings (section on graph
features). 31 papers include user studies. Recommendations: combine a quantitative
evaluation with a case study or a visual comparison; report datasets in a table with
nodes and edges; use metrics of the methods compared against; share materials (sections
on recommendations).

**Limits.** Prescriptive guidance, not a benchmark; it does not define benchmarking rules
("it does not aim to define specific benchmarking guidelines").

**Takeaways for Everygraph.**
- Our layout evidence (ADR 0017; FINDINGS § M1-18) already mixes quantitative metrics
  (NP, Spearman, edge ratios) and screenshots, and compares on the competitors' metrics:
  this review supports that method. Missing by its standard: dataset diversity (two
  social graphs only) — the same gap as sota-2026-11-26 G2 (geometric graphs with ground
  truth). Where: the ADR 0017 trigger and #24.
- No evaluation in the corpus is of a nested, zoomable map at 10⁸–10⁹ nodes; our
  evaluation must define its own measures (popping census, omission counts, first-view
  bytes) and say so.

**Safe claims and do-not-claim.** Safe: "a 2024 systematic review recommends combining
quantitative metrics with a case study or visual comparison". Do not claim it endorses
any metric for maps.

**Citation leads.** The gd-comp-eval website corpus; Kruiger et al. (tsNET) as a
reporting example; stress normalization papers (Smelser 2024, Wang 2024; earlier review).

**Decision proposed.** adopt as the evaluation checklist for #21/#67 reporting.

## fekete-2016-progressive

```yaml
title: "Progressive Analytics: A Computation Paradigm for Exploratory Data Analysis"
authors: Jean-Daniel Fekete, Romain Primet
year: 2016
venue: arXiv preprint
arxiv: 1607.05162
record: arXiv API 1607.05162v1
fulltext: https://arxiv.org/abs/1607.05162
local: /home/tux/graphlab/papers/r4-maps/2016-fekete-progressive.pdf sha256:2dc5c250a269abce59cc17209d770a837eb9d7ec03a2a5c9db2a613eeb9d01ae
code: ProgressiVis (https://github.com/progressivis/progressivis; not cloned)
read: partial
read_parts: [abstract, §1–3 (latency limits, the progressive contract, convergence), §4 start]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Exploration needs a response within about 10 s; large data
breaks that. A *progressive* function returns a sequence of partial results R₁, R₂, …,
each within a time quantum q, that converge to the exact result R; the user can steer
or stop at any time (§3).

**How it works.** The latency classes (§2, after Miller and Nielsen): 0.1 s keeps
continuity during direct manipulation, 1 s keeps flow, 10 s keeps attention. The
contract: (1) a first result within q; (2) each later result within q; (3) convergence
in the Cauchy sense, not monotone improvement — "we cannot guarantee" that each partial
result is closer than the previous one (§3). Data is processed in chunks; composition of
progressive functions converges if each does.

**Results.** A paradigm paper with the ProgressiVis prototype; no user study.

**Limits.** Convergence is not monotone; the user may see results move.

**Takeaways for Everygraph.**
- *Which of our phases can be progressive honestly:* communities by level (coarse level
  first — each committed level is exact for what it is), the map tree top-down (a parent's
  children are final once placed: the layout is top-down by construction), tiles zoom by
  zoom (zooms 0–k exact before deeper ones exist). These are *exact prefixes*, not
  approximations: a stronger contract than Fekete's, and cheap since the pipeline already
  commits phases (ux-contract C-2). Where: ux-contract §4.6 events; the viewer may open a
  partial `.egmap` whose deeper zooms are pending.
- *PageRank iterations are a progressive kernel* (Cauchy convergence with a residual as
  the error bound); showing "iteration 4 of ≤ 20, residual r" on the map is a candidate,
  but rank colours may move: show it only with the error bound, or not at all.
- *Latency classes* give the viewer's targets: hover/brush ≤ 0.1 s, a new view ≤ 1 s,
  a recomputation ≤ 10 s or progressive.

**Safe claims and do-not-claim.** Safe: the three latency limits and the convergence
contract. Do not claim progressive results are monotone.

**Citation leads.** Stolper, Perer, Gotz VAST 2014; Angelini et al. 2018 review;
Zgraggen et al. TVCG 2017; Micallef et al. 2019; Dagstuhl seminar 18411 report;
moritz-2017-trustverify.

**Decision proposed.** adopt "exact prefixes" as our progressive contract; defer
progressive kernels.

## fiedler-2020-treemapstudies

```yaml
title: "Survey on User Studies on the Effectiveness of Treemaps"
authors: Carolin Fiedler, Willy Scheibel, Daniel Limberger, Matthias Trapp, Jürgen Döllner
year: 2020
venue: VINCI 2020 (ACM)
doi: 10.1145/3430036.3430054
record: openalex doi:10.1145/3430036.3430054 (locations: ACM, Zenodo 10.5281/zenodo.24062276); semantic scholar (CC BY)
fulltext: https://zenodo.org/records/24062276/files/fiedler2020-effectiveness.pdf (authors' revised version 2026-11-08, CC BY)
local: /home/tux/graphlab/papers/r4-maps/round3/2020-fiedler-treemapstudies.pdf sha256:81d530cd69188a9e25282c149b7e5f4d0dfe3260af1df40e202995a097795d69
code: data set github.com/varg-dev/treemap-studies (not cloned)
read: full
read_parts: [§1–6, Figs. 1–2; Tables 1–3 read as far as the text extraction allows (symbols only, cells not legible)]
retrieved: 2026-11-30
area: r4-maps
cites: [kong-2010-treemapperception, auber-2013-gospermap, pang-2019-mapsvstreemaps]
cited_by: []
```

**Problem and contract.** Review 69 user studies on treemaps (1992–2018; 63 used for
results) and judge what can be generalized. "Treemap" here includes non-rectangular and
non-space-filling containment (child inside parent, not required to fill it, §3): nested
circles are in scope.

**How it works.** Classify each study (technique comparison, design element: layout,
visual variables, configuration; usability; meta), its tasks, data, participants and
statistics; summarize only statistically significant findings, re-verified against the
papers.

**Results.**
- Coverage: > 80 % of studies use rectangular treemaps; **one** study has circular
  treemaps (CropCircles, Wang & Parsia 2006) and **three** map-like ones; only three
  studies target layout. No study comparing nested circles with Voronoi or other
  polygonal cells is listed. Data from 5 to 200,000 nodes; three quarters lab studies;
  participants mostly computer-science students.
- Findings (authors warn they are "not intended for citation" without the originals):
  sunburst and icicle beat treemaps for tree-attribute tasks; icicle beats treemaps for
  counting and size; level and sibling tasks are hard with treemaps; nested and titlebar
  treemaps beat non-nested ones for structure tasks; rectangular treemaps are less
  effective but faster than map-like ones for relation tasks (Biuk-Aghai et al. 2017 =
  pang-2019's study family); circular treemaps "might" do better for structure extrema
  tasks; map-like treemaps give strong location recall; users lack a natural reading of
  containment without training (e.g. the size of inner nodes).
- Quality: half the studies state no hypothesis; conditions often not randomized;
  samples too small; claims "go far beyond the results"; no replication study on
  treemaps; visual and verbal metaphor often mismatch (containment shown, "level" asked).

**Limits.** A workshop-length survey; tables not machine-readable in our copy; the layout
studies are left as future work.

**Takeaways for Everygraph.**
- *Closes missing item M16.* The search for a study comparing nested discs with cells
  (synthesis § 10) now has its index: none exists up to 2018. The cells-vs-discs reading
  question rests on design arguments and the related studies already cited.
- *Supports the linked icicle* of the region tree (§ 4): structure tasks (level,
  sibling, relation) are where containment views are weakest; icicles do better.
- *Supports outlines at every zoom*: nested depictions beat non-nested ones for structure.
- *Caution for our own claims*: the field's evidence is weak; never claim the map is
  "easier to read" (synthesis § 11 already says so).
- *Wording*: describe the map with the containment metaphor ("inside"), not "level", in
  captions and tasks (Ziemkiewicz, via §4).

**Safe claims and do-not-claim.** Safe: "a 2020 survey of 69 treemap user studies lists
one study of circular and three of map-like treemaps, and finds little that generalizes".
Do not cite its one-line summaries as findings (the authors ask not to).

**Citation leads.** CropCircles (Wang & Parsia 2006, row 187 of the second graph);
Biuk-Aghai et al. 2017 (map-like vs treemaps); Ziemkiewicz & Kosara (visual/verbal
metaphor, refs 62–64); Johnson's thesis (offset and task, ref 24).

**Decision proposed.** close M16; keep the § 10 decision; add the metaphor wording rule
to the caption rules (m5-12).

## gansner-2010-gmap

```yaml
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
```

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

## gleicher-2011-comparison

```yaml
title: "Visual Comparison for Information Visualization"
authors: Michael Gleicher, Danielle Albers, Rick Walker, Ilir Jusufi, Charles D. Hansen, Jonathan C. Roberts
year: 2011
venue: Information Visualization 10(4)
doi: 10.1177/1473871611416549
record: crossref doi:10.1177/1473871611416549 (10(4):289–309)
fulltext: https://graphics.cs.wisc.edu/Papers/2011/GAWJHR11/paper.pdf (authors' preprint, "subtle differences" from the final version)
local: /home/tux/graphlab/papers/found/10_1177_1473871611416549.pdf sha256:9e154c9e9385671d8f3517e5d141b6083b34d1869aa6a9a4e76006f241e9f753
code: none
read: full
read_parts: [§1–4, Figs. 1–10; appendix list of systems not read]
retrieved: 2026-11-30
area: r4-maps
cites: [roberts-2007-cmv]
cited_by: []
```

**Problem and contract.** A taxonomy of visual designs for comparing complex objects.

**How it works.** Three building blocks — juxtaposition (side by side; relies on memory),
superposition (same space; relies on the visual system; needs "a sense of the same
space"), explicit encoding (computed relationships drawn; relies on computation; risks
decontextualization) — and their pairwise hybrids. Validated by classifying 111 systems,
173 designs (§ 3).

**Results, with their conditions.** No measurements; trade-offs stated: juxtaposition
burdens memory, superposition clutters and needs a common spatialization (for graphs,
"laying out the union graph"), explicit encoding needs known relationships and loses
context; hybrids manage the trade-offs.

**Limits.** A design space, not evidence of effectiveness.

**Takeaways for Everygraph.**
- Our fixed map layout is the common space that makes superposition cheap: two results
  on the same graph (two PageRank runs, two time windows) can be a diverging map
  (superposition + explicit difference). Two partitions (two seeds, two resolutions)
  have no common map: use an alluvial or contingency view (explicit) linked to the map
  (juxtaposition + linking). This sets the comparison rows of § 4 and #64's visual side
  (m4-08).
- Never show two separately laid-out maps side by side as a comparison (naive
  juxtaposition, Fig. 2a).

**Safe claims and do-not-claim.** Safe: "comparison designs are built from
juxtaposition, superposition and explicit encoding". Do not cite as evidence that one
works better.

**Citation leads.** Gleicher 2018 (considerations; queued); Graham & Kennedy (tree
comparison survey); Holten & van Wijk 2008 (hierarchy comparison).

**Decision proposed.** adopt (as the vocabulary of comparison views).

## goertler-2018-bubbletreemaps

```yaml
title: "Bubble Treemaps for Uncertainty Visualization"
authors: Jochen Görtler, Christoph Schulz, Daniel Weiskopf, Oliver Deussen
year: 2018
venue: IEEE TVCG 24(1) (VIS 2017)
doi: 10.1109/TVCG.2017.2743959
record: crossref doi:10.1109/TVCG.2017.2743959 (24(1):719–728)
fulltext: author copy, stored by the earlier review
local: /home/tux/graphlab/papers/maps/2018-goertler-bubble-treemaps.pdf sha256:a9a9a39d835b3f87ccd55baa4d6e5c7b73248db8203b293c76344ca36291c2d4
code: https://github.com/grtlr/bubble-treemaps (not read)
read: full
read_parts: [§1–10, Algs. 1–2, Table 1, Figs. 1–12]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [li-2026-ncp, paetzold-2025-npvoronoi]
```

**Problem and contract.** A circular treemap that leaves space on purpose: leaves are
circles with area ∝ value; each inner node is an arc contour around its leaves; the extra
space carries uncertainty (contour width, blur, wave).

**How it works.** Start from a Wang-style circular treemap, then a bottom-up force
layout per sub-hierarchy (Box2D, 8,000 iterations; Alg. 2): each child group is a rigid
body pulled by a spring to the parent centre. Contours are circular-arc splines built
from the envelope of the enlarged leaf circles (Alg. 1, O(n²) per contour).

**Results, with their conditions.** Three examples, 252–639 nodes, depth ≤ 6, 3.2–7.7 s
on an i7-4770 (Table 1). No user study. Design arguments: (1) a perfect partition hides
structure; deliberate empty space helps reading (citing McGuffin & Robert 2010 and Schulz
et al. 2011); (2) contours show nesting without colour, while a squarified treemap
"requires colour to avoid structural ambiguities" (Fig. 8); (3) **filling inner areas
with colour biases area judgement**: a coloured group "erroneously appears bigger" than a
single node of equal area (§ 9, Fig. 11), so they advise against filled inner nodes when
leaves must be summed visually; (4) depth is hard to read when deep groups sit in the
centre; deeper hierarchies "will pose greater challenges".

**Limits.** Illustrative only; no measured effect sizes; small trees; the circular
treemap start is not stable.

**Takeaways for Everygraph.**
- Supports the nested-disc design's empty space as a reading aid, but only as an argument;
  no study measures it. Where: the V2 rationale in `design/preview/README.md` (with
  hograefer-2020-maplike).
- Fig. 11's warning applies to our filled region colours: a filled, coloured region can
  read larger than its node count. Keep region fills light or neutral and put the exact
  count in the label or tooltip (m5-12). Test: none cheap without people; decide on
  principle.

**Safe claims and do-not-claim.** Safe: "a design paper argues that deliberate empty
space and contour nesting aid reading". Do not cite it as evidence that bubbles are read
better than cells: there is no study.

**Citation leads.** McGuffin & Robert 2010 (space efficiency of tree drawings; missing);
Schulz, Hadlak, Schumann 2011 (implicit hierarchy design space); Wang et al. 2006
(circle packing); Zhao & Lu 2015.

**Decision proposed.** adopt (as rationale for light fills and outlines; no code).

## graphia-2026

```yaml
title: "Graphia: transforms and visualisations as a pipeline (user guide)"
authors: Tim Angus, Tom Freeman (Graphia)
year: 2026
venue: software (documentation)
doi: none
record: https://graphia.app/userguide.html
fulltext: https://graphia.app/guide/section3/2_transforms.html ; …/3_visualisations.html ; …/section5/1_webassembly.html ; https://github.com/graphia-app/graphia README
local: none
code: https://github.com/graphia-app/graphia (GPL-3.0; not cloned)
read: secondary
read_parts: [README features; user guide pages Transforms, Visualisations, WebAssembly (opening sections)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A desktop (Qt, C++) visual analytics tool for "millions of data
points and relationships" (README; vendor claim), with clustering (Louvain, MCL), metrics
(PageRank, betweenness, eccentricity), filters, correlation graphs and enrichment.

**How it works.** *Transforms* are an ordered list shown on the graph view: filters,
clustering, edge reduction, metrics or structural changes; "transforms are applied top
down … the result of this process is what is ultimately displayed"; the order can be
changed by drag, and transforms can be pinned (Transforms page). *Visualisations* map an
attribute to colour, size or text (and text colour/size); a clustering transform adds a
colour visualisation automatically (Visualisations page). The WebAssembly build is
"broadly functionally equivalent", with a 2 GB memory limit and fewer compute resources;
it opens a file given by URL (WebAssembly page).

**Results.** None read.

**Limits.** In-memory desktop tool; scale claims unverified.

**Takeaways for Everygraph.**
- *An analysis is an ordered, editable pipeline of transforms plus a list of attribute →
  channel mappings, saved with the document.* This is the "session document" our design
  lacks (visual.txt G4): view definitions (our filters) + results (our cached results) +
  layers (our colour mappings) + selection, tied to the graph's identity. Where: a new
  issue beside #75/#113 (project files). Cost: a small JSON schema; the engine already
  stores views by definition and results with provenance.
- *Results become layers automatically* (clustering → colour). Our equivalent: a
  community result offers "colour by" at once.
- *WASM tier with a 2 GB cap* is a precedent for our D22 browser tier: state the cap in
  the UI.

**Safe claims and do-not-claim.** Safe: the pipeline and mapping concepts (user guide).
Do not cite "millions" as measured.

**Citation leads.** Freeman et al. papers on Graphia/BioLayout Express3D (Edinburgh);
Gephi's filter tree; Cytoscape styles.

**Decision proposed.** adopt the session-document idea (transforms + mappings + state)
as a proposed issue.

## graphistry-2026

```yaml
title: "Graphistry and PyGraphistry (GPU server visualization, GFQL)"
authors: Graphistry Inc.
year: 2026
venue: software (documentation)
doi: none
record: GitHub graphistry/pygraphistry README (read 2026-11-30)
fulltext: https://github.com/graphistry/pygraphistry
local: none
code: pygraphistry (BSD-3-Clause; not cloned); the visualization server is proprietary (earlier review; licence not re-checked)
read: secondary
read_parts: [pygraphistry README opening: visualization, GFQL, engines]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** GPU-accelerated visual exploration "with millions of edges",
with "drilldowns, timebars, and filtering" built in, customizable through Python,
JavaScript and REST (README); GFQL queries graphs in dataframes with Cypher syntax or
Python chains, on pandas, Polars (`engine='polars'`, Rust on CPU) or GPU (README).

**How it works.** Not read in code. The rendering and layout run on a Graphistry server
(hosted or self-hosted); the Python client uploads dataframes and receives a URL.

**Results.** Vendor claims only.

**Limits.** Server-side GPU; not a static artefact; the whole graph is uploaded.

**Takeaways for Everygraph.**
- *Dataframe-native graph queries feeding the view* (GFQL) are the closest analogue of
  our "Python result → map layer" loop; the difference is that ours must work on a static
  file and on 10⁹ edges without a GPU server.
- *Timebar + filters + drilldown* is the expected trio of linked views for analysts; our
  design has the time strip and drilldown, not attribute filters in the static mode.

**Safe claims and do-not-claim.** Safe: the features as documented. Do not quote scale.

**Citation leads.** Graphistry's "visual playground" docs; GFQL benchmarks (r6-systems).

**Decision proposed.** monitor.

## heer-2008-generalizedselection

```yaml
title: "Generalized Selection via Interactive Query Relaxation"
authors: Jeffrey Heer, Maneesh Agrawala, Wesley Willett
year: 2008
venue: CHI 2008
doi: 10.1145/1357054.1357203
record: crossref doi:10.1145/1357054.1357203
fulltext: https://idl.cs.washington.edu/files/2008-GeneralizedSelection-CHI.pdf
local: /home/tux/graphlab/papers/r4-maps/2008-heer-generalizedselection.pdf sha256:43e091add56bb9b1f1de432f0e404ea14f57eef60e9aa197ec58bd384e396e2a
code: none
read: full
read_parts: [all sections, Figs. 1–12, Table 1. Round 2 read abstract, introduction, model, study set-up; round 3 (2026-11-30) read the rest]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [satyanarayan-2017-vegalite, heer-2025-mosaicselections]
```

**Problem and contract.** Users often mean "items like this one", not the items they
clicked. Model a selection as a declarative query and let the user *generalize* it by
**query relaxation**.

**How it works.**
- *Queries from gestures.* Click → `id = …` (shift-click ORs ids); drag → ranges on the
  backing data variables; legend click → attribute clause. Internally a tree of operators.
  Default combination: **OR within one interface component, AND across components**.
- *Relaxation* produces a nested query whose inner query is the initial selection:
  - *semantic hierarchies* (time: day → week → month; also "hierarchical clustering
    … cluster trees"): each step moves one level up;
  - *attributes* (flat): all items with the same value as the selected ones;
  - *networks*: neighbours, connected component, ancestors/descendants, items on
    shortest paths between the selected items.
  Repeated clicks cycle through relaxations (repetition mediation); click-and-hold opens
  a dialog. A relaxed query stays *live*: moving the inner range updates the result; it
  can be "collapsed" into a static clause.
- *Output.* Queries export as SQL-like text and as **natural-language captions** ("All
  items from August 1 to August 31"), proposed also for visually impaired users.
- *Pitfall* (§ Query Reuse): moving clauses into separate per-axis widgets can change
  `(R1x AND R1y) OR (R2x AND R2y)` into `(R1x OR R2x) AND (R1y OR R2y)`.

**Results, with their conditions.** 16 students, 627-point scatterplot, 3 phases of 12
tasks, 30–45 min. Authoring: 62 % structure-correct, 20 % result-correct, 18 % wrong.
Relaxation was used by 11 of 16 subjects in 28 tasks (15 %); its answers were
structure-correct in 89 % vs 57 % otherwise (χ²(2, 192) = 11.45, p < 0.003); subjects
who used it were not better overall (p > 0.10). Interpretation: 75 % structure-correct on
average, no change before/after use; but a **range relaxed along a category** (items
outside the drawn brush are selected) was hard to read: 96 % of false conjunctions
occurred there, and only 39 % were correct even after use. Ratings: helpful 3.75/5,
confusing 1.75/5.

**Limits.** Small student sample, one small dataset, desktop Flash prototype; the
accuracy gain is for tasks that suit relaxation.

**Takeaways for Everygraph.**
- *"More like this" over the community hierarchy.* The region tree is exactly the
  "semantic hierarchy from hierarchical clustering" of the paper: click a node → its
  leaf region → the parent region → …, each a `point` clause on a region, i.e. one id
  interval (F2). Network relaxations (neighbours, component, shortest paths) are engine
  operations in live mode; in static mode only "neighbours" is possible (adjacency
  chunks). Where: synthesis § 3, #72/#76.
- *Show the derived clause, not only the gesture.* When a selection reaches items
  outside the drawn shape (relaxation, a region from a node), the panel must caption the
  resolved clause in words; the study shows users misread it otherwise.
- *Captions double as the accessible description* of a selection (#197, the non-visual
  tree).
- *Keep the clause grouping* when a selection is shown in another view (the AND/OR
  pitfall).

**Safe claims and do-not-claim.** Safe: the model; "relaxation-made selections were more
often structure-correct (89 % vs 57 %, n = 16)"; "range-by-category relaxations were
hard to interpret (39 % correct)". Do not generalize to large data or experts.

**Citation leads.** Wills 1996 (missing M10); DEVise, VQE, Improvise, VIQING; Martin &
Ward multi-dimensional brushing; TimeSearcher; Chu et al. (query relaxation in databases).

**Decision proposed.** adopt "more like this" as hierarchy relaxation and natural-language
captions of the resolved selection in the selection proposal.

## heer-2010-crowdperception

```yaml
title: "Crowdsourcing Graphical Perception: Using Mechanical Turk to Assess Visualization Design"
authors: Jeffrey Heer, Michael Bostock
year: 2010
venue: CHI 2010
doi: 10.1145/1753326.1753357
record: crossref doi:10.1145/1753326.1753357 (pp. 203–212)
fulltext: https://idl.cs.washington.edu/files/2010-MTurk-CHI.pdf
local: /home/tux/graphlab/papers/r4-maps/round2/2010-heer-crowdperception.pdf sha256:afb3134793b87e1a6bb869eee2f64498f32717a384d732d293a7e9b5a1ac52a5
code: none
read: partial
read_parts: [abstract, Exp. 1A (Cleveland–McGill replication incl. circular area), Exp. 1B (rectangular area, aspect ratio), discussion of area results; chart-size and gridline experiments not read]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [kong-2010-treemapperception]
```

**Problem and contract.** Replicate graphical-perception experiments on MTurk; add
circular and rectangular area judgements.

**Results, with their conditions (parts read).** Area judgements (circles, rectangles)
are less accurate than angle, length and position; "the accuracy of rectangular area
judgments matches that of circular area judgments"; comparing two squares gives the
highest error, consistent with viewers using side lengths as a proxy.

**Takeaways for Everygraph.** Same as kong-2010-treemapperception: shape (disc vs
polygon) does not make area reading accurate; exact counts must be shown. Not
decision-changing alone.

**Safe claims and do-not-claim.** Safe: "circle and rectangle area judgements were
equally (in)accurate". Partial read: do not cite the chart-size or gridline results.

**Citation leads.** Cleveland & McGill 1984.

**Decision proposed.** monitor.

## heer-2012-interactivedynamics

```yaml
title: "Interactive dynamics for visual analysis"
authors: Jeffrey Heer, Ben Shneiderman
year: 2012
venue: Communications of the ACM 55(4):45–54
doi: 10.1145/2133806.2133821
record: crossref doi:10.1145/2133806.2133821
fulltext: https://idl.cs.washington.edu/files/2012-InteractiveDynamics-CACM.pdf
local: /home/tux/graphlab/papers/r4-maps/2012-heer-interactivedynamics.pdf sha256:f428d2037f1ad8b801e1fa34cfe0e5b46eb6f3fcad486005d8e9413ce49ce19f
code: none
read: partial
read_parts: [opening pages: the taxonomy of three groups and twelve tasks; the rest skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A taxonomy of the interactive operations a visual-analysis
tool needs, in three groups and twelve tasks.

**How it works.** *Data and view specification:* visualize, filter, sort, derive.
*View manipulation:* select, navigate, coordinate (linked views), organize.
*Process and provenance:* record, annotate, share, guide.

**Results.** A taxonomy with examples; no evaluation.

**Limits.** Not specific to graphs or to scale.

**Takeaways for Everygraph.** A checklist for the coverage table of synthesis.md. Our
plan is strong on visualize, filter (views), navigate and share; weak on derive (results
as layers), coordinate (linked charts and tables), organize (multiple views), record and
annotate (a session document), guide (no tours or "next step" hints) — the same gaps as
visual.txt G1–G8.

**Safe claims and do-not-claim.** Safe: the taxonomy. Do not use it as evidence that any
task matters more than another.

**Citation leads.** Yi et al. 2007 (interaction taxonomy); Amar et al. 2005 (low-level
tasks); Lee et al. 2006 (graph task taxonomy).

**Decision proposed.** adopt as the checklist of the coverage table.

## heer-2024-mosaic

```yaml
title: "Mosaic: An Architecture for Scalable & Interoperable Data Views"
authors: Jeffrey Heer, Dominik Moritz
year: 2024
venue: IEEE TVCG 30(1) (VIS 2023)
doi: 10.1109/TVCG.2023.3327189
record: crossref doi:10.1109/TVCG.2023.3327189
fulltext: https://idl.cs.washington.edu/files/2024-Mosaic-TVCG.pdf
local: /home/tux/graphlab/papers/r4-maps/2024-heer-mosaic.pdf sha256:be63498697b525735e497f679bf235cc2cd93365a986617220262d0ad0abaaf1
code: https://github.com/uwdata/mosaic (BSD-3-Clause; not cloned)
read: full
read_parts: [§1–9 (all), Figs. 1–17; appendices not read. Round 2 read §1–4, §6.2, §8, §9; round 3 (2026-11-30) read the rest]
retrieved: 2026-11-30
area: r4-maps
cites: [satyanarayan-2017-vegalite, liu-2013-immens, moritz-2019-falcon, tao-2021-kyrixs]
cited_by: [ren-2025-embeddingatlas, heer-2025-mosaicselections]
```

**Problem and contract.** Linked views over data too large for the browser. Each view (a
*client*) publishes the SQL query it needs; a *coordinator* sends queries to a data
source (DuckDB by default: server, WASM, or a Jupyter kernel), caches results and builds
indexes. Arrow is the transfer format (§3.3).

**How it works.**
- *Params and Selections (§3.4).* A Param is a reactive scalar. A Selection holds
  **clauses** (source component, set of clients, predicate such as `x BETWEEN 0 AND 1`,
  value, optional schema). A new clause from the same source replaces the old one.
  Resolution: `single`, `union`, `intersect`; each may **crossfilter** (omit the clauses
  whose client set contains the asking client). *Activate* events give an example clause
  before the first update (pointer enters a view), used to prefetch indexes.
- *Clients (§3.1, §4).* Lifecycle `fields → fieldInfo → query(filter) → queryResult`;
  `requestUpdate` is throttled (only the latest is served). The table client pages with
  `LIMIT/OFFSET` and prefetches the next batch. Two-way binding of a widget and a
  Selection only with `single` resolution (§4).
- *vgplot (§5).* Marks are clients; interactors `toggle`, `nearest`, `interval` (with a
  `pixelSize` that coarsens brush resolution), `panZoom` (an interval selection over the
  scale domain), `highlight` (queries a selection bit vector and greys the rest).
  `Fixed` scale domains avoid "jumps" across filter updates (a Vega-Lite limit, §5.1).
- *Coordinator (§6).* LRU cache keyed by SQL text; query consolidation (one query for a
  4 × 4 scatterplot matrix); prefetch at low priority; **data cube indexes**: temp tables
  binned by the plot's bins and by the brush's pixel bins, sparse, stored in the
  database, named by a hash of their query; size bound by bins, not rows (§6.2).

**Results, with their conditions** (§8). Laptop: M1 Pro, 16 GB, DuckDB 0.6.1. Remote
server: 2 × 12-core Xeon, 512 GB, over the Internet. Initial render: one or more orders of
magnitude faster than Vega, VegaFusion and Observable Plot from 10⁴ to 10⁷ rows; non-Mosaic
tools fail to draw area charts of 10⁶+ points (Fig. 16). Interactive: server-based Mosaic
(local or remote) builds indexes in < 5 s up to 200 M records and updates in ≤ 100 ms;
DuckDB-WASM runs out of memory at 1 B flights and at Gaia ≥ 10 %; Gaia raster crossfilter
slows as indexes densify (max possible 3.6 B index rows) (Fig. 17).

**Limits** (§9). Index build for 500 M+ rows (minutes; precompute instead); Observable
Plot has no incremental rendering; "graph layout and cartographic transformations can be
difficult or inefficient to implement in terms of database queries"; the database must
hold the data.

**Takeaways for Everygraph.**
- *Selection = clauses with a source, resolved per view* (single / union / intersect,
  each with or without crossfilter). Our selection model (synthesis § 3) uses this.
  Where: api-sketch § 3.8, #72/#76.
- *Predicates, not id lists, travel between components.* With node ids in hierarchy DFS
  order (F2), a region is one id interval.
- *Per-region pre-aggregates are our data cube*: sized by regions × bins, not by nodes.
  heer-2025-mosaicselections adds which statistics to store.
- *Throttle to the latest selection*; *prefetch on pointer enter*.
- *Do not use a database as the map's store*: the authors say layout is a poor fit for
  SQL, and WASM fails at 10⁹ rows.

**Safe claims and do-not-claim.** Safe: "Mosaic resolves selections into per-client SQL
predicates with single, union, intersect and crossfilter (§3.4); server-based Mosaic
keeps updates ≤ 100 ms on 10⁹-row data with data cube indexes (§8, Fig. 17)". Do not
claim Mosaic handles 10⁹ rows in the browser. Round 2 cited the selection model as "§4":
it is §3.4.

**Citation leads.** heer-2025-mosaicselections (the formal model); VegaFusion; Kyrix,
Kyrix-S; M4; DIEL; Khameleon; ForeCache; data cube (Gray et al. 1997).

**Decision proposed.** adopt the selection vocabulary (clauses, resolution, crossfilter)
and region-level pre-aggregates; do not adopt DuckDB as the viewer's store.

## heer-2025-mosaicselections

```yaml
title: "Mosaic Selections: Managing and Optimizing User Selections for Scalable Data Visualization Systems"
authors: Jeffrey Heer, Dominik Moritz, Ron Pechuk
year: 2025
venue: IEEE TVCG (VIS 2025); arXiv 2507.19690
doi: 10.1109/tvcg.2025.3634649
record: openalex (citegraph r4-maps-seeds-layout.tsv row 123; also row 206 of the first graph); arXiv 2507.19690v1
fulltext: https://arxiv.org/pdf/2507.19690
local: /home/tux/graphlab/papers/r4-maps/round3/2025-mosaicselections.pdf sha256:ccc562c6ba6cbffe820d9db4077274a07d4dd335ccd06ead1fc0f978a8811149
code: https://github.com/uwdata/mosaic ; benchmarks github.com/uwdata/mosaic-selection-benchmarks (not cloned)
read: full
read_parts: [§1–9, Appendix A (sorting and prefetching), Tables 1–4, Figs. 1–14; Appendix B (view sizes) skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: [heer-2024-mosaic, satyanarayan-2017-vegalite, heer-2008-generalizedselection, liu-2013-immens, moritz-2019-falcon, tao-2021-kyrixs]
cited_by: []
```

**Problem and contract.** A formal model of user selections across many views and
widgets, and automatic pre-aggregation that keeps selection updates ≤ 100 ms on 10⁶–10⁹
records.

**How it works.**
- *Model (§4).* Views consume data through a query `q_v`; **interactors** generate
  predicate clauses. A selection `S = ⟨C, R⟩`: a clause set and a resolution operator
  `R(C, v) → p` that depends on the view. Basic operators: `LAST` (only the active
  clause), `INTERSECT`, `UNION`; a `cross` flag omits clauses whose `views` set contains
  `v`. A clause has `predicate`, `source`, `views`, `meta` (Table 1). A new clause from a
  source replaces that source's previous clause; it becomes the *active* clause.
- *Clause metadata (Table 2).* `type` is **point** (a disjunction of equalities),
  **interval** (a range) or **match** (text prefix/suffix/contains/regexp); intervals
  carry `pixelSize`, `bin` (FLOOR/CEIL/ROUND) and scale descriptors (linear, log, pow,
  symlog; Table 3) so that the database can bin brush ends at pixel resolution.
- *Selection options (§6.1).* `empty`: does an empty selection select **all** (default)
  or **none**; `includes`: a selection can take the clauses of upstream selections
  (composition). One selection per view. A dispatcher drops superseded updates
  (throttling).
- *Pre-aggregation (§5).* One sparse materialized view per (active clause, view query):
  group-by = the view's bins + the clause's pixel bins (or point values); measures =
  **sufficient statistics** (Table 4: count, sum, min, max, product, logical; avg via
  sum+count; var/stddev via mean-centred sums of squares; covariance, correlation,
  regression). Conditions: resolution `INTERSECT` or `LAST` (**not `UNION`**); clause
  type point or interval (not match); a fixed binning domain (`filterStable`); one source
  table; no `DISTINCT` aggregates (sketches would be needed). Table name = hash of its
  query, so it is reused across sessions and users.
- *Appendix A.* Sorting the table along the panning dimension and prefetching adjacent
  tiles, on 4.1 B neuron samples.

**Results, with their conditions.** Node.js, DuckDB 1.0 and DuckDB-WASM 1.29 (4 GB
limit, single thread), M1 Pro 16 GB laptop (§7). Pre-aggregated updates 1–10 ms typical,
under 100 ms at all sizes; unoptimized queries cross 100 ms as data grows. View
creation ≤ 1 s up to 100 M rows (DuckDB) and ≤ 1 s up to 10 M (WASM); 1–2 min at 1 B
rows. WASM runs out of memory at 1 B rows and at 100 M for Gaia and NYC taxi. Flight
example: a view of at most 14,400 cells, 5,996 non-empty, replaces 44.8 M rows (§5).
Appendix A: sorting by the pan dimension cuts mean latency 2–3×; prefetching adjacent
tiles cuts the median by almost 10×; jumps to unvisited regions stay ~50 ms with sorting,
> 100 ms without.

**Limits** (§8). Static data (views are rebuilt on change); one source relation —
"network data, where edges might be filtered based on the attributes of connected
nodes" needs a join materialized first; dynamic binning disables pre-aggregation; no
sketches in SQL; WASM does not scale past 100 M records.

**Takeaways for Everygraph.**
- *Add `match` and `empty` to our selection model.* Label search is a `match` clause;
  "empty selects all or none" must be stated per view (a filter: all; a highlight: none).
- *Per-region layer aggregates should be sufficient statistics*, not means: store count,
  sum, sum of squares (mean-centred), min, max per region (and per bin for histograms).
  Then any union of regions gives exact count, mean and variance in the static viewer.
  Quantiles and distinct counts need mergeable sketches (t-digest, HyperLogLog) or must
  say they are approximate. Where: F4 (`layers.<name>.region`) of the freeze checklist.
- *Pre-aggregates work for INTERSECT and LAST, not UNION.* For us: crossfilter across
  map, histogram and table stays exact from region aggregates when clauses intersect;
  a union of value intervals in static mode falls back to the region approximation and
  must say so.
- *Sort by the access path, prefetch neighbours.* Same lesson as F2 (map order) and the
  viewer's tile prefetch.
- *Graphs are the stated gap*: edge filters by node attributes are joins. Our adjacency
  chunks in map order are that join, precomputed.

**Safe claims and do-not-claim.** Safe: "pre-aggregated selection updates stayed under
100 ms up to 10⁹ rows on a 16 GB laptop with server DuckDB; view creation took 1–2 min at
10⁹ rows (§7)". Do not claim it handles graph topology, or 10⁹ rows in WASM.

**Citation leads.** Battle & Scheidegger 2020 (data management for visualization, row
228); ForeCache; Khameleon (continuous prefetch, row 230); Harinarayan et al. (data cube
lattice); VegaPlus (Yang et al.).

**Decision proposed.** adopt: clause types point / interval / match, `empty` semantics,
composition; per-region sufficient statistics in `.egmap` layers (F4).

## henry-2007-nodetrix

```yaml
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
```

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

## jonker-2017-graphmapping

```yaml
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
```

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

## kong-2010-treemapperception

```yaml
title: "Perceptual Guidelines for Creating Rectangular Treemaps"
authors: Nicholas Kong, Jeffrey Heer, Maneesh Agrawala
year: 2010
venue: IEEE TVCG 16(6) (InfoVis 2010)
doi: 10.1109/TVCG.2010.186
record: crossref doi:10.1109/TVCG.2010.186 (16(6):990–998)
fulltext: https://idl.cs.washington.edu/files/2010-Treemaps-InfoVis.pdf
local: /home/tux/graphlab/papers/r4-maps/round2/2010-kong-treemapperception.pdf sha256:7155997556e32d6eb265365059ea8f5a12833125c452475aecd85b3a011660a5
code: none
read: full
read_parts: [§1–8, Appendix, Figs. 1–11]
retrieved: 2026-11-30
area: r4-maps
cites: [heer-2010-crowdperception]
cited_by: [woodburn-2019-hierarchyeval]
```

**Problem and contract.** How aspect ratio, luminance and data density affect area
judgements in treemaps, against hierarchical bar charts.

**How it works.** Mechanical Turk, "what percentage is the smaller of the larger",
log₂(|error| + 1). Pilot 41 subjects, 2,400 responses; Exp. 1 2,600 responses on
aspect-ratio pairs {2/9 … 9/2}; Exp. 2 8,640 responses, 256–8,000 leaves, 600×400 px.

**Results, with their conditions.** Luminance has no effect on area judgements
(F = 0.086, p = .767). Squares and extreme ratios (9/2 × 9/2) give the largest error
(Fig. 7). Area is underestimated (Stevens α ≈ 0.7, cited); Heer & Bostock 2010 found
circle and rectangle area equally accurate, both worse than length. Bar charts beat
treemaps for leaf comparisons up to 2,048 leaves; equal from 4,096; treemaps faster at
high density (≈ 5 s at 8,000 leaves). Treemaps more accurate for non-leaf comparisons at
all densities.

**Limits.** Two-level trees; value comparison only (no structure tasks); MTurk display
not controlled.

**Takeaways for Everygraph.**
- Circles are no worse than rectangles for area judgement, so cells (irregular polygons)
  do not gain on reading sizes; GosperMap's authors say irregular shapes are worse.
  Neither discs nor cells give accurate sizes: put exact counts in labels and tooltips
  (r10 W6 and m5-12).
- Luminance can carry a second variable over region area without biasing size reading
  (a "colour by result" layer, F4), within the limits of this rectangle study.

**Safe claims and do-not-claim.** Safe: "luminance did not bias rectangle-area
judgements in a large crowdsourced study". Do not claim it for hue or for circles in
nested displays.

**Citation leads.** Cleveland & McGill 1984; Cleveland, Harris, McGill 1982 (circle sizes
on maps); Lu & Fogarty 2008; Ziemkiewicz & Kosara 2008 (metaphor in task wording).

**Decision proposed.** adopt (as rationale for exact counts and luminance layers).

## langevin-2015-multiscale

```yaml
title: "Multi-Scale Community Visualization of Massive Graph Data"
authors: Scott Langevin, David Jonker, David Giesbrecht, Michael Crouch
year: 2015
venue: IEEE VIS 2015 workshop "Graphs at Scale" (short paper; no DOI found)
doi: none (crossref and openalex searched 2026-11-30; the journal version is jonker-2017-graphmapping, DOI 10.1177/1473871616661195, missing)
record: crossref bibliographic search 2026-11-30 (no match); earlier review sota-maps.md
fulltext: uncharted.software/assets/multi-scale-community-visualization.pdf (stored by the earlier review)
local: /home/tux/graphlab/papers/maps/2015-langevin-multiscale-community-tiles.pdf sha256:c55f135245d3783a692c4ab4ca17b960f938a1bd7e83e3e4396c86785331cb2a
code: see jonker-2017-graphmapping (aperture-tiles)
read: full
read_parts: [all 4 pages, Figs. 1–7]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [jonker-2017-graphmapping]
```

**Problem and contract.** The Uncharted pipeline: distributed Louvain hierarchy →
recursive force layout of communities as circles sized by node count, each level inside
its parent → data-tile pyramid → web map client with layers.

**How it works.** Spark GraphX Louvain (§ 3.1); Fruchterman–Reingold per level, top
level first, children constrained to the parent circle (§ 3.2); Avro tiles in HBase;
intra- and inter-community links as separate heat-map layers; links to off-screen nodes
faded by opacity (§ 3.4); community label = child with highest weighted degree.

**Results, with their conditions.** Examples only: Chelsea FC Twitter, 554,430 nodes,
100,700 links; Amazon co-purchase, 2,372,409 nodes, 9,909,551 links, "speed and
interactivity … unchanged" (§ 4.2). No times, memory, or quality numbers. The paper
states that in the recursive layout "the resulting proximity reflects strength of
relationship" (§ 3.2) without a measurement.

**Limits.** No evaluation; the claim about proximity is untested.

**Takeaways for Everygraph.**
- The closest prior art of D17 (prior-art file for m8-10). It does not measure what its
  geometry means; our lab did (m1-07: top-region edges as long as random pairs on lj),
  which contradicts the paper's sentence for the coarse levels. Do not repeat that
  sentence in our docs; m5-12's caption says the opposite where it is measured.
- The label rule (highest weighted-degree member) is a cheap default worth noting for
  region names (m5-06).

**Safe claims and do-not-claim.** Safe: "Uncharted published the same recursive
circles-in-parent design in 2015, with no measurements". Do not cite it for scale or for
"proximity means relation".

**Citation leads.** jonker-2017-graphmapping (journal version, missing M4); Didimo &
Montecchiani 2012 (HC-drawing); Group-in-a-Box (Rodrigues 2011).

**Decision proposed.** reject as evidence; keep as prior art.

## li-2026-ncp

```yaml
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
```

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

## linhares-2022-largenetvis

```yaml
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
```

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

## liu-2013-immens

```yaml
title: "imMens: Real-time Visual Querying of Big Data"
authors: Zhicheng Liu, Biye Jiang, Jeffrey Heer
year: 2013
venue: Computer Graphics Forum 32(3) (EuroVis 2013)
doi: 10.1111/cgf.12129
record: crossref doi:10.1111/cgf.12129
fulltext: https://idl.cs.washington.edu/files/2013-imMens-EuroVis.pdf
local: /home/tux/graphlab/papers/r4-maps/2013-liu-immens.pdf sha256:293316f6729fa581184500d9efa0eab8588f2c04077f4c0a3aff400cbe1e3a0c
code: none read
read: partial
read_parts: [abstract, §1, §2 (related work), the contribution list]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [moritz-2019-falcon, heer-2024-mosaic]
```

**Problem and contract.** Brushing and linking among binned plots over billions of
records at interactive rates, in the browser.

**How it works.** "Scalability should be limited by the chosen resolution of the
visualized data, not the number of records" (abstract). The data cube is decomposed into
3- and 4-dimensional projections ("multivariate data tiles"), precomputed like map
tiles; the browser fetches tiles and runs the brushing aggregation on the GPU with WebGL
shaders in two passes (§1).

**Results.** 50 frames per second for brushing and linking among dozens of views,
invariant from thousands to billions of records (abstract; benchmark section not read).

**Limits.** Dense cubes: the size grows with bin count and dimensions (Mosaic §8 says
dense-index methods run out of memory on its Gaia case).

**Takeaways for Everygraph.**
- *Data tiles of aggregates, not of records*, are the idea behind our `.egmap` already
  (D18). imMens extends it to linked views: per-tile (or per-region) binned histograms of
  a node attribute let a brush on a histogram recolour the map without reading nodes.
  Where: `attributes.*` arrays of #79 and the results-as-layers proposal. Cost: bins ×
  regions × attributes; at 32 bins × 11 M regions × u32 = 1.4 GB per attribute for
  Friendster (arithmetic): too much for every region at every level, so only for regions
  above a size, or only at coarse levels.
- *Resolution-bound cost* is the right acceptance criterion for viewer interactions.

**Safe claims and do-not-claim.** Safe: the design principle and the 50 fps claim as the
authors' benchmark. Do not claim imMens handles arbitrary predicates.

**Citation leads.** Nanocubes (Lins 2013), Hashedcubes, Falcon, Mosaic, "binned
aggregation" (Carr 1987).

**Decision proposed.** adopt the principle (per-region binned aggregates for linked
brushing), bounded by a size rule.

## moritz-2017-trustverify

```yaml
title: "Trust, but Verify: Optimistic Visualizations of Approximate Queries for Exploring Big Data"
authors: Dominik Moritz, Danyel Fisher, Bolin Ding, Chi Wang
year: 2017
venue: CHI 2017
doi: 10.1145/3025453.3025456
record: crossref doi:10.1145/3025453.3025456
fulltext: https://idl.cs.washington.edu/files/2017-TrustButVerify-CHI.pdf
local: /home/tux/graphlab/papers/r4-maps/2017-moritz-trustverify.pdf sha256:25cc96b177a146d06bfc7cbc411cbade8c08147ddaed9968f146e43d74f4bb24
code: none
read: partial
read_parts: [abstract, introduction, study set-up (five data scientists); design sections skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Sampling gives fast approximate answers but costs trust.
*Optimistic visualization*: show the approximate answer with its uncertainty at once,
compute the exact answer in the background, and let the analyst compare the two later
and recover from errors (Pangloss system).

**How it works.** Approximate results carry error bars; each approximate view is
remembered; when the exact result arrives, the system shows whether the approximate one
was right, and the analyst can revisit decisions.

**Results.** A lab study with five expert analysts and three case studies at Microsoft:
analysts "felt more confident" and used the exact result to check preliminary findings
(abstract). Qualitative; small sample.

**Limits.** Five participants; aggregate queries only.

**Takeaways for Everygraph.**
- *Approximation must be labelled and later verifiable.* Our design already marks
  approximate results (choices.md E1) and requires exact figures when a phase ends
  (ux-contract G-9). This paper supports one more rule for any progressive or sampled
  view: keep the approximate state and show the difference once the exact one is in.
  Where: ux-contract §4.6 and the notebook cards. Cost: low.

**Safe claims and do-not-claim.** Safe: "a small study found analysts used exact
follow-ups to verify approximate views". Do not generalize from five users.

**Citation leads.** BlinkDB; Fisher et al. "Trust me, I'm partially right" (CHI 2012);
Zgraggen et al. 2017.

**Decision proposed.** adopt as a design rule (low cost).

## moritz-2019-falcon

```yaml
title: "Falcon: Balancing Interactive Latency and Resolution Sensitivity for Scalable Linked Visualizations"
authors: Dominik Moritz, Bill Howe, Jeffrey Heer
year: 2019
venue: CHI 2019
doi: 10.1145/3290605.3300924
record: crossref doi:10.1145/3290605.3300924
fulltext: https://idl.cs.washington.edu/files/2019-Falcon-CHI.pdf
local: /home/tux/graphlab/papers/r4-maps/2019-moritz-falcon.pdf sha256:dd813a43f37e4390ae7396e73447d505bac8422a1bf0de72993a95a30eddbc3f
code: https://github.com/vega/falcon (not cloned)
read: partial
read_parts: [abstract, §1 (introduction and contributions)]
retrieved: 2026-11-30
area: r4-maps
cites: [liu-2013-immens]
cited_by: [heer-2024-mosaic]
```

**Problem and contract.** Cold-start brushing across linked views over 10⁹ records,
without precomputing a full data cube.

**How it works.** Only one view is brushed at a time: the **active view**. When the
pointer enters a view, Falcon builds an index for that view only (prefetching), so that
every brush position in it maps to precomputed counts for all other views; brush
resolution is decoupled from bin resolution (pixels of the active view) (§1). Switching
the active view costs a re-index, which users tolerate better than brush latency.

**Results.** Interactive brushing over billions of records with a database backend
(abstract; tables not read).

**Limits.** One active view; re-index delays on view switch.

**Takeaways for Everygraph.**
- *Latency-sensitive vs latency-tolerant actions:* brushing must be instant; switching
  views may take a second. For our viewer: hovering and brushing use precomputed region
  aggregates; opening a new view (a matrix, a local layout) may wait on the engine (live)
  or on chunk fetches (static).
- *Index on pointer enter* is a cheap prefetch rule for our static mode: fetch the
  chunks of the region table and of `attributes.*` for the hovered panel before the click.

**Safe claims and do-not-claim.** Safe: the active-view principle. Do not cite numbers
not read.

**Citation leads.** Mosaic; imMens; "Latency in visual analytics" (Liu & Heer 2014).

**Decision proposed.** adopt the latency classes as viewer acceptance criteria.

## msagljs-2026

```yaml
title: "MSAGL.js tile map: per-level node selection, nesting and the memory budget (code)"
authors: Microsoft (Lev Nachmanson and contributors)
year: 2026
venue: software; paper arXiv 2605.17498 read in full by the earlier review
doi: none
record: GitHub microsoft/msagljs
fulltext: https://github.com/microsoft/msagljs
local: /home/tux/graphlab/papers/maps/2026-msagljs-tiles.pdf sha256:43ba0b7cb215def74f26034c0ce197cc1c7f141d6ce7287bfc228252c8961e15
code: https://github.com/microsoft/msagljs @ 51ec8f7115af5eb8c24fa9d63d1b45047a031135 (MIT)
read: code
read_parts: [modules/core/src/layout/core/tileMap.ts lines 40–115 (fields, constructor), 181–300 (buildUpToLevel), 301–470 (selection helpers, skimmed), 625–645 (subdivision test)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Build a tile pyramid of a laid-out graph in which each level
shows a subset of nodes, with routed edges, for browsing with deck.gl.

**How it works.** `buildUpToLevel` (lines 181–300): fill the finest layer; compute
PageRank (α 0.85); subdivide tiles while a tile holds more than `tileCapacity` (500)
elements (lines 51, 625–635); stop, and **drop the partial level**, when the stored
elements would pass `maxMemoryBytes / BYTES_PER_ELEMENT` (lines 186–197). Node sets are
then chosen **fine to coarse** with an explicit nesting invariant "V_k ⊆ V_{k+1}": the
candidates of level k are the PageRank-sorted prefix of size N / 2^(last−k) restricted
to the nodes accepted at level k+1, and a greedy accepts them by rank unless their scaled
box overlaps an accepted one (`selectTopKWithAdaptiveScale`). The code comment explains
why: a greedy over the raw prefix "does not" keep nesting, because a node squeezed at a
coarse level can return at a finer level and evict lower-ranked nodes (lines ~238–246).
Edges are rerouted per level on the active subset (sleeve routing).

**Results.** Paper (read earlier): ≤ 32,768 nodes; the densest tile 6–8× its nominal
capacity (Table 1).

**Limits.** Whole graph and all levels in memory; edge routing per level is the cost;
selection by an importance prefix (the element our patent note avoids).

**Takeaways for Everygraph.**
- *Nesting must be built, not hoped for*: the authors found the same failure our spec's
  § 3.5 guards against (popping under a budget), and fixed it by building coarse levels
  from the finer level's accepted set. Our `zmin` rule is nested by construction (a pure
  function of geometry and hierarchy); only the per-tile budget can break it, and the
  spec's fallback ("the budget becomes nested") should be implemented the same way:
  decide deepest first, and restrict each coarser tile to entities kept below.
- *Degrade by dropping a level under a memory cap* is a crude budget rule; ours should
  degrade by spilling (tippecanoe-2026, planetiler-2026), not by losing zoom levels.

**Safe claims and do-not-claim.** Safe: the nesting invariant and the memory abort (code).
Do not describe MSAGL.js's selection as geometry-only: it is a PageRank prefix.

**Citation leads.** GraphMaps (2015, read earlier); Been et al. (missing M11, M12);
deck.gl TileLayer.

**Decision proposed.** adopt the deepest-first construction for the nested budget of
spec § 3.5 in #69.

## muelder-2008-treemaplayout

```yaml
title: "A Treemap Based Method for Rapid Layout of Large Graphs"
authors: Chris Muelder, Kwan-Liu Ma
year: 2008
venue: IEEE PacificVis 2008
doi: 10.1109/PACIFICVIS.2008.4475481
record: openalex search 2026-11-30 (doi 10.1109/pacificvis.2008.4475481)
fulltext: author copy, stored by the earlier review
local: /home/tux/graphlab/papers/maps/2008-muelder-treemap-layout.pdf sha256:0f9c39b14da4955340f74f91dea84994782ef2dcdaf69899c728fe2b01ef2a69
code: none
read: full
read_parts: [§1–7, Figs. 1–10]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [auber-2013-gospermap]
```

**Problem and contract.** Lay out a graph fast by giving each cluster of a binary
clustering hierarchy a slice-and-dice treemap cell and placing its nodes in it.

**How it works.** CNM fast-modularity (unweighted) or single linkage (weighted) binary
hierarchy (§ 3.1); slice-and-dice split (§ 3.2); node at the cell centre or at a random
point in it (§ 4.1); "directed splitting" picks which child goes on which side by an
edge-energy test (§ 4.3); optional nesting margins on the first n levels (§ 4.4).
Layout Θ(|V|), with directed splitting O(|V| + |E|) (§ 4.5).

**Results, with their conditions.** 321,270 nodes / 800,172 edges (road graph): hierarchy
80.65 s, layout 1.34 s with directed splitting, 0.125 s without, one core of a 2.66 GHz
Xeon (§ 4.5). As a start for LinLog: 10 iterations from the treemap ≈ 135 from random
(Fig. 10). Quality shown only in pictures.

**Limits.** Their own: collinear nodes, narrow regions where "many outliers get placed
closer to each other than tightly clustered nodes do" (§ 4.2), and "clusters abut each
other, with no white space separating them", fixed by nesting margins (§ 4.4).

**Takeaways for Everygraph.**
- Two geometric misreadings of space-filling layouts, named by the authors: in a filled
  layout, unrelated nodes in narrow cells sit closer than related ones, and abutting
  clusters lose their boundaries. Both are the m1-07 result for `cells` (nearest map
  neighbours include the next region's nodes). Evidence for keeping gaps between
  regions (D17), and for keeping the caption's "distance inside a region carries
  meaning only through stress placement".
- Treemap order = hierarchy DFS order: the same as F2's map order; no new technique.

**Safe claims and do-not-claim.** Safe: "a hierarchy-driven layout is Θ(|V|) after
clustering". Do not cite its quality: pictures only.

**Citation leads.** Fekete et al. 2003 (links on treemaps); Abello, Kobourov, Yusufov 2004
(compound fisheye + treemaps); Quigley & Eades 2000 (FADE).

**Decision proposed.** reject (as a layout); cite for m5-12.

## nocaj-2012-voronoitreemaps

```yaml
title: "Computing Voronoi Treemaps: Faster, Simpler, and Resolution-independent"
authors: Arlind Nocaj, Ulrik Brandes
year: 2012
venue: Computer Graphics Forum 31(3) (EuroVis 2012)
doi: 10.1111/j.1467-8659.2012.03078.x
record: openalex search 2026-11-30 (doi 10.1111/j.1467-8659.2012.03078.x)
fulltext: KOPS (Konstanz) author copy, stored by the earlier review
local: /home/tux/graphlab/papers/maps/2012-nocaj-voronoi-treemaps.pdf sha256:df96edda3d4c83e08842a3b497400a0f688cc0552b5d44fc1150f758704cc928
code: none
read: full
read_parts: [§1–6, Algorithms 1–4, Figs. 1–7]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [paetzold-2025-npvoronoi, li-2026-ncp]
```

**Problem and contract.** Lay out a weighted hierarchy as nested convex polygons (a
Voronoi treemap): each child gets a cell inside its parent with area proportional to its
weight, and cells are near-centroidal for good aspect ratio. Exact geometry, no pixel
resolution.

**How it works.** One parent at a time (Alg. 1): Lloyd's method on a power diagram
(distance ‖p − s‖² − w). Each iteration: move every site to its cell centroid and cap
its weight by the squared distance to its cell border (Alg. 2 line 5); compute the power
diagram; scale each weight by √(target area / current area), capped by the distance to
the nearest site (lines 9–15); compute the diagram again. The invariant
‖s − t‖ > max(√w_s, √w_t) guarantees no empty cell (Lemmas 1–2, Thm 3). The power
diagram comes from a 3D lower convex hull of lifted points (x, y, x² + y² − w)
(Aurenhammer; § 4.4, Alg. 3), randomized incremental hull, then clipping to the convex
parent (O'Rourke linear polygon intersection). Cost O(n log n) per iteration for n
children. A displacement heuristic (Alg. 4) pushes neighbours of under-sized large cells
outward and cuts iterations by about 70 % with the same final area error (Fig. 7).

**Results, with their conditions.** Faster per iteration than the GPU sampling method of
Sud et al. on a comparable laptop CPU, at every tested size up to 600 sites (Fig. 5; their
numbers taken from the other paper, Java 6, Core2 2.5 GHz). A 16 K-node software
hierarchy in 35 s (Java) against 5:48 min for Balzer–Deussen's C code on the same Xeon
(Fig. 1); 12.5 s on a Core i7-2600K. Area error and aspect ratio are shown only as
convergence plots for 50 random sites (Fig. 7).

**Limits.** Only locally optimal area (§ 6). Weights and sites interact, so the
result depends on the start positions and the iteration order. No parallel scheme beyond
"levels below the top can run in parallel". No numbers for deep hierarchies.

**Takeaways for Everygraph.**
- The lab `cells` code (`9f0476a5d069:lab/e-map/gmap/src/cells.rs`) clips with O(k² · vertices) per
  Lloyd step and was 2.4–2.9× `hcls` (lab m1-07). The O(k log k) hull method and the
  displacement heuristic would remove most of that cost. So the m1-07 time penalty of
  cells is a property of the lab code, not of the method. This weakens one of the three
  m1-07 reasons against cells, not the other two (local metrics, bubble style).
  Where: m9-15 (the after-0.1 experiment). Cheapest test: none needed now; if m9-15 runs,
  implement the hull method and time it against `hcls`.
- Same weight cap as the lab code (nearest-site bound), so determinism and no-fallback
  results of m1-07 stay valid.

**Safe claims and do-not-claim.** Safe: "power-diagram treemaps can be computed in
O(n log n) per Lloyd iteration with no empty cells". Do not claim converged or optimal
areas, or any speed at 10⁶ cells: the paper has none.

**Citation leads.** Balzer & Deussen 2005 (Voronoi treemaps); Sud, Fisher, Lee 2010;
Gotz 2011 (dynamic Voronoi treemaps); Hahn et al. 2014 (stable Voronoi treemaps).

**Decision proposed.** monitor (input to m9-15 if it runs).

## paetzold-2025-npvoronoi

```yaml
title: "Neighborhood-Preserving Voronoi Treemaps"
authors: Patrick Paetzold, Rebecca Kehlbeck, Yumeng Xue, Bin Chen, Yunhai Wang, Oliver Deussen
year: 2025
venue: IEEE TVCG (2025), arXiv 2508.03445
doi: 10.1109/TVCG.2025.3633905
record: openalex search 2026-11-30 (doi 10.1109/tvcg.2025.3633905); arXiv 2508.03445v2
fulltext: https://arxiv.org/pdf/2508.03445
local: /home/tux/graphlab/papers/maps/2025-neighborhood-preserving-voronoi-treemaps.pdf sha256:1a5153842533ee45e5780df1b79216cec9fdefeb3c5e847f37bc4f1654bea1e9
code: https://github.com/cgmi/Neighborhood-Preserving-Voronoi-Treemaps (not read)
read: full
read_parts: [§1–8, Algs. 1–2, Tables 1–2, Figs. 1–7]
retrieved: 2026-11-30
area: r4-maps
cites: [nocaj-2012-voronoitreemaps, goertler-2018-bubbletreemaps, auber-2013-gospermap]
cited_by: []
```

**Problem and contract.** A Voronoi treemap whose sibling (and cousin) cells share a
border when their data are similar. Area ∝ weight; containment kept.

**How it works.** Bin and filter pairwise similarities into constraints (five bins, stop
at the first empty one; § 4.4). Per level: random CVT, Kuhn–Munkres matching of nodes to
CVT cells by distance, greedy swaps; then a round-robin optimisation of all diagrams of a
level, where a cell moves toward constrained cells that are not yet neighbours, and cells
grow to their weights only in the last 20 % of 150 iterations (Algs. 1–2). Estimated
cost d · n³ (§ 6).

**Results, with their conditions.** Table 2, share of constraints realised as shared
borders at the lowest level: countries 83 % (3 levels, 29 leaves), CIFAR-10 74 %, IMDB 69 %,
Flare 40 % (5 levels, 220 leaves, 547 constraints), **SP500 10 % (6 levels, 429 leaves,
1,798 constraints)**; random CVT 6–75 %, projection + scale (Nocaj–Brandes style) 6–71 %.
"With increasing hierarchy levels and constraints, the number of preserved neighborhoods
decreases significantly … works best for hierarchies of height 2 and 3" (§ 6). They also
cite Nocaj et al.: up to 50 % of neighbourhoods set at initialisation change during
optimisation. "If all nodes are highly connected … it is generally impossible to realize
all similarities as cell neighborhoods" (§ 4.4).

**Limits.** JavaScript prototype, a few seconds per level for ≤ 655 nodes; d · n³; no
user study of the interlocking edge glyph.

**Takeaways for Everygraph.**
- Independent confirmation of the m1-07 finding at small scale: in a space-filling
  layout with deep containment, sibling adjacency cannot carry graph neighbourhood once
  the similarity graph is dense; the best method keeps 10 % at depth 6. Our top quotient
  graph is nearly complete (lj: each top region linked to 44 of 70). So neither cells nor
  discs can make "touching = linked" true at the top levels; the map must say so
  (m5-12) and show coupling explicitly (matrix, ribbons).
- Nothing to adopt: the method's cost (d · n³) does not reach our 10⁵–10⁷ regions.

**Safe claims and do-not-claim.** Safe: "neighbourhood preservation in Voronoi treemaps
falls to about 10 % at six levels on a dense similarity graph". Do not generalise its
small datasets to our scale.

**Citation leads.** Buchin et al. 2011 (adjacency-preserving spatial treemaps);
Abuthawabeh & Aupetit 2020 (force-directed power diagrams); Hahn et al. 2014; Yao et al.
(power hierarchy).

**Decision proposed.** reject (as a layout); cite as evidence for m5-12's caption.

## pang-2019-mapsvstreemaps

```yaml
title: "An Experimental Comparison of Map-like Visualisations and Treemaps"
authors: Patrick Cheong-Iao Pang, Robert P. Biuk-Aghai, Simon Fong, Yain-Whar Si
year: 2019
venue: arXiv preprint 1909.09351 (extends VINCI 2017, doi 10.1145/3105971.3105976)
doi: 10.48550/arXiv.1909.09351
record: openalex search 2026-11-30; arXiv 1909.09351v1
fulltext: https://arxiv.org/pdf/1909.09351
local: /home/tux/graphlab/papers/r4-maps/round2/2019-mapsvstreemaps.pdf sha256:4da969a85f580f06debc6945a78048b4d7546c1fde545aaa4c462d190f8e636b
code: none
read: full
read_parts: [§1–5, Tables 1–11; Appendix tables skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: [gansner-2010-gmap, auber-2013-gospermap]
cited_by: []
```

**Problem and contract.** Do lay users read hierarchy relations more accurately in a
map-like region view than in treemaps?

**How it works.** n = 40 students, four order groups; static images of a 4-level student
enrolment hierarchy with meaningless labels and one fill colour; task: name the relation of
two labelled areas (direct/indirect parent/child, same level). Views: non-nested treemap
(Protovis), nested squarified treemap (JIT), map-like hexagon tiling (EHTA, their own).

**Results, with their conditions.** Accuracy: map-like 86 %, nested treemap 72 %,
non-nested 30 % (Table 6; paired t-test nested vs map-like p = .0008). Time per page of
five images: map-like 352 s, nested 273 s, non-nested 302 s (map-like slower than nested,
p = .0048). Ease-of-use: no significant difference; helpfulness: nested 4.9, map 4.3,
non-nested 3.9 (7-point). Comments: irregular shapes make size comparison hard; label
placement is crucial for reading the hierarchy.

**Limits.** Different tools per condition (confound); the authors' own map method; one
task; students; static images.

**Takeaways for Everygraph.**
- Visible nesting borders matter most: removing them (non-nested) dropped accuracy from
  72 % to 30 %. Our discs draw every region outline; keep outlines visible at every zoom
  (m5-06 rule). Map-like shapes gained accuracy but cost time — no case to make our map
  more "geographic".

**Safe claims and do-not-claim.** Safe: "visible nesting raised hierarchy-relation
accuracy from 30 % to 72 % in one 40-person study". Do not claim map-likeness is better
in general: confounded tools, slower.

**Citation leads.** Pang, Biuk-Aghai, Yang 2016 ("What makes you think this is a map?");
Biuk-Aghai et al. 2015 (liquid modelling maps).

**Decision proposed.** adopt (outline rule), as supporting evidence.

## planetiler-2026

```yaml
title: "Planetiler: vector tiles of the whole planet on one machine"
authors: Michael Barry and contributors
year: 2026
venue: software
doi: none
record: GitHub onthegomap/planetiler
fulltext: https://github.com/onthegomap/planetiler
local: none
code: https://github.com/onthegomap/planetiler @ 08c18de76bd5145b84673a0727b004476335d389 (Apache-2.0)
read: code
read_parts: [ARCHITECTURE.md §1–3, PLANET.md, collection/ExternalMergeSort.java lines 55–175, collection/FeatureGroup.java lines 1–100, file lists of archive/ and pmtiles/]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Build OpenStreetMap vector tiles for the planet on one machine,
with memory as a parameter and disk as the spill.

**How it works.** Three phases (ARCHITECTURE.md): (1) read sources, and for every zoom a
feature appears in, slice it into the tiles it touches and encode each piece as a 64-bit
sort key (zoom, x, y, layer, order) plus a MessagePack value; (2) `ExternalMergeSort`
appends pieces to chunk files, sorts each chunk in RAM, then reads them back with a k-way
merge (lines 55–60). A chunk is at most 2 GB and at most a third of the JVM heap; the
number of parallel sort workers is capped by `memLimit / chunkSize` (lines 121–126), so
less memory means fewer workers and more chunks, not a failure. (3) Emit tiles by
iterating the sorted pieces, group by tile id, encode and write to a `WriteableTileArchive`
(mbtiles, pmtiles, files). The tile order (`TileOrder`, e.g. Hilbert for PMTiles) is a
parameter of the feature group (FeatureGroup.java lines 71–100). User behaviour plugs in
through a `Profile`.

**Results, with their conditions.** Planet (`planet-211011.osm.pbf`, 64.7 GB): 3 h 21 min
on 16 CPUs, 128 GB RAM, 1.17 TB disk, to a 99 GB mbtiles (PLANET.md). `--storage=mmap`
with `-Xmx20g` is the documented low-memory mode. Author's numbers, one run.

**Limits.** Node locations need a large map (RAM or mmap) in OSM pass 1; the low-memory
mode is a switch, not a continuous trade.

**Takeaways for Everygraph.**
- *Emit one record per (tile, entity) at every zoom, then one external sort, then one
  streaming pass in tile-id order* is the simplest bounded design for #69. Compared with
  tippecanoe's zoom-by-zoom rewrite, it sorts more data once but needs no per-zoom pass.
  For our node records (~42 B with the name) and 2–4 zooms per node on average
  (assumption), Friendster gives 5.5–11 GB of records: one external sort with 1–4 GB
  chunks (arithmetic, not measured).
- *Memory-aware parallelism:* workers = min(cores, budget / chunk). This is a direct
  answer to the owner's "use the budget smoothly".
- *Architecture:* a `Profile` (what goes in a tile) separate from the sorter and from the
  archive writer. Our builder should keep the same seams: tile content rule (§ 3 of the
  spec) / sort / `MapWriter`.

**Safe claims and do-not-claim.** Safe: "Planetiler builds the planet's tiles with an
external merge sort whose chunk size and worker count follow the memory limit (code)".
Do not compare its times with any graph pipeline.

**Citation leads.** tippecanoe-2026; geojson-vt (stripe clipping); Protomaps basemap
builds; `TileOrder.HILBERT`.

**Decision proposed.** adopt the pattern (with tippecanoe's) in #69.

## pmtiles-2026

```yaml
title: "PMTiles version 3 specification and reference readers and writers"
authors: Protomaps (Brandon Liu and contributors)
year: 2026
venue: specification and software
doi: none
record: GitHub protomaps/PMTiles, spec/v3/spec.md
fulltext: https://github.com/protomaps/PMTiles/blob/main/spec/v3/spec.md
local: none
code: https://github.com/protomaps/PMTiles @ aec8fa1341222fdddb3318e9ffa8e18e19b312f7 (reference implementations BSD-3-Clause; the specification CC0)
read: full
read_parts: [spec/v3/spec.md (whole; lines 22–38, 150–191, 261–308, 348, 366 cited); js/src/index.ts lines 1, 160–195, 905–1000; python/pmtiles/pmtiles/tile.py lines 178–200; python/pmtiles/pmtiles/writer.py lines 25–55]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A single-file tile archive readable by HTTP range requests:
a 127-byte header, a root directory that must end within the first 16,384 bytes,
optional leaf directories, metadata (JSON) and tile data. Tile ids number tiles zoom by
zoom along a Hilbert curve.

**How it works.** Directories are varint columns (id deltas, run lengths, lengths,
offsets with "0 = contiguous"), compressed by the header's internal compression
(`tile.py` 178–200). A run length 0 marks a leaf directory entry. "It is discouraged to
create an archive with more than one level of leaf directories" (spec line 268); the
JavaScript reader follows up to 4 directory levels (`for (let depth = 0; depth <= 3;
…)`, index.ts 967). The reference Python writer starts at 4,096 entries per leaf and
doubles until the root fits, with no upper bound (`writer.py` 43–53). The JS reader
decompresses gzip with the browser's `DecompressionStream`, falling back to `fflate`
(index.ts 1, 160–195). Tile type `0x06` is MapLibre Vector Tile (spec line 191);
`0x00` is "unknown/other". "Clustered" means tile data is in tile-id order
(spec 150–163).

**Results.** Our check of the Hilbert numbering: for 20,000 random (z, x, y, k), the
in-zoom index of the ancestor at z − k equals the descendant's index shifted right by
2k (`zxy_to_tileid`; 0 mismatches). Our arithmetic on directory size: a root of leaf
entries, with leaf lengths of 150–400 KB and id gaps of 6·10⁴–4·10⁶, compresses to
about 6.0 bytes per entry (1,000–3,000 entries, `serialize_directory`).

**Limits.** The spec allows deeper leaves but discourages them; latency-optimized clients
assume the root is in the first request.

**Takeaways for Everygraph (for the `.egmap` freeze).**
- *Tile-count ceiling of our rule set.* Our spec: one level of leaves, at most 65,536
  entries per leaf, and the root plus the section table (48 + 64 × arrays bytes) within
  16,384 bytes. With 20 arrays the root has about 14,900 bytes, so about 2,480 leaves of
  65,536 tiles: ≈ 162 M tiles; with 100 arrays, ≈ 107 M (arithmetic from the 6 B/entry
  measure above). The Friendster lab map had 847,925 tiles. So the ceiling is far for
  0.1, but a graph of ~10⁹–10¹⁰ nodes (#114, u64 ids) may reach it. A two-level leaf rule
  is readable by the official JS reader today; deciding it now avoids a major version.
- *The head budget is shared.* Every array costs 64 bytes of the first 16 KiB, so the
  section table caps the number of arrays at about 230, and each array lowers the tile
  ceiling. Results as layers (one array per layer) would hit this. Freeze item: either
  one array family per layer kind with an index, or a second-level section table stored
  as a chunked array.
- *Gzip only is right for the browser:* `DecompressionStream("gzip")` is native, so the
  viewer needs no decoder library (the 150 KB budget of #77).
- *Writer shape:* the official writers buffer all entries, sort them, and size leaves by
  trial — the same as our `MapWriter`; nothing to change.

**Safe claims and do-not-claim.** Safe: "`.egmap` is a valid PMTiles v3 archive of tile
type 0". Do not claim that any PMTiles viewer can draw an `.egmap` (type 0 is opaque to
them).

**Citation leads.** MLT spec (maplibre-tile-spec), Tremmel 2025 (read earlier); COG and
FlatGeobuf for range-request formats; Overture/Protomaps practice for deep leaves.

**Decision proposed.** adopt (keep PMTiles v3); add the two freeze items above to the
`.egmap` checklist.

## ren-2025-embeddingatlas

```yaml
title: "Embedding Atlas: Low-Friction, Interactive Embedding Visualization"
authors: Donghao Ren, Fred Hohman, Halden Lin, Dominik Moritz
year: 2025
venue: arXiv preprint (Apple)
arxiv: 2505.06386
record: arXiv API 2505.06386v2
fulltext: https://arxiv.org/abs/2505.06386
local: /home/tux/graphlab/papers/maps/2025-ren-embedding-atlas.pdf sha256:3c1a9c85a5cac36683683404bbf0678bc0e6ee73806034a769cb1d6aede79dba
code: https://github.com/apple/embedding-atlas (MIT; not cloned)
read: partial
read_parts: [abstract, §1–2, feature list F1–F4, implementation section (Mosaic, DuckDB, WebGPU), performance section and Fig. 5]
retrieved: 2026-11-30
area: r4-maps
cites: [heer-2024-mosaic]
cited_by: []
```

**Problem and contract.** Explore millions of embedded points with linked metadata views
in the browser or a notebook widget.

**How it works.** The point view is WebGPU (order-independent transparency); a density
map is a WebGPU compute kernel (kernel density estimation with Deriche's approximation)
drawn as levels and contours. Metadata columns get automatic charts in a side bar
(numerical, categorical, multi-value), and a virtualized table. All views crossfilter
through Mosaic over DuckDB (implementation section). Selections can be exported to a
DataFrame from the Jupyter widget (`widget.selection()`), then charted in Altair.
Automatic cluster labels come from density-based clustering in 2D.

**Results, with their conditions.** 60 fps up to 4 M points and 25 fps at 10 M+, on an
Apple M1 Pro at 2× display scale (Fig. 5). Density mode costs more in pixel space.

**Limits.** Points only, no edges or hierarchy. Interactive crossfilter limited by
DuckDB-WASM memory (see heer-2024-mosaic §8).

**Takeaways for Everygraph.**
- *The closest product precedent for "map + automatic charts + table + crossfilter +
  notebook selection round trip"*: our design has the map and the Python round trip
  (`m.selection`), not the automatic per-column charts or the virtualized table
  (visual.txt G3, G7). Where: #72 (viewer UX), #76 (widget).
- *Automatic charts per column* is a low-cost default: each result column gets a
  histogram (numeric) or ranked bars (categorical) at region level from pre-aggregates.
- *Density as a layer*: an exact density raster per tile (Datashader-style) is our
  equivalent for "where is the edge mass", already proposed (sota-2026-11-26 G7).
- WebGPU is used for the hot path; our baseline stays WebGL 2 (D18; Firefox on Linux
  lacks WebGPU per the earlier review).

**Safe claims and do-not-claim.** Safe: the frame rates on the stated machine. Do not
compare with our viewer.

**Citation leads.** WizMap (Wang et al. 2023; WebGL + web workers + multi-resolution
summaries); Nomic Atlas; deepscatter; Latent Scope.

**Decision proposed.** adopt the feature pattern (automatic linked charts + table +
round-trip selection) as a target for the viewer and widget.

## roberts-2007-cmv

```yaml
title: "State of the Art: Coordinated & Multiple Views in Exploratory Visualization"
authors: Jonathan C. Roberts
year: 2007
venue: CMV 2007 (IEEE), 61–71
doi: 10.1109/CMV.2007.20
record: unpaywall doi:10.1109/CMV.2007.20 (OA copy at kar.kent.ac.uk)
fulltext: https://kar.kent.ac.uk/14569/1/Coordinated_%26_Multiple.pdf (the owner's download of 2026-11-30 is the same file)
local: /home/tux/graphlab/papers/r4-maps/2007-roberts-cmv.pdf sha256:d29d3991cb15d80ffe2f5e1aed04e5de82b6aab9d199d89c77fddcadb32b7b06
code: none
read: full
read_parts: [§1–8 (references skimmed); §3, §4, §5.1–5.2 read in round 1, §1–2 and §6–8 in the late-papers round]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A survey of coordinated and multiple views (CMV) for exploratory
visualization: data preparation, view generation, exploration techniques, coordination,
tools, human interface, usability.

**How it works / Results.**
- Brushing is "the principle approach" to linking; tools "forget the rich aspects of
  brushing: elements can be removed as well as added …, brush operations can be compound
  or determined by some underlying structure" (§ 4.3).
- Three coordination architectures: constraints, data-centric (a database couples the
  views, as Snap-Together), and model–view–controller with an abstract coordination model
  (§ 5.1). Overview generation for large data "without biasing the representation" is
  hard (§ 3.2). Update models: replace, replicate, overlay (§ 3).
- Large data: "naïve linear search algorithms used in coordination … need to be exchanged
  for better algorithms", or incremental rendering (§ 2).
- Human interface (§ 6): session history is "basic, with naïve history mechanisms, linear
  undo and only basic session save"; showing *which views are linked* (meta-information,
  as Improvise draws it) helps users.
- Usability (§ 7): Wang Baldonado et al.'s eight guidelines (diversity,
  complementarity, decomposition, **parsimony**, space/time trade-off, self-evidence,
  consistency, attention management); user studies in CMV papers "seem to be
  afterthoughts with few test subjects".

**Limits.** 2007; an opinion survey from conference discussions, "not meant to be a
comprehensive review"; no scale numbers, no study of its own.

**Takeaways for Everygraph.** Unchanged by the full read.
- *Brushing "determined by underlying structure"* is our case: selecting a region selects
  its subtree; the selection model (synthesis § 3) makes it explicit as a `point` clause on
  a region.
- *Data-centric coordination* is what Mosaic later generalized and what our engine (live)
  or the region table (static) can be.
- *Compound brushes* (add, remove, intersect) = the set operations of the proposal.
- From §§ 6–7, two cheap rules for the linked views: show which views a selection drives
  (self-evidence), and keep the number of views small (parsimony). Both are design
  guidance, not evidence.

**Safe claims and do-not-claim.** Safe: the taxonomy, the three architectures, and the
guideline list (attributed to Wang Baldonado et al. 2000). Do not cite it for performance
or for user evidence.

**Citation leads.** North & Shneiderman Snap-Together (AVI 2000); Boukhelifa et al.
coordination model (CMV 2003); Wang Baldonado et al. "Guidelines for using multiple views"
(AVI 2000); Chen "Compound brushing" (2004); Weaver Improvise (2004); Plumlee and Ware
(multiple views vs zooming); Convertino et al. 2003 (context switching).

**Decision proposed.** adopt as background for the selection proposal.

## rosvall-2010-alluvial

```yaml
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
```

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

## satyanarayan-2017-vegalite

```yaml
title: "Vega-Lite: A Grammar of Interactive Graphics"
authors: Arvind Satyanarayan, Dominik Moritz, Kanit Wongsuphasawat, Jeffrey Heer
year: 2017
venue: IEEE TVCG 23(1) (InfoVis 2016)
doi: 10.1109/TVCG.2016.2599030
record: crossref doi:10.1109/TVCG.2016.2599030
fulltext: https://idl.cs.washington.edu/files/2017-VegaLite-InfoVis.pdf
local: /home/tux/graphlab/papers/r4-maps/2017-satyanarayan-vegalite.pdf sha256:52145eafb8847da349d13721f11f6b61237099cb92fd23dc18605a6a3335f04f
code: https://github.com/vega/vega-lite (BSD-3-Clause; not cloned)
read: full
read_parts: [§1–7 (all), Figs. 1–11. Round 2 read §1, §3, §4.1–4.3; round 3 (2026-11-30) read §2, §4.4, §5–7]
retrieved: 2026-11-30
area: r4-maps
cites: [heer-2008-generalizedselection]
cited_by: [heer-2024-mosaic, heer-2025-mosaicselections]
```

**Problem and contract.** A declarative grammar for multi-view interactive charts. Views
compose by layer, concatenation, facet and repeat; interaction is specified as
**selections**, compiled to Reactive Vega.

**How it works.**
- *Selection* = `(name, type, predicate, domain|range, event, init, transforms, resolve)`
  (§4.1). Types: point, list, interval. A selection stores minimal **backing points** (one
  datum, a list, or two interval ends) and a predicate that tests any datum. Backing
  points are in **data space** by default, so a selection is reused across views with
  other encodings.
- *Transforms* (§4.2): `project` (match only given fields or channels, e.g. all points
  with the same `Origin`; also restricts an interval to one axis), `toggle` (shift-click
  adds or removes), `translate`, `zoom`, `nearest` (Voronoi, a bubble cursor). They
  commute.
- *Use* (§4.3): if-then-else in an encoding channel; materialized as input data
  (`filterWith`, with a `map` transform when schemas differ); as a scale domain (pan/zoom,
  overview + detail). Selections compose with **OR, AND, NOT**.
- *Resolve* (§4.4) when a selection exists in several views (repeat, facet, concat):
  `single` (one global instance, the default: a new brush replaces the previous one),
  `independent`, `union`, `intersect`, and `union others` / `intersect others` (a view's
  own selection is left out: crossfilter, Figs. 10–11).

**Results.** Expressiveness by examples covering Yi et al.'s seven interaction categories;
specifications an order of magnitude shorter than Vega's (§6). No user study and no
performance numbers for large data.

**Limits** (§7). Compile-time parts cannot change interactively (e.g. which field to
bin); no lasso; relaxed selections (heer-2008) not expressible by default but can be a
custom transform; no visual links between views; all data in the browser (the reason for
VegaFusion and Mosaic).

**Takeaways for Everygraph.**
- *Backing points + predicate, in data space.* A region selection is one backing point
  (region id) with the predicate "node in region"; `project` by a field is "all nodes of
  the same community at level k" or "the same label".
- *List + toggle* gives multi-select without lasso; *interval* over a histogram gives
  "PageRank in [a, b]". Both serialize to short JSON: they fit the viewer's URL state.
- *Complement (NOT)* is part of the algebra: our model should keep it (Cytoscape.js
  has it too).
- *Default `single`*: a new brush replaces the old one unless the user asks to combine.
  Our viewer should keep that default.
- *Cross-filter must not filter its own view*; and with overlays (Fig. 11) the brushed
  view also highlights: two different needs, two resolutions.

**Safe claims and do-not-claim.** Safe: the components above (§4). Do not claim
Vega-Lite scales to millions of rows in the browser, or that its selection model has been
tested with users.

**Citation leads.** Reactive Vega (2016); Altair; heer-2024-mosaic; DEVise, VQE, VIQING,
Improvise (selections as queries, §2.3); Domino (visual links, §7).

**Decision proposed.** adopt its selection vocabulary for the proposal (types,
`project`, `toggle`, resolve incl. "others", NOT); defer Vega-Lite export to the
chart-export issue.

## sengupta-2025-webgpu

```yaml
title: "From WebGL to WebGPU: A Reality Check of Browser-Based GPU Acceleration"
authors: Sthitadhi Sengupta, Nan Wu, Matteo Varvello, Krish Jana, Songqing Chen, Bo Han
year: 2025
venue: ACM Internet Measurement Conference (IMC) 2025, pp. 1018–1024
doi: 10.1145/3730567.3764504
record: crossref doi:10.1145/3730567.3764504
fulltext: owner download (CC BY 4.0, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/2025-sengupta-webgpu.pdf sha256:b1fb5d14117d47d95a8b175cedc592325c041dbc51f02ed311c749b4b09b657b
code: none found
read: full
read_parts: [§1–§7, Table 1, Figs. 1–4]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Is WebGPU faster than WebGL for general-purpose *compute* in a
browser? Rendering is out of scope.

**How it works.** 16 PolyBench kernels and 2 CHStone functions (SHA-256, AES-128) in C++,
each as CPU, WebGL (fragment shaders) and WebGPU (compute shaders), compiled with
Emscripten to JavaScript and to WebAssembly: six configurations, five input sizes, mean of
5 runs (§3). One machine: Ryzen 9 5900, RTX 3080, Windows 11, Chrome 135, April 2025.

**Results, with their conditions.**
- Fixed setup: about 0.2 s for WebGPU (adapter and device), 0.1 s for WebGL (context)
  (§4.1). So the CPU wins for small inputs; GPU APIs win for large ones.
- Large inputs: WebGPU more than 10% faster than WebGL on some kernels (Covariance, Bicg,
  Doitgen) through workgroup control (§4.2).
- Loops driven from the CPU (Jacobi, heat, FDTD …): WebGPU more than 37% faster, because
  WebGL cannot keep intermediate data on the GPU between iterations (§4.2).
- WebGL lost its context (out of GPU memory) on several large inputs (Fig. 3).
- WebAssembly vs JavaScript matters little once the work is on the GPU (§4.3).

**Limits.** One machine and one browser; compute only; averages of 5 runs without spread;
float32 only.

**Takeaways for Everygraph** (r4 synthesis § 6, rendering stack).
- Nothing here bears on drawing tiles: keep the WebGL 2 core.
- If the viewer ever computes in the browser (client-side filtering, aggregation or layout
  refinement over iterations), use WebGPU compute, not WebGL tricks; budget a 0.2 s
  start-up; keep data on the GPU across iterations.
- WebGL context loss on GPU memory exhaustion is a real failure mode: the viewer's GPU
  caches must be sized to the device and the viewer must handle `webglcontextlost`.
- Where: § 6 note; m5 viewer robustness. Cost: a handler and a cap. Test: force a context
  loss in a Playwright run.

**Safe claims and do-not-claim.** Safe: "on one RTX 3080 in Chrome 135, WebGPU setup cost
about 0.2 s and WebGPU was faster than WebGL for large and loop-driven compute kernels
(§4)". Do not claim anything about rendering speed or other GPUs and browsers.

**Citation leads.** GraphWaGu (Dyken et al. 2022, WebGPU graph layout and rendering);
GL2GPU (WWW 2025).

**Decision proposed.** monitor; adopt the context-loss handling.

## sigma-2026

```yaml
title: "sigma.js 4 with graphology; Gephi Lite"
authors: Alexis Jacomy, Guillaume Plique, Benoît Simard (sigma.js); Gephi contributors (Gephi Lite)
year: 2026
venue: software
doi: none
record: GitHub jacomyal/sigma.js; GitHub gephi/gephi-lite
fulltext: https://github.com/jacomyal/sigma.js ; https://github.com/gephi/gephi-lite
local: none
code: https://github.com/jacomyal/sigma.js @ fe51921feb6ea2f601b18364e004295ec5b3af9a (MIT); Gephi Lite README only (GPL-3.0)
read: code
read_parts: [sigma packages/sigma/src/sigma.ts lines 180–340 (reducers); packages/ list; Gephi Lite README.md (whole)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** sigma.js renders a graphology graph with WebGL; Gephi Lite is a
browser version of Gephi built on both.

**How it works.** Rendering state is applied through **reducers**: `nodeReducer(node,
data) → displayData` and `edgeReducer` are called for each element at render time
(sigma.ts lines 183, 312, 339), so highlight, selection and filters are functions of app
state, not mutations of the graph. Packages include layers over Leaflet and MapLibre and
a GPU ForceAtlas2. Gephi Lite (README) ships `@gephi/gephi-lite-broadcast`, "helpers to
control a Gephi Lite instance in another tab or frame".

**Results.** None read.

**Limits.** The whole graph lives in graphology in the page.

**Takeaways for Everygraph.**
- *Reducers = selection and filters as pure functions over app state.* The same
  separation suits our viewer: tiles are immutable; a frame is drawn from (tiles,
  selection clauses, display filter, colour layer). It keeps the URL state and the
  Python state the only sources of truth.
- *Control from another window* (Gephi Lite broadcast) is the shape of our "Python →
  viewer" channel in the static mode without a server (postMessage), for #76 outside
  Jupyter.

**Safe claims and do-not-claim.** Safe: reducer design (code). Do not claim sigma scales
to our map sizes.

**Citation leads.** graphology-layout-forceatlas2; Gephi (desktop) filters and
appearance; Retina (sigma-based sharing tool).

**Decision proposed.** adopt the reducer pattern in the viewer design; reject the library
for the map (no tiles), keep it as a candidate for a small local view (#312).

## stolper-2014-pva

```yaml
title: "Progressive Visual Analytics: User-Driven Visual Exploration of In-Progress Analytics"
authors: Charles D. Stolper, Adam Perer, David Gotz
year: 2014
venue: IEEE TVCG 20(12):1653–1662 (VAST 2014)
doi: 10.1109/TVCG.2014.2346574
record: crossref doi:10.1109/TVCG.2014.2346574
fulltext: owner download (IEEE Xplore, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/2014-stolper-pva.pdf sha256:1cbded39cb55a0eefd317e5d80eff130ea17bd4fb4349c4e880fbc46c080067e
code: none
read: full
read_parts: [§1–§7, Table 1, Figs. 1–8]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [angelini-2018-pvareview, fekete-2016-progressive]
```

**Problem and contract.** Avoid "compute, wait, visualize": show partial results of a long
analytic while it runs and let the user steer it. A *progressive* analytic gives partial
results in the same form as the final ones, improving over time; a *user-driven* one
accepts input while it runs (§4.1).

**How it works.**
- Seven design goals (§4.3): analytics give increasingly meaningful partial results (1),
  let users focus on (2) and ignore (3) subspaces; views minimize distraction by not
  changing too much (4), cue where new results are (5), refresh on demand (6), and offer a
  way to steer (7).
- Progressive Insights: SPAM sequential-pattern mining changed from depth-first to
  breadth-first, so short frequent patterns come first and a queue allows priority and
  pruning (§5.2).
- List view: new results are not inserted; purple marks show where they would go and how
  many; a mini-map shows pending results; refresh is the user's choice (§5.3). Scatterplot:
  demoted top-n items shrink and turn hollow instead of vanishing, a Clear button removes
  them; a density heatmap shows all results (§5.4). Tree view: a "?" icon for unexplored
  branches; clicking it prioritizes that branch; prune and hide (§5.5).
- Parameter changes push a new run on a run stack; "resume previous" restores a paused
  run without loss (§5.6).

**Results.** One 2-month case study with one medical informatician, 87,000 patients;
runs of up to 30 minutes; "many of the insights emerged while only partial results were
available" (§6). No controlled measure.

**Limits.** n = 1, the authors' own system; no time or accuracy numbers.

**Takeaways for Everygraph** (r4 synthesis § 5).
- Our partial results are exact prefixes (committed community levels, tiles of zooms 0–k),
  so the risk Stolper manages is not wrong values but **changing views**. Adopt three of
  its view rules for the viewer and notebook cards: (a) new results do not move what the
  user is looking at; (b) a cue says that newer results exist and where; (c) the user
  refreshes. A partial `.egmap` that gains deeper zooms is the case.
- Breadth-first order is the reason early results are representative; our top-down
  builds already have it (coarse levels first).
- A run stack ("resume previous") fits restartable runs with provenance; after 0.1.
- Where: ux-contract rule for partial results (§ 5's proposal gains (a)–(c)). Cost: small.
  Test: X7-like desk test with one story of a map that deepens while open.

**Safe claims and do-not-claim.** Safe: "Stolper et al. propose design goals for
progressive views: cue new results and refresh on demand (§4.3)". Do not claim measured
benefit; the evidence is one case study.

**Citation leads.** Hetzler et al. 2005 (dynamic visualization criteria); Fisher et al.
2012 (sampleAction).

**Decision proposed.** adopt (a)–(c) into the partial-results rule; defer the run stack.

## tao-2021-kyrixs

```yaml
title: "Kyrix-S: Authoring Scalable Scatterplot Visualizations of Big Data"
authors: Wenbo Tao, Xinli Hou, Adam Sah, Leilani Battle, Remco Chang, Michael Stonebraker
year: 2021
venue: IEEE TVCG 27(2):401–411 (VIS 2020)
doi: 10.1109/TVCG.2020.3030372
record: crossref doi:10.1109/TVCG.2020.3030372; arXiv 2007.15904
fulltext: https://arxiv.org/abs/2007.15904
local: /home/tux/graphlab/papers/r4-maps/2021-tao-kyrixs.pdf sha256:037021264ad83c3b2ea17fa93870cbd7d049a271d4141bd28c0f100b1734ad2d
code: https://github.com/tracyhenry/Kyrix (not cloned)
read: full
read_parts: [§1–10 (all), Figs. 1–10, Tables 1–3; round 2 read §1–2, §6 and the tables, round 3 (2026-11-30) read the rest and re-read §6.3]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [heer-2024-mosaic]
```

**Problem and contract.** Pan/zoom scatterplots ("SSV") of 10⁷–10⁹ objects with a
declarative grammar. Layout goals (G3): no or bounded overlap (θ), a mark budget K per
viewport, **zoom consistency** ("if one object is visible on zoom level i … it should
stay visible on all levels j > i", G3-c), and abstraction quality (G3-d). Interactive goal:
response under 500 ms (G4-b).

**How it works.**
- *Single node (§6.2).* Distance between marks is the normalized chessboard distance
  (ncd); every pair must have ncd ≥ θ; θ also enforces the budget K by a binary search.
  Bottom-up clustering: start one cluster per object below the deepest level; build level
  i by visiting the clusters of level i + 1 **in importance order** and merging each into
  its nearest cluster of level i if their ncd < θ, else adding it. Zoom consistency
  follows by induction. O(n log n) per level with an R-tree.
- *Distributed (§6.3).* KD-tree partitions with about M = 2 M objects each (Step 1);
  the single-node algorithm runs on each partition in parallel (Step 2); then the KD
  splits are processed bottom-up (Step 3): only clusters within θ of a split are
  visited, **in coordinate order along the split**, each compared with the last added
  cluster; when two are closer than θ the less important one merges into the other.
  The partitioning is computed once at the bottom level and reused for all levels.
- *Serving (§6.4).* One PostgreSQL/Citus table per partition and level, a GiST index on
  the mark box, viewport queries to the partitions that intersect it; the top L levels
  are merged into one table.

**Results, with their conditions.** Google Cloud Kubernetes, n1-standard-8 nodes (8 vCPU,
30 GB), 8 partitions per node (§8.1).
- Serving, 95th percentile (Table 1): data fetch 14–32 ms; network 1 ms, but 223–254 ms
  for the taxi heatmap/contour (small θ, many marks). Synthetic SYN: under 20 ms from
  32 M to 1 B objects (Fig. 9).
- Indexing (Table 2): 1 B Reddit comments 133.8 min (circles) and 179.7 min (text);
  178.3 M taxi trips 20–22 min; 17.3 M liquor 8.2 min. **Redistributing data** is the
  largest part (94–100 min of the 1 B cases). **Border merge (Step 3) is not always
  cheap**: 61.3 min of 179.7 for Reddit text (20 zoom levels, larger marks), 18.2 min for
  Reddit circles; the largest number of clusters along one split was 16,647. Time about
  doubles when data doubles (Fig. 10).
- Authoring: 3.7–9.2× fewer specification lines than Kyrix (Table 3); the layout
  generator is 1,439 lines.

**Limits.** Points, not graphs; mark position = one object's position; a multi-node
database; static data (no incremental update); discrete levels with possible abrupt
changes; no user study.

**Takeaways for Everygraph.**
- *Zoom consistency by construction* is the same rule as our spec § 3.1 (with MSAGL.js
  and Been et al.). Ours comes from the hierarchy and `zmin`, so it needs no clustering.
- **Correction (round 3).** Round 2 called Kyrix-S's "partition, then fix the borders"
  the bounded-memory form of our global greedy label rule. It is not. Step 3 resolves
  border conflicts in coordinate order against the last added cluster, not in the global
  importance order, so the result depends on where the KD splits fall — and the splits
  depend on M, the memory per partition. For us that would make labels depend on the
  memory budget, which spec § 3 forbids ("never on which tile … or which budget").
  The pattern that keeps our bytes is blelloch-2012's schedule with a border exchange.
- *Data movement dominates offline cost* (Table 2), as in the lab tracer: sort once,
  reuse the partitioning across levels, then stream. This supports one Hilbert sort for
  all zooms (synthesis § 1.2 item 2).
- *Merge top levels into one table* is the same idea as PMTiles' small top zooms in the
  root directory: few, small, always-fetched tiles.

**Safe claims and do-not-claim.** Safe: "Kyrix-S serves zoom-consistent scatterplots of
10⁹ points with p95 fetch ≤ 32 ms from a multi-node database (Table 1), built offline in
under 3 hours (Table 2)". Do not say its border fix-up preserves a global greedy order;
do not compare its times with a single-machine graph map.

**Citation leads.** Kyrix (EuroVis 2019, row 136 of the second citation graph);
ForeCache (Battle 2016); Guo et al. and Chen et al. (blue-noise overlap removal, refs 11,
23); Das Sarma et al. (ref 15: layout with a subset of G3 is NP-hard).

**Decision proposed.** keep as evidence for zoom consistency and for "sort once, reuse
the partition"; **reject** its border fix-up as the model for our label stage.

## tippecanoe-2026

```yaml
title: "tippecanoe: vector tiles from large feature collections"
authors: Felt (fork of Mapbox's tippecanoe), Erica Fischer and contributors
year: 2026
venue: software
doi: none
record: GitHub felt/tippecanoe
fulltext: https://github.com/felt/tippecanoe
local: none
code: https://github.com/felt/tippecanoe @ a888304b19cf1ed144341a8218a9421f47248d4e (BSD-2-Clause)
read: code
read_parts: [main.cpp lines 121–241 (file limits), 405–430, 745–1140 (radix sort); tile.cpp lines 439–525 (rewrite to child tiles), 1118–1210, 1661–1765 (write_tile), 3268–3300 (traverse_zooms); projection.cpp lines 151–165; pmtiles_file.cpp lines 150–300]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Build a tile pyramid from billions of features with memory
bounded by a fraction of physical RAM and disk as the spill.

**How it works.**
1. *Parse* features into per-reader geometry and index temp files.
2. *Sort by spatial index on disk* (`radix`, main.cpp 1089–1140): the index is a 64-bit
   Hilbert or quadkey value of the feature (`encode_hilbert`, `encode_quadkey`,
   projection.cpp 151–165; the default is chosen at main.cpp ~3676). The radix step splits
   the input by key prefix into as many files as can be open at once, and recurses until
   a part fits in `memsize / 2` (`radix1`, main.cpp 745); in-memory sorting is used only
   for parts that fit (main.cpp ~906).
3. *Zoom by zoom* (`traverse_zooms`, tile.cpp 3268): at zoom z, each tile reads its
   features in order, writes the tile, and **rewrites each feature into the temp file of
   its child tiles** for zoom z+1 (`rewrite`, tile.cpp 439–525; `child_shards`). So each
   zoom reads the previous zoom's output, not the original input, and the input shrinks
   as features are dropped.
4. *Output.* To mbtiles (SQLite) or a directory; for PMTiles (`pmtiles_file.cpp`): read all
   tile ids from SQLite into memory, `stable_sort` them by PMTiles tile id, copy the blobs
   into a temp file in clustered order while deduplicating identical tiles by hash, then
   build root and leaf directories (lines 150–300).

**Results.** No numbers read (README not checked for benchmarks).

**Limits.** The PMTiles path writes the tile data twice (SQLite, then the clustered copy)
and holds every tile id in memory (8 B per tile). Feature dropping per zoom is by rate
or by density, not by a declared monotone rule (sota-2026-11-26 G3).

**Takeaways for Everygraph.**
- *Sort once by a space-filling key, then stream.* For our `.egmap`, the PMTiles tile id
  within a zoom is the Hilbert index at that zoom, and the Hilbert index of a point at
  zoom z is the prefix of its index at a deeper zoom (the curve is self-similar; checked
  with `zxy_to_tileid` of the PMTiles Python reference, `python/pmtiles/pmtiles/tile.py`,
  on 20,000 random (z, x, y, k): 0 mismatches). So one
  sort of node records by their Hilbert key at zoom 16 orders them for every zoom at
  once. Where: #69 builder. Conditions: entities whose disc meets several tiles (regions,
  large nodes) need one record per tile met, emitted at the zoom where that happens.
  Cost: a sort of 65.6 M (key, id) pairs ≈ 1 GB, in RAM (arithmetic). Test: build lj's
  tiles both ways and compare bytes and peak RSS.
- *Per-zoom temp streams, then concatenate.* Writing each zoom's tiles to its own temp
  file and concatenating them in zoom order gives the clustered order PMTiles needs, with
  one tile per zoom open at a time. This replaces the lab builder's "every tile in RAM".
- *Degrade gradually:* the in-RAM run size is a fraction of the memory available; with
  less memory there are more runs and more merge passes, not a failure. This is the shape
  the owner asks for (budget use without cliffs).
- *Architecture:* parse → sort → per-zoom traversal → output backend (mbtiles, dir,
  pmtiles) are separate stages with files between them; the output format is a backend.

**Safe claims and do-not-claim.** Safe: "tippecanoe sorts features by a Hilbert or
quadkey index with a memory-bounded radix sort and builds zooms from the previous zoom's
output (code)". Do not claim tippecanoe's selection is monotone across zooms.

**Citation leads.** Planetiler (planetiler-2026), geojson-vt, Tile-reduce; COPC/untwine
and the Potree converter for out-of-core level-of-detail builds of billions of points.

**Decision proposed.** adopt the pattern (external or in-RAM sort by Hilbert key, per-zoom
streams) in #69; experiment on lj and Friendster under 16 GiB.

## wills-1996-selection

```yaml
title: "Selection: 524,288 Ways to Say \"This is Interesting\""
authors: Graham J. Wills
year: 1996
venue: IEEE Symposium on Information Visualization (InfoVis) 1996, pp. 54–60
doi: 10.1109/INFVIS.1996.559216
record: crossref doi:10.1109/INFVIS.1996.559216
fulltext: owner download (IEEE Xplore, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/1996-wills-selection.pdf sha256:978c0907fc6dc3f6a7b8cad398d58e0e7f4006111d3e3f271e96c407ee841a7e
code: none
read: full
read_parts: [§1–§6, Tables 1–3, Figs. 1–8]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** A taxonomy of selection in visualization systems, where each
item is selected or not, and the user marks a set of items with a tool (§2).

**How it works.**
- Axes: *memory* (each selection source keeps its own state and the result is recomputed,
  as dynamic queries; or memoryless: only the current state), *area* (brush: applied while
  dragging; lasso: applied when drawn), *data dependency* (the tool's area depends on the
  data or not), and the *operation system* (§2).
- An operation maps (state, indicated) ∈ {0,1}² to a new state: 16 operations, 2^16
  systems. Excluding those that select unmarked, unselected items and the useless ones
  leaves five: replace, intersect, add, subtract, toggle (§3, Fig. 3).
- Criteria: simple, powerful (any subset reachable), forgiving (a near miss is easy to
  fix). Toggle is the only practical one-operation system. Recommended (Table 3, in
  order): toggle; replace/toggle; add/subtract; add/intersect; all five with a visible
  mode indicator. Two operations on one modifier key work; Windows 95's two modifiers
  (shift, control) are rarely understood (§3).
- Toggle with a brush makes items flicker; brushes go with replace or add/subtract (§4).
- Memory-based systems are forgiving but hard to coordinate across a map, a scatterplot
  and a network view (§2).

**Results.** None measured: a design argument with examples (EDV, FilmFinder, scatterplot
brushing, Windows 95). EDV's default: rectangular lasso, replace/toggle.

**Limits.** Binary interest only; no user study; the count 524,288 is "more in fun".

**Takeaways for Everygraph** (r4 synthesis § 3, the selection model).
- **An independent school agrees with the model.** The clause model (Mosaic, Vega-Lite)
  is a memory-based system in Wills's terms; its resolutions cover his operations:
  last = replace, union = add, intersect = intersect, complement + intersect = subtract,
  and the `list` clause gives toggle. This answers § 9's "four of five sources from one
  lab" doubt for the vocabulary.
- **Gesture rule for the viewer:** click = replace, modifier-click = toggle; brush or lasso
  = replace, modifier = add, second modifier = subtract only if a visible mode indicator
  shows it. Never toggle with a brush. The full five-operation system only behind a
  visible mode.
- Where: m5-10/m5-06 interaction rules; X7 desk test adds one story per gesture. Cost: a
  table row. Test: X7.

**Safe claims and do-not-claim.** Safe: "five selection operations remain after removing
the useless ones; two-operation systems such as replace/toggle are the recommended
default (Wills 1996, §3, Table 3)". Do not claim user evidence: the paper has none.

**Citation leads.** Ahlberg and Shneiderman 1994 (dynamic queries); Eick and Wills 1995.

**Decision proposed.** adopt the gesture rule; the model stays as proposed.

## woodburn-2019-hierarchyeval

```yaml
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
```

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

## zgraggen-2017-progressive

```yaml
title: "How Progressive Visualizations Affect Exploratory Analysis"
authors: Emanuel Zgraggen, Alex Galakatos, Andrew Crotty, Jean-Daniel Fekete, Tim Kraska
year: 2017
venue: IEEE TVCG 23(8)
doi: 10.1109/TVCG.2016.2607714
record: crossref doi:10.1109/TVCG.2016.2607714 (23(8):1977–1987)
fulltext: the copy found is Zgraggen's PhD thesis (Brown, 2018), chapter 5, "substantially similar to" the TVCG paper (thesis § 5 header)
local: /home/tux/graphlab/papers/found/10_1109_TVCG_2016_2607714.pdf sha256:993eb772d3e1aeeca7092008e05d5ab7582a2c198d80e1caef550a35c4d211e2
code: none
read: full
read_parts: [thesis chapter 5, §5.1–5.8, Figs. 5.1–5.10 (the paper's content); other chapters not read]
retrieved: 2026-11-30
area: r4-maps
cites: [fekete-2016-progressive]
cited_by: []
```

**Problem and contract.** Compare instantaneous, blocking and progressive linked
histograms in open-ended exploration.

**How it works.** 24 students; within-subject visualization condition, between-subject
delay (6 s or 12 s, simulated) and dataset order; 10,000-row datasets; progressive = 10
updates of 1,000 rows with 95 % CIs or ±% margins; think-aloud insights coded by the
first author; logs.

**Results, with their conditions.** Insights per minute: instantaneous 1.477, progressive
1.361 (no significant difference, BF10 = 0.13), blocking 1.069 (worse than both).
Coverage per minute: 1.55 %, 1.31 %, 0.85 % (blocking worse). Brushes per minute:
4.64 / 2.11 / 1.19 (all different). Users moved on before completion more with
progressive (46 % completed vs 56 % blocking). Insights were not checked for correctness;
"cases [of misinterpretation] are also hard to capture" (§ 5.7).

**Limits.** Small, simulated delays; students; insight count, not accuracy; one
refresh schedule.

**Takeaways for Everygraph.**
- Supports § 5's rule: a partial result shown early is better than a spinner, and close
  to instant. Our exact prefixes (committed levels, coarse zooms) avoid the open risk the
  paper names (wrong early insights), because they are exact. Approximate kernels must
  still show their bound (moritz-2017-trustverify).
- Where: ux-contract rule (§ 5); live mode (m5-07).

**Safe claims and do-not-claim.** Safe: "in a 24-person study, progressive views gave
about the same insight rate as instant views, and more than blocking ones". Do not claim
progressive results are understood correctly: accuracy was not measured.

**Citation leads.** Liu & Heer 2014 (latency; r10 has liu-2014-latency); Stolper 2014
(missing M6); Fisher et al. 2012 ("Trust me, I'm partially right").

**Decision proposed.** adopt (as evidence for the § 5 rule).

## zhang-2018-bgs

```yaml
title: "BGS: A Large-Scale Graph Visualization Tool (Big Graph Surfer)"
authors: Fangyan Zhang, Song Zhang, Christopher Lightsey, Sarah Harun, Pak Chung Wong
year: 2018
venue: IS&T Electronic Imaging 2018, Visualization and Data Analysis (VDA), 378-1–378-9
doi: 10.2352/ISSN.2470-1173.2018.01.VDA-378
record: crossref doi:10.2352/ISSN.2470-1173.2018.01.VDA-378
fulltext: owner download (IS&T, open access, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/2018-zhang-bgs.pdf sha256:f5f8620daed4e9958c89e8eec2183605d4953a0d2b1680b92204a9e9ca0ffd8e
code: none found
read: full
read_parts: [all 9 pages: architecture, hierarchy, view and visualization modes, case studies, Table 2, discussion]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Explore graphs too large for one machine's memory by a cluster
hierarchy: expand and collapse clusters, search, and show edges between levels.

**How it works.**
- Spark on an HPC cluster builds a Louvain hierarchy and serves filtering and aggregation;
  R/Shiny with visNetwork draws in the browser (Fig. 1).
- Hierarchy view (vertical links) and graph view (links within a level); "crossover edges"
  link an expanded cluster's children to neighbours at other levels. Checking them costs
  m × n candidate pairs for m children and n neighbours.
- Minimum mode (only one expanded path; older expansions collapse) and Add-Up mode (keep
  all expansions); Local-Memory mode (whole graph in the client) and Distributed-Memory
  mode (fetch only the neighbours' and children's data, once per expansion).
- Search shows a node with its hierarchy path, or several nodes with common neighbours.

**Results, with their conditions** (Table 2, cluster size and nodes not stated).
Friendster (65.6 M nodes, 1.8 B edges, 30 GB): clustering 4.2 h, loading 3 min, about 20 s
delay per interaction in Distributed-Memory mode; Facebook (4,039 nodes) and Flight (3,125
nodes): 1–3 s. No user study; the usability claims are the authors' case studies.

**Limits.** The authors': clustering must run before viewing; large memory needed; the
delay grows with the crossover edges of an expansion. Ours: "real time" in the abstract
means about 20 s per expansion on Friendster on an unstated cluster.

**Takeaways for Everygraph.** None new: expand/collapse over a cluster hierarchy is
ASK-GraphView's, already covered; our map shows every level as nested discs with tiles,
so an expansion does not query a back end. Two facts are useful as comparison points:
a 4.2 h distributed Louvain on Friendster, and ~20 s per expansion. Both are distributed
and unspecified, so they are context, not a baseline for our single-machine numbers. The
thesis's sampling benchmark (missing.md M3) is not in this paper.

**Safe claims and do-not-claim.** Safe: "BGS reported about 20 s per expansion on
Friendster after 4.2 h of clustering on Spark (Table 2)". Do not cite "1 billion nodes in
real time".

**Citation leads.** Zhang's PhD thesis (M3); PNNL work by P. C. Wong.

**Decision proposed.** reject as a source of technique; keep as a comparison point.

## zinsmaier-2012-lodrendering

```yaml
title: "Interactive Level-of-Detail Rendering of Large Graphs"
authors: Michael Zinsmaier, Ulrik Brandes, Oliver Deussen, Hendrik Strobelt
year: 2012
venue: IEEE TVCG 18(12) (InfoVis 2012)
doi: 10.1109/TVCG.2012.238
record: crossref doi:10.1109/TVCG.2012.238 (18(12):2486–2495)
fulltext: author PDF (graphics.uni-konstanz.de), stored by the earlier review
local: /home/tux/graphlab/papers/maps/2012-zinsmaier-lod-rendering.pdf sha256:da3742d47ec2662761472b7b17b48c1b602c198f588b0bf4dec51749b15fd73c
code: none
read: partial
read_parts: [abstract, §1, §2 (related work on node and edge aggregation), method overview (density-based node aggregation, edge cumulation)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
```

**Problem and contract.** Draw a laid-out graph of millions of nodes and edges at
interactive rates, by aggregation computed per frame on the GPU, with no precomputed node
hierarchy.

**How it works.** Node density by kernel density estimation (after Lampe and Hauser),
with a two-pass seed-point rendering; density peaks become aggregate nodes; edges are
cumulated between the aggregates they connect (start and end points taken from the
density field). Aggregates are implicit: pixels, with no link back to the edges they
summarize (§2, method).

**Results.** "Up to ~10⁷ nodes and up to ~10⁶ edges at interactive rates" (§1; machine
not checked in this pass).

**Limits.** Implicit aggregation (no picking, no exact counts); depends on a global
layout and a GPU; view-dependent results.

**Takeaways for Everygraph.** It is the image-space alternative to our object-space,
precomputed aggregates. It gives edge patterns with no build cost but no exact numbers
and no stable content across machines — against D18 and the census of spec § 6. Keep it
only as a candidate for a live, GPU-optional "density" layer; the exact per-tile raster
(datashader-2026) serves the same need within our rules.

**Safe claims and do-not-claim.** Safe: the method and its stated scale. Do not compare
its rates with our viewer.

**Citation leads.** Lampe & Hauser (KDE graph rendering, 2011); van Liere & de Leeuw
(GraphSplatting, 2003); edge cumulation follow-ups.

**Decision proposed.** reject for the static map; monitor for a live GPU layer.
