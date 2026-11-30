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

## Pass 2

Not started. Planned query families: (1) adjacent-community terms (cartographic
generalization, out-of-core point-cloud LOD, database-backed zoomable visualization:
Kyrix, ForeCache); (2) failures and reproductions (layout evaluations that fail to
reproduce, user studies with negative results on bundling and on node-link at scale);
(3) one-hop snowball both ways from the five most relevant works: Mosaic, SNAP-tFDP,
MSAGL.js tiles, ZAME, Graph Cities.
