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
- **Status (checkpoint 1).** 36 cards; pass 1 not complete. **Citation-graph pass: pending** (OpenAlex budget spent on 2026-11-30; seeds in citegraph/seeds.txt, 2 hops, keywords in search-log.md; the coordinator runs it once a key is in place).

## Candidates

Decision: `accepted` (carded), `pending`, `rejected: <reason>`, `missing` (in
missing.md). "via" names how it was found.

| Title | Id | Found via | Decision |
|---|---|---|---|
| Graph Cities (BigVis 2021) | abello-2021-graphcities | AREAS seed | accepted |
| Giga Graph Cities (CG&A 2022) | doi:10.1109/MCG.2022.3172650 | AREAS seed | missing (M1) |
| Graph-Cities code | github endlesstory0428/Graph-Cities | AREAS seed | accepted (in abello-2021-graphcities) |
| BGS: Big Graph Surfer (EI 2018) | doi:10.2352/ISSN.2470-1173.2018.01.VDA-378 | AREAS seed | accepted (abstract card); full text missing (M2, M3) |
| Graph mapping (InfoVis journal 2017) | doi:10.1177/1473871616661195 | AREAS seed | missing (M4); code carded as jonker-2017-graphmapping |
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
| Progressive VA (Stolper 2014) | doi:10.1109/TVCG.2014.2346574 | AREAS seed | missing (M6; Unpaywall is_oa false) |
| How progressive visualizations affect exploratory analysis (Zgraggen 2017) | doi:10.1109/TVCG.2016.2607714 | AREAS seed | pending (HAL hal-01377896 returned HTML to curl; retry) |
| A review and characterization of PVA (Angelini 2018) | doi:10.3390/informatics5030031 | AREAS seed | accepted |
| Trust, but verify (CHI 2017) | doi:10.1145/3025453.3025456 | search "approximate visualization trust" | accepted |
| Interactive dynamics for visual analysis (CACM 2012) | doi:10.1145/2133806.2133821 | AREAS seed family | accepted |
| Generalized selection (Heer 2008) | doi:10.1145/1357054.1357203 | AREAS seed family | accepted |
| Selection: 524,288 ways (Wills 1996) | doi:10.1109/INFVIS.1996.559216 | AREAS seed family | missing (M10) |
| CMV state of the art (Roberts 2007) | doi:10.1109/CMV.2007.20 | AREAS seed family | accepted |
| Snap-Together (North & Shneiderman 2000) | doi:10.1145/345513.345282 | AREAS seed | pending |
| Polaris (Stolte 2002) | doi:10.1109/2945.981851 | AREAS seed | pending |
| Crossfilter (Square, library) | github crossfilter/crossfilter | AREAS seed | pending (code) |
| Improvise (Weaver 2004) | doi:10.1109/INFVIS.2004.12 | backward from Roberts | pending |
| Guidelines for using multiple views (Wang Baldonado 2000) | doi:10.1145/345513.345271 | backward from Roberts | pending |
| NodeTrix (TVCG 2007) | doi:10.1109/TVCG.2007.70582 | AREAS seed | accepted |
| ZAME (PacificVis 2008) | doi:10.1109/PACIFICVIS.2008.4475479 | AREAS seed | accepted earlier (sota-2026-11-26, read in full); card pending |
| Visual analysis of large graphs STAR (von Landesberger 2011) | doi:10.1111/j.1467-8659.2011.01898.x | AREAS seed family | pending |
| Visual comparison (Gleicher 2011) | doi:10.1177/1473871611416549 | AREAS seed family | missing (M8; Unpaywall is_oa false) |
| Considerations for visualizing comparison (Gleicher 2018) | doi:10.1109/TVCG.2017.2744199 | AREAS seed family | pending |
| Mapping change in large networks (Rosvall 2010) | doi:10.1371/journal.pone.0008694 | alluvial for partitions | pending (open, PLoS ONE) |
| Design space of implicit hierarchy visualization (Schulz 2011) | doi:10.1109/TVCG.2010.79 | hierarchy views | pending |
| Understanding barriers to network exploration (AlKadi 2022) | doi:10.1109/TVCG.2022.3209487 | earlier review gap | pending (HAL file returned HTML; Edinburgh repository to try) |
| Evaluating graph layout algorithms (CGF 2024) | doi:10.1111/cgf.15073 | earlier review gap | accepted |
| Graph Tiles (GD 2025 poster) | doi:10.4230/LIPIcs.GD.2025.51 | earlier review gap | accepted (out of scope: gap closed) |
| LargeNetVis (VIS 2022) | doi:10.1109/TVCG.2022.3209477 | earlier review gap | accepted |
| From WebGL to WebGPU: a reality check (IMC 2025) | doi:10.1145/3730567.3764504 | earlier review gap | pending (ACM; dl.acm.org/doi/pdf/10.1145/3730567.3764504 for the owner if scripts are blocked) |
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
| Been, Daiches, Yap 2006; Been et al. 2010 (active ranges) | doi:10.1109/TVCG.2006.136 ; doi:10.1016/j.comgeo.2009.03.006 | label consistency (earlier review: abstracts) | missing (M11, M12): spec § 3.4 rests on them |
| Earlier review, downloaded not read: Bikakis framework 2017, Muelder treemap layout 2008, VMap 2023, overview+detail compound graphs 2024 | papers/maps | earlier review | pending |
| Zinsmaier et al., LOD rendering of large graphs (TVCG 2012) | doi:10.1109/TVCG.2012.238 | earlier review (abstract only) | accepted |
| Earlier review, abstract only: Grouse 2007, MapSets 2015, Mondal 2018, graphVizdb 2016, GPU FA2 2017, Wang 2024 stress, Smelser 2024 normalized stress | papers/maps | earlier review | pending (read the ones that carry a rule we use: Zinsmaier LOD, Smelser/Wang stress) |
| Earlier review, not accessible: Gronemann–Jünger 2012, Wang circle packing CHI 2006, OpenOrd 2011, Lhuillier bundling STAR 2017, Cornac 2020 | — | earlier review | pending (re-search with Unpaywall; then missing.md) |
| 3D graph cities, VR graph tools | — | search | rejected: 3D/VR out of scope |
