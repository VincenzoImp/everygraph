# r4-maps — queue

## Scope

- **Question.** For everything Everygraph is or plans to be in layout, maps, tiles, the
  `.egmap` format, the viewer and the visual-analytics environment around it: what is the
  best known way, at which scale and cost, and what must change in our design before 0.1?
  Sub-questions are those of AREAS.md (r4-maps) and the maps section of QUESTIONS.md.
- **Issues covered** (plan/issues): m5-00 to m5-17 (layout, format, builder, search,
  viewer core and UX, edges, live mode, static export, widget, performance and
  accessibility, honest map, overlays, design system, summary export, non-visual
  navigation, coordinate precision); m1-05, m1-06, m1-07, m1-12 (closed lab work, re-checked
  for evidence); m4-07 (map hierarchy builder, shared with r3); m4-08 (comparison tools,
  visual side); m6-09 (graph profile charts); m7-04 and m7-09 (views and subgraphs, the
  selection side); m9-01 (browser tier), m9-05 (GPU layout), m9-06 (desktop), m9-15
  (cells), m9-16 (local view).
- **Terms.** graph layout, large graph drawing, multilevel, force-directed, stress,
  negative sampling; hierarchical graph visualization, clustered graph, compound graph,
  graph map, GMap, semantic zoom, level of detail, tile pyramid, vector tiles, PMTiles,
  MapLibre Tile, data tiles; treemap, circle packing, Voronoi treemap, power diagram;
  edge bundling, edge aggregation, density map; label placement, active ranges, popping;
  coordinated multiple views, brushing and linking, crossfilter, selection algebra,
  data cube, binned aggregation; progressive visual analytics, approximate query,
  optimistic visualization; visual comparison, alluvial; node-link vs matrix, hybrid;
  WebGL, WebGPU, browser GPU; graph visualization system, billion-edge visualization.
  Adjacent communities: cartography (generalization, tile building), databases
  (interactive query, data cubes), scientific visualization (out-of-core LOD of point
  clouds).
- **Inclusion.** Works that (a) carry a technique, a measurement or a design rule for one
  of the issues above, (b) at a scale that could reach 10⁷–10⁹ edges or 10⁷ nodes, or that
  sets a human-factors rule independent of scale; primary sources (paper with tables, or
  code at a commit).
- **Exclusion.** 3D and VR graph views; small-graph aesthetics with no path to scale
  (crossing minimization on ≤ 10³ nodes) unless a rule transfers; GPU-only methods with
  no CPU path (unless for the optional GPU tier); marketing pages as evidence; works with
  no open full text are queued as `missing`, not cited as read.
- **Review scale.** full survey (50+ full reads where the literature exists).
- **Stopping rule.** Two search passes in a row, with different query families and a
  one-hop snowball from the five most relevant works, that add no technique changing a
  decision; then the anti-echo-chamber checks of PROTOCOL.md.
- **Status (round 3, 2026-11-30).** 53 cards: 26 read in full, 11 read from code at a commit, the rest partial, secondary or abstract. Both coordinator citation graphs are triaged below (citegraph/r4-maps-seeds.tsv and citegraph/r4-maps-seeds-layout.tsv, 400 rows each). Not covered: see synthesis § 9 for the frontier.

## Candidates

Decision: `accepted` (carded), `pending`, `rejected: <reason>`, `missing` (in
missing.md). "via" names how it was found.

