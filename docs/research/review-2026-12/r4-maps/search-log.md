# r4-maps — search log

One line per query: date | tool | terms or target | filters | hits | kept | why.

## Pass 1 (2026-11-30): seeds, systems from code, formats, first VA sample

Query family: named seeds of AREAS.md and the handoff; direct lookups by DOI; code
repositories.

| Date | Tool | Terms / target | Filters | Hits | Kept | Why |
|---|---|---|---|---|---|---|
| 2026-11-30 | OpenAlex API | search "Giga Graph Cities" | — | rate-limited (HTTP 429-like JSON) | 0 | retried later through citegraph |
| 2026-11-30 | Semantic Scholar API | search "Giga Graph Cities buckets buildings" | — | 429 | 0 | rate-limited |
| 2026-11-30 | arXiv API | all:"graph cities" | — | 0 | 0 | no preprint of the CG&A paper |
| 2026-11-30 | web | graphcities.cs.rutgers.edu, description page | — | 1 site | site facts | no PDF of the 2022 paper |
| 2026-11-30 | PubMed E-utilities | PMID 35511855 | abstract | 1 | abstract | CG&A 2022 abstract |
| 2026-11-30 | PMC idconv; Unpaywall | PMID 35511855; DOI 10.1109/MCG.2022.3172650 | — | not in PMC; is_oa false | 0 | missing.md M1 |
| 2026-11-30 | GitHub | endlesstory0428/Graph-Cities | shallow clone | 1 | code card | decomposition only as binaries |
| 2026-11-30 | GitHub | DanManN/atlas-algorithm (named in wave-decomposition README) | clone | repository not found | 0 | source of the decomposition not public |
| 2026-11-30 | GitHub | unchartedsoftware/aperture-tiles | shallow clone | 1 | code card | Uncharted pipeline in code |
| 2026-11-30 | web | yunhaiwang.net/vis2026/SNAP-tFDP | — | page, code link, supplement | code + supplement | SNAP-tFDP memory model |
| 2026-11-30 | GitHub | Ideas-Laboratory/SNAP-tFDP | shallow clone | 1 | code card | — |
| 2026-11-30 | GitHub | LadybugDB/bugscope | already cloned by another area | 1 | code card | — |
| 2026-11-30 | DOI resolver; IS&T library | 10.2352/ISSN.2470-1173.2018.01.VDA-378 | — | Cloudflare challenge | abstract via thesis page | missing.md M2 |
| 2026-11-30 | Scholars Junction (MSU) | td/2923 | — | landing page (abstract); PDF behind Cloudflare | abstract | missing.md M3 |
| 2026-11-30 | GitHub | felt/tippecanoe, protomaps/PMTiles, onthegomap/planetiler (sparse) | clones | 3 | 3 code cards | bounded tile builders; the container spec |
| 2026-11-30 | GitHub | cosmograph-org/cosmos, holoviz/datashader, jacomyal/sigma.js, visgl/deck.gl (sparse) | clones | 4 | 4 code cards | VA tools: selection, layers, filters |
| 2026-11-30 | web | cosmograph.app, docs-lib | — | pages (script-rendered) | docs card | DuckDB claim, components |
| 2026-11-30 | web | js.cytoscape.org | — | 1 | docs card | set operations |
| 2026-11-30 | web | graphia.app user guide (transforms, visualisations, WebAssembly) | — | 3 pages | docs card | pipeline-as-document |
| 2026-11-30 | web | raw README gephi/gephi-lite, graphistry/pygraphistry, graphia-app/graphia | — | 3 | 2 cards (Gephi Lite merged into sigma card) | — |
| 2026-11-30 | web (author pages) | idl.cs.washington.edu files: Vega-Lite, imMens, Falcon, Trust-but-verify, Generalized selection, Interactive dynamics, Mosaic | — | 7 PDFs | 6 carded, 1 pending | selection and linked views |
| 2026-11-30 | arXiv | 1607.05162 (Fekete–Primet) | — | 1 | card | progressive contract |
| 2026-11-30 | MDPI | informatics 5(3):31 (Angelini 2018) | — | PDF | pending | not yet read |
| 2026-11-30 | guessed author URLs | NodeTrix (HAL), Stolper (perer.org), Zgraggen, Gleicher (wisc), Roberts (Kent) | — | all returned HTML | 0 | replaced by Unpaywall below |
| 2026-11-30 | LIPIcs (Dagstuhl) | 10.4230/LIPIcs.GD.2025.51 | — | PDF | card | earlier-review gap: out of scope |
| 2026-11-30 | Unpaywall API | DOIs: NodeTrix, Stolper 2014, Zgraggen 2017, Gleicher 2011, Roberts 2007, Wills 1996, AlKadi 2022, Di Bartolomeo 2024, LargeNetVis 2022, Sengupta 2025 | — | 7 OA, 3 closed | 4 PDFs fetched (NodeTrix arXiv, Roberts, Di Bartolomeo OSF, LargeNetVis arXiv); 2 HAL links returned HTML | earlier-review gaps and CMV/PVA seeds |
| 2026-11-30 | Crossref API (transform to BibTeX) | 14 DOIs of the cards | — | 14 | references.bib | bibliographic records |
| 2026-11-30 | DataCite | 10.4230/LIPIcs.GD.2025.51 | — | 1 | references.bib | — |
| 2026-11-30 | arXiv API | id_list 2608.01907, 1607.05162, 2505.06386, 2306.09328 | — | 4 | records | — |
| 2026-11-30 | Crossref API | 14 queued DOIs (Nanocubes, Snap-Together, Polaris, Improvise, Wang Baldonado, Gleicher 2018, Rosvall 2010, Schulz 2011, Heer 2008, Blelloch 2012, Been 2006, ZAME, von Landesberger, Angelini) | — | 14 resolved | queue rows | check of the queue's ids |
| 2026-11-30 | citegraph.py (OpenAlex) | 27 seeds (citegraph/seeds.txt), 2 hops, keywords graph, layout, tile, zoom, hierarchy, progressive, linked, selection, brushing, coordinated, billion, scalable, community, map, network, interactive, multiscale | — | stopped after 34 min (PID killed by us) with no output: the shared keyless OpenAlex budget was spent (42 failed requests); no candidates.tsv | — | **pending**: the coordinator runs the graph passes once a key is in place (brief, 2026-11-30 third addition) |