| Title | Id | Found via | Decision |
|---|---|---|---|
| Graph Cities (BigVis 2021) | abello-2021-graphcities | AREAS seed | accepted |
| Giga Graph Cities (CG&A 2022) | doi:10.1109/MCG.2022.3172650 | AREAS seed | accepted (full text from the owner, round 2) |
| Graph-Cities code | github endlesstory0428/Graph-Cities | AREAS seed | accepted (in abello-2021-graphcities) |
| BGS: Big Graph Surfer (EI 2018) | doi:10.2352/ISSN.2470-1173.2018.01.VDA-378 | AREAS seed | accepted; zhang-2018-bgs read in full (late papers f); thesis M3 still missing |
| Graph mapping (InfoVis journal 2017) | doi:10.1177/1473871616661195 | AREAS seed | accepted: jonker-2017-graphmapping, journal read in full (owner download 2026-11-30); evidence for the child bound (§ 1.2 item 8) |
| Aperture Tiles code | github unchartedsoftware/aperture-tiles | AREAS seed | accepted |
| SNAP-tFDP (VIS 2026) + code | arXiv:2608.01907 | AREAS seed | accepted |
| Bugscope | github LadybugDB/bugscope | AREAS seed | accepted |
| tippecanoe | github felt/tippecanoe | adjacent community (cartography) | accepted |
| Planetiler | github onthegomap/planetiler | adjacent community (cartography) | accepted |
| PMTiles v3 spec and readers | github protomaps/PMTiles | AREAS seed | accepted |
| MapLibre Tile spec 1.0 | github maplibre/maplibre-tile-spec | AREAS seed | pending (Tremmel 2025 read earlier; spec facts for F-items) |
| Mosaic (TVCG 2024) | doi:10.1109/TVCG.2023.3327189 | snowball from Embedding Atlas | accepted |
| Vega-Lite (TVCG 2017) | doi:10.1109/TVCG.2016.2599030 | AREAS seed | accepted |
| imMens (EuroVis 2013) | doi:10.1111/cgf.12129 | backward from Mosaic | accepted |
| Falcon (CHI 2019) | doi:10.1145/3290605.3300924 | backward from Mosaic | accepted |
| Nanocubes (VIS 2013) | doi:10.1109/TVCG.2013.179 | backward from Mosaic | pending |
| Kyrix-S (TVCG 2021) | doi:10.1109/TVCG.2020.3030372 | backward from Mosaic | accepted |
| Kyrix (2019) | arXiv:1905.04638 | backward from Mosaic | pending |
| VegaFusion, M4, DIEL, Khameleon, ForeCache | — | backward from Mosaic | pending |
| Progressive analytics (Fekete–Primet 2016) | arXiv:1607.05162 | AREAS seed | accepted |
| Progressive VA (Stolper 2014) | doi:10.1109/TVCG.2014.2346574 | AREAS seed | accepted; stolper-2014-pva, read in full (owner download, late papers f) |
| How progressive visualizations affect exploratory analysis (Zgraggen 2017) | doi:10.1109/TVCG.2016.2607714 | AREAS seed | accepted (thesis ch. 5 from the owner, round 2) |
| A review and characterization of PVA (Angelini 2018) | doi:10.3390/informatics5030031 | AREAS seed | accepted |
| Trust, but verify (CHI 2017) | doi:10.1145/3025453.3025456 | search "approximate visualization trust" | accepted |
| Interactive dynamics for visual analysis (CACM 2012) | doi:10.1145/2133806.2133821 | AREAS seed family | accepted |
| Generalized selection (Heer 2008) | doi:10.1145/1357054.1357203 | AREAS seed family | accepted |
| Selection: 524,288 ways (Wills 1996) | doi:10.1109/INFVIS.1996.559216 | AREAS seed family | accepted; wills-1996-selection, read in full (owner download, late papers f) |
| CMV state of the art (Roberts 2007) | doi:10.1109/CMV.2007.20 | AREAS seed family | accepted: roberts-2007-cmv, read in full (late papers) |
| Snap-Together (North & Shneiderman 2000) | doi:10.1145/345513.345282 | AREAS seed | pending |
| Polaris (Stolte 2002) | doi:10.1109/2945.981851 | AREAS seed | pending |
| Crossfilter (Square, library) | github crossfilter/crossfilter | AREAS seed | pending (code) |
| Improvise (Weaver 2004) | doi:10.1109/INFVIS.2004.12 | backward from Roberts | pending |
| Guidelines for using multiple views (Wang Baldonado 2000) | doi:10.1145/345513.345271 | backward from Roberts | pending |
| NodeTrix (TVCG 2007) | doi:10.1109/TVCG.2007.70582 | AREAS seed | accepted (full read in round 2) |
| ZAME (PacificVis 2008) | doi:10.1109/PACIFICVIS.2008.4475479 | AREAS seed | accepted earlier (sota-2026-11-26, read in full); card pending |
| Visual analysis of large graphs STAR (von Landesberger 2011) | doi:10.1111/j.1467-8659.2011.01898.x | AREAS seed family | pending |
| Visual comparison (Gleicher 2011) | doi:10.1177/1473871611416549 | AREAS seed family | accepted (preprint from the owner, round 2) |
| Considerations for visualizing comparison (Gleicher 2018) | doi:10.1109/TVCG.2017.2744199 | AREAS seed family | pending |
| Mapping change in large networks (Rosvall 2010) | doi:10.1371/journal.pone.0008694 | alluvial for partitions | accepted |
| Design space of implicit hierarchy visualization (Schulz 2011) | doi:10.1109/TVCG.2010.79 | hierarchy views | pending |
| Understanding barriers to network exploration (AlKadi 2022) | doi:10.1109/TVCG.2022.3209487 | earlier review gap | pending (HAL file returned HTML; Edinburgh repository to try) |
| Evaluating graph layout algorithms (CGF 2024) | doi:10.1111/cgf.15073 | earlier review gap | accepted |
| Graph Tiles (GD 2025 poster) | doi:10.4230/LIPIcs.GD.2025.51 | earlier review gap | accepted (out of scope: gap closed) |
| LargeNetVis (VIS 2022) | doi:10.1109/TVCG.2022.3209477 | earlier review gap | accepted |
| From WebGL to WebGPU: a reality check (IMC 2025) | doi:10.1145/3730567.3764504 | earlier review gap | accepted; sengupta-2025-webgpu, read in full (owner download, late papers f) |
| Embedding Atlas (2025) | arXiv:2505.06386 | earlier review (abstract) | accepted |
| WizMap (Wang et al. 2023) | arXiv:2306.09328 | backward from Embedding Atlas | pending |
| Cosmograph / cosmos.gl | github cosmograph-org/cosmos | AREAS seed | accepted (two cards) |
| Datashader | github holoviz/datashader | AREAS seed | accepted |
| deck.gl | github visgl/deck.gl | AREAS seed | accepted |
| kepler.gl | github keplergl/kepler.gl | AREAS seed | pending (filter/brush model) |
| sigma.js + graphology; Gephi Lite | github jacomyal/sigma.js | AREAS seed | accepted |
| Gephi desktop (filters, appearance, statistics) | github gephi/gephi | AREAS seed | pending (code) |
| Graphia | graphia.app | AREAS seed | accepted (docs) |
| Cytoscape desktop; Cytoscape.js | cytoscape.org | AREAS seed | accepted (Cytoscape.js docs); desktop pending |
| Graphistry / PyGraphistry | github graphistry/pygraphistry | AREAS seed | accepted (docs) |
| Tulip, Pajek, visone, yEd, Graphviz | — | AREAS seed | pending (docs; low priority: small-graph tools) |
| MSAGL.js (code of tile generation) | github microsoft/msagljs | AREAS seed | accepted |
| Blelloch–Fineman–Shun, greedy MIS parallel (SPAA 2012) | doi:10.1145/2312005.2312058 | our label rule (deterministic parallel greedy) | accepted |
| COPC / untwine / Potree converter (out-of-core LOD of points) | — | adjacent community (sci-vis) | pending |
| Been, Daiches, Yap 2006; Been et al. 2010 (active ranges) | doi:10.1109/TVCG.2006.136 ; doi:10.1016/j.comgeo.2009.03.006 | label consistency (earlier review: abstracts) | 2010: accepted, been-2010-activeranges, read in full (late papers; § 1.2 item 9); 2006: accepted, been-2006-dynamiclabeling, read in full (late papers f) |
| Earlier review, downloaded not read: Bikakis framework 2017, Muelder treemap layout 2008, VMap 2023, overview+detail compound graphs 2024 | papers/maps | earlier review | pending |
| Zinsmaier et al., LOD rendering of large graphs (TVCG 2012) | doi:10.1109/TVCG.2012.238 | earlier review (abstract only) | accepted |
| Earlier review, abstract only: Grouse 2007, MapSets 2015, Mondal 2018, graphVizdb 2016, GPU FA2 2017, Wang 2024 stress, Smelser 2024 normalized stress | papers/maps | earlier review | pending (read the ones that carry a rule we use: Zinsmaier LOD, Smelser/Wang stress) |
| Earlier review, not accessible: Gronemann–Jünger 2012, Wang circle packing CHI 2006, OpenOrd 2011, Lhuillier bundling STAR 2017, Cornac 2020 | — | earlier review | pending (re-search with Unpaywall; then missing.md) |
| 3D graph cities, VR graph tools | — | search | rejected: 3D/VR out of scope |

## Round 2 additions (2026-11-30): cells, power diagrams, geometric honesty

Found via the earlier review's downloaded PDFs (papers/maps), the r10-users cards, and
search-log pass 2 queries. Decisions:

| Title | Id | Found via | Decision |
|---|---|---|---|
| Computing Voronoi treemaps (Nocaj–Brandes 2012) | doi:10.1111/j.1467-8659.2012.03078.x | earlier review (downloaded) | accepted |
| Bubble treemaps (Görtler 2018) | doi:10.1109/TVCG.2017.2743959 | earlier review (downloaded) | accepted |
| Neighborhood-preserving Voronoi treemaps (Paetzold 2025) | doi:10.1109/TVCG.2025.3633905 | earlier review (downloaded) | accepted |
| NCP circle packing (Li 2026) | doi:10.26599/cvm.2025.9450499 | earlier review (downloaded) | accepted |
| Multi-scale community visualization (Langevin 2015) | Uncharted PDF | earlier review (downloaded) | accepted |
| Treemap-based graph layout (Muelder–Ma 2008) | doi:10.1109/PACIFICVIS.2008.4475481 | earlier review (downloaded) | accepted |
| GosperMap (Auber 2013) | doi:10.1109/TVCG.2013.91 | earlier review (downloaded) | accepted |
| GMap (Gansner 2010) | doi:10.1109/PACIFICVIS.2010.5429590 | earlier review (downloaded) | accepted |
| Interactive hierarchical data evaluation (Woodburn 2019) | doi:10.1109/VISUAL.2019.8933545 | arXiv title search | accepted |
| Map-like vs treemaps experiment (Pang 2019) | arXiv:1909.09351 | OpenAlex search "Voronoi treemap user study" | accepted |
| Perceptual guidelines for rectangular treemaps (Kong 2010) | doi:10.1109/TVCG.2010.186 | OpenAlex search | accepted |
| Crowdsourcing graphical perception (Heer–Bostock 2010) | doi:10.1145/1753326.1753357 | backward from Kong | accepted (partial: area experiments) |
| Spatialization design: points vs landscapes (Tory 2007) | doi:10.1109/TVCG.2007.70596 | r10 card hograefer-2020-maplike | missing (M13) |
| Dot vs landscape spatializations, memory (Tory 2009) | doi:10.1109/TVCG.2009.127 | r10 card hograefer-2020-maplike | missing (M14) |
| Space efficiency of 2D tree drawings (McGuffin–Robert 2010) | doi:10.1057/ivs.2009.4 | backward from Görtler | missing (M15) |
| Survey on user studies of treemaps (Fiedler 2020) | doi:10.1145/3430036.3430054 | OpenAlex search | missing (M16, ACM) |
| What makes you think this is a map? (Pang 2016) | doi:10.1145/2968220.2968239 | backward from Pang 2019 | missing (M17, low) |
| Stasko et al. 2000; Barlow & Neville 2001 (space-filling hierarchy studies) | doi:10.1006/ijhc.2000.0420 ; doi:10.1109/INFVIS.2001.963290 | backward from Woodburn | pending (older, small; read only if M16 is not obtained) |
| Hogräfer 2020, map-like STAR; Fabrikant 2004/2006; Montello 2003; Saket 2014/2015; Jianu 2014; McNutt 2020; vanham 2009; Nobre 2019 | r10-users cards | r10-users | accepted by r10-users; cited, not duplicated |