## Checks run on code (not literature queries)

| Date | What | Result |
|---|---|---|
| 2026-11-30 | Hilbert prefix property of PMTiles tile ids (`zxy_to_tileid`, PMTiles Python reference) | 20,000 random cases, 0 mismatches |
| 2026-11-30 | Compressed size of a PMTiles root of leaf entries (`serialize_directory`) | ≈ 6.0 B per entry for 1,000–3,000 entries |
| 2026-11-30 | `.egmap` readers on unknown element codes | Rust `parse_table` and `tools/egmap.py` line 355 both refuse |

## Round 2 (2026-11-30): citation graph and the cells-vs-discs question

Query family: adjacent-community and user-study terms (treemap perception, map-like
visualization, Voronoi treemaps, circle packing), plus the coordinator's citation graph.

| Date | Tool | Terms / target | Filters | Hits | Kept | Why |
|---|---|---|---|---|---|---|
| 2026-11-30 | citegraph.py (OpenAlex, run by the coordinator) | 27 seeds (citegraph/seeds.txt), 2 hops | — | 400 rows (citegraph/r4-maps-seeds.tsv) | 27 rows to read, rest triaged in queue.md | required citation-graph pass; skewed to progressive/DB seeds |
| 2026-11-30 | found.tsv (owner downloads) | DOIs of M1, M5, M7, M8 | — | 4 PDFs | 4 full reads | closes missing items |
| 2026-11-30 | /home/tux/graphlab/papers/owner-downloads | directory listing, start and end of round | — | LINKS.html, LINKS.txt only | 0 | nothing for r4 yet |
| 2026-11-30 | papers/maps (earlier review) | Nocaj 2012, Görtler 2018, Paetzold 2025, NCP 2026, GMap 2010, Muelder 2008, GosperMap 2013, Langevin 2015 | downloaded, not read in full before | 8 | 8 full reads | cells vs discs (pending item) |
| 2026-11-30 | OpenAlex search (keyed) | "spatialization design comparing points and landscapes" | — | 6 | Tory 2007 record (no OA) | user evidence on filled regions vs points |
| 2026-11-30 | OpenAlex search | "comparing dot and landscape spatializations visual memory" | — | 6 | Tory 2009 record (no OA) | same |
| 2026-11-30 | OpenAlex search | "perceptual guidelines for creating rectangular treemaps" | — | 6 | Kong 2010 (author PDF) | area perception |
| 2026-11-30 | OpenAlex search | "quantifying the space-efficiency of 2D graphical representations of trees" | — | 6 | McGuffin–Robert 2010 record (no OA) | space efficiency of nested circles |
| 2026-11-30 | OpenAlex search | "circle packing treemap user study hierarchy comparison accuracy" | — | 6 | Fiedler 2020 survey (ACM) | find user studies of circle packing |
| 2026-11-30 | OpenAlex search | "Voronoi treemap user study evaluation perception" | — | 6 | Pang 2019 (arXiv) | find user studies of non-rectangular containment |
| 2026-11-30 | arXiv API | ti:"hierarchical quantitative data"; all:"circle packing" AND hierarchical | — | 1; 2 | Woodburn 2019 | containment vs adjacency study |
| 2026-11-30 | Unpaywall | 10.1109/TVCG.2007.70596, 10.1057/ivs.2009.4, 10.1109/TVCG.2009.127 | — | 3, all is_oa false | 0 | missing.md M13–M15 |
| 2026-11-30 | author pages | idl.cs.washington.edu (Kong 2010, Heer–Bostock 2010); UBC imager and ~tmm (Tory 2007, two guessed URLs); michaelmcguffin.com (guessed URL) | — | 2 PDFs; 3 HTML | 2 | — |
| 2026-11-30 | Crossref API | 10 DOIs of the new cards; 10.1145/3430036.3430054; bibliographic search for Langevin 2015 | — | 11; no match | references.bib | bibliographic records |