## Citation-graph triage (coordinator run: citegraph/r4-maps-seeds.tsv, 27 seeds, 2 hops, 400 rows)

The graph is dominated by the progressive-analytics and database seeds (Fekete, Mosaic,
Falcon, imMens, Stolper, Zgraggen): about 60 % of the rows are approximate query
processing, data cubes and progressive systems. Row numbers refer to the TSV order.
Found via: citegraph (OpenAlex, 2 hops).

**Accepted for reading (next round, in this order):**

| Row | Title | Id | Decision and reason |
|---|---|---|---|
| 264 | Visualizing Group Structures in Graphs: A Survey (Vehlow 2016) | doi:10.1111/cgf.12872 | pending → read: the survey of group/region drawings (containment, Euler, colour); the closest survey to cells vs discs |
| 239 | State of the Art in Empirical User Evaluation of Graph Visualizations (Burch 2020) | doi:10.1109/access.2020.3047616 (OA) | pending → read: a second index of user studies; anti-echo check for § 10 |
| 18 | Improved Visual Saliency of Graph Clusters with Orderable Node-Link Layouts (2024) | doi:10.1109/tvcg.2024.3456167 | pending → read: cluster saliency in node-link, overlaps r10's alnaami-2024 |
| 205 | Investigating Visual Perception of Degree Centrality (2025) | doi:10.1109/tvcg.2025.3567129 | pending → read: node size/position misreading (m5-12) |
| 75 | De-Emphasise, Aggregate, and Hide (2024) | doi:10.1109/tvcg.2024.3397785 (OA) | pending → read: group-level transformations study; fits display-filter semantics (§ 3) |
| 74 | Design and Evaluation of Visual Summaries for Large Networks (2025) | — | pending → read: summary views of large networks |
| 206 | Mosaic Selections (2025) | doi:10.1109/tvcg.2025.3634649 (OA) | pending → read: selection model at scale (§ 3) |
| 9 | Kyrix (CGF 2019) | doi:10.1111/cgf.13708 | pending (already queued) |
| 63 | Nanocubes (VIS 2013) | doi:10.1109/TVCG.2013.179 | pending (already queued) |
| 10 | Hashedcubes (VIS 2016) | doi:10.1109/tvcg.2016.2598624 | pending → read with Nanocubes: memory of pre-aggregates |
| 252 | Declarative rendering model for multiclass density maps (Jo 2018) | (OA) | pending → read: input to X5 (edge-density raster) |
| 250 | Cornac: huge graph visualization with big data infrastructure (2018) | (OA) | pending → read: closes an earlier-review gap (not accessible before) |
| 321 | Matrix Zoom: a visual interface to semi-external graphs (Abello–van Ham 2004/05) | doi:10.1109/INFVIS.2004.46 | pending → read: semi-external graph browsing, the closest old prior art to the budgeted viewer |
| 327 | Multiscale visualization of small world networks (Auber 2003) | (OA) | pending → read: aggregated node-link prior art |
| 328 | Overlaying Graph Links on Treemaps (Fekete 2003) | poster | pending → read if found: links over a containment layout = our selection links |
| 330 | Squarified Treemaps (Bruls 2000) | doi:10.1007/978-3-7091-6783-0_4 | pending (low): background for kong-2010 |
| 377 | Multiscale Visualization: A Structured Literature Analysis (2021) | doi:10.1109/tvcg.2021.3109387 (OA) | pending → read: anti-echo check on semantic zoom |
| 222 | Scalability in Visualization (2022) | doi:10.1109/tvcg.2022.3231230 (OA) | pending → read: definitions for the scale claims |
| 1, 15, 133, 34, 168, 184 | Steering the Craft (2017); ProReveal (2019); Survey on Progressive Visualization (2023); cognitive biases in progressive vis (2021); visual stability in PVA (2017); Trust me, I'm partially right (2012) | various | pending → read the 2023 survey first; the others only if it changes § 5 |
| 369, 367, 228 | DuckDB-wasm; VegaFusion; DIEL | various | pending (already queued from Mosaic) |

**Rejected, by group (with reason):**

- Approximate query processing and sampling engines (rows 3, 4, 30, 37, 41, 43, 44, 58,
  61, 64, 68, 86, 87, 102, 106, 111, 136, 141, 164, 175, 211, 225, 235, 237, 243, 244,
  253, 260, 266, 267, 272, 284, 286, 372, 373, 378, 379, 381, 391): rejected — database
  techniques for tabular aggregates; our pre-aggregates are exact and per region; r6 and
  r12 cover query engines.
- Progressive analytics for non-graph data (rows 6, 13, 14, 26, 32, 33, 35, 36, 42, 51,
  53, 54, 80, 89, 92, 107, 110, 123, 125, 127, 129, 134, 150, 160, 161, 207, 218, 220,
  221, 230, 236, 242, 249, 251, 261, 345, 384, 385, 394): rejected — domain systems; the
  user-level evidence is covered by zgraggen-2017 and the 2023 survey (accepted above).
- Visualization grammars, dashboards, recommendation and NL interfaces (rows 45, 55, 57,
  78, 98, 103, 124, 135, 137, 139, 154, 155, 156, 158, 159, 165, 166, 246, 255, 256,
  304, 306, 322, 347, 355, 363, 366, 370, 371, 380, 382, 392, 202, 203): rejected —
  outside the map and graph scope; r12 covers notebook and widget interfaces.
- Edge bundling (rows 20, 22, 47, 48, 69, 171, 181, 182, 186, 190, 318): rejected for
  0.1 — D25 excludes bundling; Wallinger 2021 (read earlier) shows bundles invent
  structure; keep the 2017 STAR (row 20) as a monitor item.
- Dynamic and multilayer network visualization (rows 19, 21, 79, 140, 180, 231, 281,
  290, 375): rejected here — area r9-dynamic owns time; the time strip (F11) needs only
  per-region buckets.
- Domain applications and tools on small graphs (rows 25, 46, 49, 82, 85, 96, 108, 109,
  112, 113, 119, 142, 144, 162, 169, 177, 185, 187, 192, 193, 195, 196, 210, 212, 213,
  226, 232, 240, 247, 257, 258, 263, 268, 269, 270, 276, 277, 279, 285, 287, 292, 293,
  294, 296, 298, 301, 302, 305, 314, 316, 317, 319, 325, 351, 353, 356, 358, 364, 388,
  389, 390, 396, 397, 400): rejected — ≤ 10⁴ nodes, no rule that transfers, or a
  domain case study.