Failure and negative-result query (anti-echo): the "user study" searches above looked
for evidence *against* each design; the negative results found are recorded in the cards
(treemap slower than icicle, map-like slower than treemaps, irregular regions harder to
compare, compaction pulls outliers in, neighbourhood preservation collapsing with depth).

## Pass 2 (remaining)

Planned query families still not run: (1) adjacent-community terms (cartographic
generalization, out-of-core point-cloud LOD, database-backed zoomable visualization:
Kyrix, ForeCache); (2) failures and reproductions (layout evaluations that fail to
reproduce, user studies with negative results on bundling and on node-link at scale);
(3) one-hop snowball both ways from the five most relevant works: Mosaic, SNAP-tFDP,
MSAGL.js tiles, ZAME, Graph Cities.

## Round 3 (2026-11-30): second citation graph, full reads of the decision cards

| Date | Tool | Terms / target | Filters | Hits | Kept | Why |
|---|---|---|---|---|---|---|
| 2026-11-30 | citegraph.py (OpenAlex, run by the coordinator) | 25 seeds from the layout, hierarchy and selection cards (citegraph/seeds-layout.txt), 2 hops | — | 400 rows (citegraph/r4-maps-seeds-layout.tsv) | 2 read in full, 27 pending, rest triaged in queue.md | the second graph asked for in round 2 (skew of the first graph to progressive/DB seeds) |
| 2026-11-30 | /home/tux/graphlab/papers/owner-downloads | listing at start and end of round | — | LINKS.html, LINKS.txt only | 0 | Been 2006/2010 (M11, M12) not supplied |
| 2026-11-30 | found.tsv | DOIs of M11, M12 | — | both "missing" | 0 | — |
| 2026-11-30 | arXiv API | ti:"active ranges"; ti:"dynamic map labeling"; ti:"consistent dynamic map labeling"; ti:"consistent labeling"; ti:"area balancing"; ti:"effectiveness of treemaps"; ti:"clustered graphs as topographic" | — | 0 originals; 2 open restatements (1104.5634, 1309.3963) | 0 read | M11/M12 substitutes, recorded in missing.md |
| 2026-11-30 | Semantic Scholar API (6 requests, ≥ 1.5 s apart) | DOIs of M11, M12, M16, row 129, row 93, Vehlow 2016 | openAccessPdf | M16 CC BY (ACM), row 129 CC BY (IEEE), row 93 bronze; M11 and Vehlow closed; M12 not found | — | legal open copies |
| 2026-11-30 | OpenAlex works API (keyed, 5 requests) | locations of M16, row 129, M12, M11, row 93 | — | Zenodo record for M16; Cologne preprints for row 93; KAUST handle for row 129 | M16 PDF (Zenodo) | closes M16 |
| 2026-11-30 | arXiv | 2507.19690 (Mosaic Selections) | — | 1 PDF | 1 full read | selection model |
| 2026-11-30 | local PDFs | blelloch-2012, tao-2021-kyrixs, heer-2024-mosaic, satyanarayan-2017-vegalite, heer-2008-generalizedselection | — | 5 | 5 upgraded from partial to full | decision cards behind § 1.2 item 3 and § 3 |

Negative result recorded: no user study comparing nested circles with Voronoi or other
polygonal cells exists in the 69 studies indexed by fiedler-2020 (to 2018). Kyrix-S's
border fix-up turned out not to preserve a global greedy order (card tao-2021-kyrixs).

## Late papers (2026-11-30, branch `research/late-papers-b`)

| Date | Tool | Target | Hits | Kept | Why |
|---|---|---|---|---|---|
| 2026-11-30 | /home/tux/graphlab/papers/owner-downloads | Jonker et al. 2017 (M4), Been et al. 2010 (M12), Roberts 2007 (M9), "Quasi-planar graphs" | 4 PDFs | 3 read in full (copied to /home/tux/graphlab/papers/r4-maps/; Roberts identical to the round-1 copy); quasi-planar rejected (wrong-DOI request) | closes M4, M12; completes the CMV read |