- Layout algorithms already covered by the earlier review or r2 (rows 29, 50, 95, 116,
  145, 146, 153, 163, 173, 197, 199, 214, 241, 288, 297, 299, 326, 339, 341, 348):
  rejected here — classic or ML layouts; sota-maps.md and m1-18 cover the decision.
- Surveys of general visualization, big-data tooling and position papers (rows 7, 8, 11,
  16, 17, 27, 28, 38, 39, 40, 56, 59, 60, 62, 65, 66, 67, 70, 71, 72, 73, 76, 77, 81,
  83, 84, 88, 90, 91, 93, 94, 97, 99, 100, 101, 104, 105, 114, 115, 117, 118, 120, 121,
  122, 126, 128, 130, 131, 132, 138, 143, 147, 148, 149, 151, 152, 157, 167, 170, 172,
  174, 176, 178, 179, 183, 188, 189, 191, 194, 198, 200, 201, 204, 208, 209, 215, 216,
  217, 219, 223, 224, 227, 229, 233, 234, 238, 245, 248, 254, 259, 262, 265, 271, 273,
  274, 275, 278, 280, 282, 283, 289, 291, 295, 300, 303, 307, 308, 310, 312,
  313, 315, 320, 323, 324, 329, 331, 332, 333, 334, 335, 336, 337, 338, 340, 342, 343,
  344, 346, 349, 350, 352, 354, 357, 359, 360, 361, 362, 365, 368, 374, 376, 383, 386,
  387, 393, 395, 398, 399): rejected or already carded — either already read in this
  area or by r10-users (e.g. rows 2 Nobre 2019, 23 van Ham DOI 2009, 97 Moritz 2017,
  143 Hogräfer 2020, 152 Yoghourdjian 2018, 248 Falcon, 282 Liu–Heer 2014, 295 Brehmer,
  296 GraphTrail, 393 Kyrix-S), or generic surveys and position papers with no technique
  for an open issue. Near-misses looked at again (anti-echo check): rows 24 and 311
  (Grouse/GrouseFlocks, steerable hierarchy exploration) and 309 (visual comparison of
  hierarchies, Holten–van Wijk 2008) — kept as pending low (see the list below); row 223 (BrowVis, large
  graphs in the browser) and 383 (NetV.js) — rejected, rendering libraries without a
  memory model beyond ours.

**Rows already in the queue or carded elsewhere:** 2 (Nobre 2019, carded by r10-users:
cited), 5 (Bikakis hierarchical aggregation framework, already pending from the earlier
review), 12 (Polaris, already pending), 23 (van Ham DOI 2009, carded by r10-users: cited),
31 (Di Bartolomeo 2024, carded here). **Pending, low:** 24 GrouseFlocks and 311 Grouse
(steerable hierarchy exploration; our hierarchy is fixed per map, read only if a "choose
your hierarchy" view is planned), 309 Holten–van Wijk 2008 (visual comparison of
hierarchies; read with the comparison views), 52 Revisiting the design patterns of
composite visualizations (2022, OA; read with the CMV items).

## Citation-graph triage, second run (round 3, 2026-11-30: citegraph/r4-maps-seeds-layout.tsv)

Run by the coordinator on 25 seeds from the layout, hierarchy and selection cards
(citegraph/seeds-layout.txt), 2 hops, 400 rows. Found via: citegraph (OpenAlex, 2 hops).
Row numbers refer to the TSV order. The graph is dominated by treemap layout and
treemap stability papers (Nocaj, Görtler, Muelder, Kong, Woodburn as seeds): about a
third of the rows are rectangular or Voronoi treemap algorithms.

**Read in full this round:**

| Row | Title | Id | Decision and reason |
|---|---|---|---|
| 123 | Mosaic Selections (Heer, Moritz, Pechuk 2025) | doi:10.1109/tvcg.2025.3634649; arXiv 2507.19690 | accepted, read in full (card heer-2025-mosaicselections): the formal selection model behind § 3 |
| 17 | Survey on user studies on the effectiveness of treemaps (Fiedler 2020) | doi:10.1145/3430036.3430054 | accepted, read in full (card fiedler-2020-treemapstudies): closes M16 (open copy on Zenodo, CC BY) |

**Pending, worth a full read next (decision value in brackets):**

| Row | Title | Id | Decision and reason |
|---|---|---|---|
| 129 | Multi-Level Area Balancing of Clustered Graphs (Wu, Nöllenburg, Viola 2020) | doi:10.1109/tvcg.2020.3038154 (CC BY; IEEE file blocks scripts; KAUST hdl 10754/666110) | pending, medium [§ 10 takeaway 3: more node area inside nested regions without changing the style] |
| 34 | Tree Colors: Color Schemes for Tree-Structured Data (Tennekes, de Jonge 2014) | doi:10.1109/tvcg.2014.2346277 | pending, medium [§ 11 colour mitigation and m5-06: hue by top ancestor, lightness by depth] |
| 180 | Browsing Zoomable Treemaps: Structure-Aware Multi-Scale Navigation (Blanch, Lecolinet 2007) | doi:10.1109/tvcg.2007.70540 | pending, medium [viewer navigation in a nested zoomable layout] |
| 218 | The power of interactively linked hierarchy visualizations (2022) | doi:10.1007/s12650-021-00818-3 | pending, medium [the linked icicle row of § 4] |
| 148 | Dynamic Prefetching of Data Tiles (ForeCache, Battle 2016) | doi:10.1145/2882903.2882919 (OA) | pending, medium [tile prefetch in the viewer; Mosaic Selections App. A shows ~10× from adjacent prefetch] |
| 207 | Publish-Time Optimizations for Web-Based Visualizations (2025) | doi:10.1109/vis60296.2025.00051 | pending, medium [static export: what to precompute at publish time] |
| 226 | On visualization techniques comparison for large social networks overview: a user experiment (2020) | doi:10.1016/j.visinf.2020.09.005 | pending, low–medium [user evidence on overviews of large networks] |
| 93 | Drawing Clustered Graphs as Topographic Maps (Gronemann, Jünger 2012) | doi:10.1007/978-3-642-36763-2_38; open preprint gdea.informatik.uni-koeln.de/1283 | pending, low [earlier-review gap now open; the § 10 decision does not hinge on it] |
| 187 | CropCircles (Wang, Parsia 2006) | doi:10.1007/11926078_50 | pending, low [the one circular-treemap user study in fiedler-2020] |
| 21 | Variational circular treemaps (2015) | doi:10.1109/pacificvis.2015.7156360 | pending, low [alternative circle packing for § 10 takeaway 3] |
| 24 | Visualization of large hierarchical data by circle packing (Wang et al. CHI 2006) | doi:10.1145/1124772.1124851 | pending, low [earlier-review gap; ACM: dl.acm.org/doi/pdf/10.1145/1124772.1124851 for the owner if needed] |
| 59 | The Shaping of Information by Visual Metaphors (Ziemkiewicz, Kosara 2008) | doi:10.1109/tvcg.2008.171 | pending, low [caption wording: containment vs level metaphor] |
| 75, 392, 37, 105, 212, 243, 223, 144, 348, 351, 62, 121, 204, 41, 397 | Space-reclaiming icicles; BloomTree; multiple-tree survey; Holten–van Wijk 2008; hybrid graph vis study 2023; multiscale bipartite 2018; topographic attribute maps 2020; graph sampling evaluation 2016; LOD of clustered graph layouts 2007; data abstraction quality 2006; clutter reduction taxonomy 2007; network vs vision science 2025; data-centric tree vis 2026; proportional aggregation 2026; NetworkCanvas 2026 | see TSV | pending, low: each touches one row of § 4 or § 11; read only if that row is reopened |

**Already in the queue, carded here or by r10-users:** 1 (Schulz 2011, pending), 27
(Stasko 2000, pending), 38 (McGuffin–Robert, M15), 39 (links on treemaps, pending), 44
(cluster saliency 2024, pending), 46 (composite patterns, pending), 61 (ZAME), 67
(Squarified, pending low), 70 (Di Bartolomeo, carded), 74 (Hogräfer 2020, r10), 81
(Yoghourdjian 2018, read in the earlier review), 85 (moritz-2017), 87 (Bikakis, pending),
90 (Jianu 2014, r10), 91 (Liu–Heer 2014, cited), 110 (Auber 2003, pending), 124 (DAH,
pending), 130 (Burch 2020, pending), 136 (Kyrix, pending), 140 (Gleicher 2018, pending),
145 (Vehlow 2016, pending; Semantic Scholar: closed), 159 (imMens), 173 (GMap, CG&A
version of gansner-2010), 185 (ASK-GraphView, earlier review), 214 (progressive survey,
pending), 230 (Khameleon, pending), 245 (Jo 2018, pending), 264 (Pang 2016, M17), 265
(Vega-Lite), 266 (Hashedcubes, pending), 269 (zgraggen-2017), 284 and 288 (Saket, r10),
298 (Nanocubes, pending), 311 (Fisher 2012, pending), 399 (visual summaries 2025,
pending), 242 (Okoe 2018; Okoe 2017 read earlier), 393 (tasks for unlabelled graphs,
earlier review download).

**Rejected, by group (with reason):**

- Rectangular, space-filling and Voronoi treemap layout variants (rows 3, 7, 10, 11, 13,
  15, 16, 20, 22, 40, 43, 45, 51, 71, 76, 84, 96, 106, 108, 111, 113, 132, 155, 157, 158,
  165, 169, 189, 195, 196, 197, 199, 251, 303, 313, 317, 347, 357, 366, 370, 371, 375,
  385): rejected — § 10 keeps nested discs; the cells path (m9-15) uses nocaj-2012's hull
  method, and Nmap (row 3) is subsumed by paetzold-2025.
- Stable and time-dependent treemaps, mental map (rows 2, 4, 5, 6, 8, 9, 18, 80, 116,
  127, 139, 143, 250, 267, 97): rejected for 0.1 — a map is built per graph version;
  stability across versions belongs to r9-dynamic. Frontier item if map-to-map
  transitions are planned.
- Edge bundling (rows 19, 100, 142, 176, 182, 219, 277, 301, 315, 316, 320, 338):
  rejected — D25, as in the first graph.
- Dynamic and multilayer networks (rows 32, 47, 58, 128, 153, 154, 161, 170, 174, 178,
  210, 274, 275, 282, 285, 304, 325, 329, 352): rejected here — r9-dynamic owns time.
- Graph layout algorithms (rows 28, 69, 83, 118, 126, 138, 141, 156, 164, 167, 179, 198,
  225, 238, 239, 257, 283, 306, 308, 350, 358, 361, 49, 104): rejected here — sota-maps.md
  and m1-18 cover the layout decision; none is a bounded-memory method we lack.
- Small-tree browsers and focus+context (rows 25, 60, 63, 65, 89, 112, 115, 117, 331,
  342, 355, 380, 381, 383, 384, 386, 248, 260, 374): rejected — distortion and 3D views
  are outside the approved viewer; principles covered by woodburn-2019 and fiedler-2020.
- Group and set drawings on small graphs (rows 53, 54, 99, 252, 263, 314, 319): rejected
  — overlapping sets and group-in-a-box are not our partition hierarchy.
- Database-side indexing and query engines (rows 229, 236, 237, 256, 280, 228): rejected
  as in round 2 (r6/r12), except row 228 kept as an optional anti-echo read (pending low).
- Tree-visualization user studies outside treemaps (rows 109, 171, 172, 186, 344, 353):
  rejected — fiedler-2020 and woodburn-2019 cover the decision; small, old.
- Classics and general references (rows 14, 23, 26, 50, 55, 57, 64, 66, 68, 95, 114, 119,
  200, 201, 202, 220, 221, 295, 312, 318, 327, 332, 341, 362, 368, 369, 373, 376, 377,
  382, 387): rejected — background with no new technique for an open issue (row 119,
  the icicle plot's origin, is cited through woodburn-2019).
- Domain applications, multivariate and software maps, other surveys (all remaining
  rows: 12, 29, 30, 31, 33, 35, 36, 42, 48, 52, 56, 72, 73, 77, 78, 79, 82, 86, 88, 92,
  94, 98, 101, 102, 107, 120, 122, 125, 131, 133, 134, 135, 137, 146, 147, 149, 150, 151,
  152, 160, 162, 163, 166, 168, 175, 177, 181, 183, 184, 188, 190, 191, 192, 193, 194,
  203, 205, 206, 208, 209, 211, 213, 216, 217, 222, 224, 227, 231, 232, 233, 234, 235,
  240, 241, 244, 246, 247, 249, 253, 254, 255, 258, 259, 261, 262, 268, 270, 271, 272,
  273, 276, 278, 279, 281, 286, 287, 289, 290, 291, 292, 293, 294, 296, 297, 299, 300,
  302, 305, 307, 309, 310, 321, 322, 323, 324, 326, 328, 330, 333, 334, 335, 336, 337,
  339, 340, 343, 345, 346, 349, 354, 356, 359, 360, 363, 364, 365, 367, 372, 378, 379,
  388, 389, 390, 391, 394, 395, 396, 398, 400): rejected — a domain case, a small graph,
  a general survey, or a technique already covered (e.g. 281 Reactive Vega via
  satyanarayan-2017; 184 MatrixExplorer and 343 MatLink via henry-2007; 336 "search, show
  context, expand" via the local-view row of § 4; 335 and 340 belong to r3).

| Quasi-planar graphs have a linear number of edges (Agarwal, Aronov, Pach, Pollack, Sharir, GD'95) | doi:10.1007/BFb0021784 | owner download (requested through r10-users' wrong Blythe DOI) | rejected: edge-count bound for drawings with no three pairwise crossing edges; no bearing on the map |
