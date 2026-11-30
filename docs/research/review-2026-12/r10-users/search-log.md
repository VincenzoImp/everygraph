# r10-users: search log

Every query of pass 1, by cluster. OpenAlex's shared keyless budget ran out early on
2026-11-30; most searches then used Crossref, the arXiv API and, logged as a fallback, web
search. The OpenAlex citation-graph pass is pending (see the first table).

## Cluster `main`

| Date | Tool | Terms / input | Filters | Hits | Kept | Why |
|---|---|---|---|---|---|---|
| 2026-11-30 | citegraph.py (OpenAlex) | 28 seeds in `citegraph/seeds.txt`, `--hops 2`, keywords list in the file header | top 600 | — | — | **Not completed.** OpenAlex returned HTTP 429 ("Insufficient budget") after about 500 cached responses; the shared keyless budget of this IP was spent. Two runs were stopped by PID. The citation-graph pass is **pending** until the coordinator runs it with a key. |
| 2026-11-30 | OpenAlex search | "LLM agents usability testing compared with human participants" | from 2024 | — | — | Failed: budget spent. |
| 2026-11-30 | arXiv API | `abs:usability AND abs:agent AND abs:simulat AND abs:LLM` | — | 0 | 0 | Query too narrow. |
| 2026-11-30 | arXiv API | `abs:"heuristic evaluation" AND abs:"language model"` | — | 15 | 2 | Kept 2506.16345 (GPT-4o vs experts, carded as guerino-2025-gpt4oheuristic) and 2504.09407 (UXAgent system paper, read with lu-2025-uxagent). Rest off topic (layout generation, tree search). |
| 2026-11-30 | arXiv API | `ti:usability AND abs:"human participants" AND abs:LLM` | — | 0 | 0 | — |
| 2026-11-30 | arXiv API | `abs:"simulated users" AND abs:usability AND abs:"real users"` | — | 0 | 0 | — |
| 2026-11-30 | arXiv API | `abs:"screen reader" AND abs:"LLM agent"` | — | 2 | 0 | 2608.24898 (MCP accessibility tree for screen-reader agents) noted as a lead; not read in pass 1. |
| 2026-11-30 | Unpaywall | DOIs of the exploration-tool cluster (8) | — | 1 | 1 | Only Pavlopoulos 2017 has an open copy (PMC). |
| 2026-11-30 | Web search | "GraphTrail analyzing large multivariate heterogeneous networks exploration history pdf" | — | 10 | 1 | Microsoft Research copy of GraphTrail. |
| 2026-11-30 | Crossref, arXiv API | record lookups for every card of the area agent | — | — | — | OpenAlex records used where fetched before the budget ran out; Crossref or arXiv otherwise. |

## Cluster `tasks`

API status: OpenAlex DOI lookups for 9 works succeeded early in the session (Lee, Amar,
Brehmer, Pretorius, AlKadi, Kandel, Alspaugh, Bounegru, Sahu VLDBJ). After that, every
OpenAlex call returned "Rate limit exceeded" (free daily budget for this IP used up, resets
00:00 UTC). Semantic Scholar answered 6 lookups, then returned 429 to every search, even
with waits of 6–20 s. Keyword searches therefore ran on Crossref and, as a fallback, on the
web-search tool. The fallback is logged as such.

| # | Tool | Date | Terms | Filters | Hits | Kept | Why |
|---|---|---|---|---|---|---|---|
| 1 | OpenAlex `/works?search=` | 2026-11-30 | network analysts interview study visualization | from_publication_date 2018-01-01 | error (rate limit) | — | API unavailable |
| 2 | Semantic Scholar `/paper/search` | 2026-11-30 | network analysts interview study visualization (and two variants below) | year 2018–2026 | error 429 (three tries) | — | API unavailable |
| 3 | Crossref `query.bibliographic` | 2026-11-30 | network analysts interview study visualization | from-pub-date 2018-01-01, rows 20 | 4,575,843 total; top 20 read | 0 | top 20 are off topic (finance, statisticians, ChatGPT co-word maps); one candidate seen, "Visualization according to statisticians" (10.1109/tvcg.2023.3326521), not graph-specific |
| 4 | Crossref `query.bibliographic` | 2026-11-30 | graph analysts workflow practice interview study | as 3 | request failed (empty response) | — | — |
| 5 | Crossref `query.bibliographic` | 2026-11-30 | knowledge graph practitioners interview | as 3 | 724,576 total; top 20 read | 0 | noise (nursing interviews, KG systems); no practitioner study |
| 6 | OpenAlex `/works?search=` ×3 | 2026-11-30 | network visualization analysts interview study; graph analysts workflow practice study; knowledge graph practitioners interview | from 2018 | error (rate limit) | — | — |
| 7 | Semantic Scholar `/paper/search` ×3 | 2026-11-30 | same three as 6 | year 2018–2026 | error 429 | — | — |
| 8 | Web search (fallback) | 2026-11-30 | interview study network analysts visualization practices TVCG practitioners graph exploration (2020–2025) | none | 10 | 1 | NetworkNarratives (CHI 2023; 5 network-analyst interviews + 8 experts + 14 novices) → li-2023-networknarratives. Also seen: Li 2023 KG (on the list), AlKadi (on the list), Ruddle 2023 data profiling (53 analysts, not graph-specific: not kept) |
| 9 | Web search (fallback) | 2026-11-30 | "interview study" "graph database" OR "network data" practitioners challenges visualization arXiv 2021–2024 | none | 9 | 1 | GraphPolaris (arXiv 2607.12845, formative survey N=18 built on Li 2023) → behrisch-2026-graphpolaris. Seen: Coimbra et al. 2021 graph processing landscape (lead only) |
| 10 | arXiv export API `id_list` | 2026-11-30 | 2303.06456, 2607.12845, 2408.01272, 1911.11624, 1403.7421, 1709.03188, 1801.01322, 2304.01311 | — | 8 records | — | metadata check of candidates and listed arXiv works |
| 11 | Crossref `/works/10.1145/3544548.3581452` | 2026-11-30 | DOI lookup | — | 1 | — | record for NetworkNarratives |
| 12 | Crossref `query.bibliographic` | 2026-11-30 | sensemaking process leverage points analyst technology cognitive task analysis Pirolli | rows 3 | 3 | 0 | no record for Pirolli and Card 2005 (no DOI); card has no API record |

Additions carded: li-2023-networknarratives (partial), behrisch-2026-graphpolaris
(partial). A third candidate, Shu et al. 2024 (arXiv 2408.01272), was downloaded and put in
leads, not carded. The searches are weak because the scholarly APIs were down; a rerun of
searches 1, 2 and 6 after the OpenAlex reset is advisable.

## Cluster `misreading`

## Service status
- OpenAlex: worked for the first batch of DOI lookups (13 records saved in
  `meta/misreading/oa_*.json`), then returned "Rate limit exceeded … $0 remaining" for every
  call (shared IP budget). No OpenAlex keyword search was possible.
- Semantic Scholar: DOI lookups worked twice (8 records), then HTTP 429 on every search; the
  retry script `tools/s2search-misreading.sh` (6 tries × 20 s per query) failed on all queries
  it reached (`meta/misreading/s2-search.txt`).
- Crossref: DOI lookups worked (17 records, `meta/misreading/cr_*.json`); its keyword search
  returned noise or empty bodies.
- Fallback for discovery: the WebSearch tool (general web). Every candidate found there was then
  checked against Crossref.

## Identifier lookups (brief list)
| Work | Query | Result |
|---|---|---|
| Blythe 1995/96 | OpenAlex doi:10.1007/BFb0021784 | wrong work (Agarwal et al., quasi-planar graphs) |
| Blythe 1995/96 | Crossref query.bibliographic "effect of graph layout on inference from social network data Blythe" | 10.1007/bfb0021789 (correct) |
| Saket 2015 | OpenAlex doi:10.1111/cgf.12631 | wrong work (Scheepens et al., rationale visualization) |
| Saket 2015 | Crossref "map-based visualizations increase recall accuracy of data Saket" | 10.1111/cgf.12656 (correct) |
| Jianu 2014 | Crossref "how to display group information on node-link diagrams evaluation Jianu" | 10.1109/tvcg.2014.2315995 |
| Soni 2018 | OpenAlex doi:10.1111/cgf.13410 | W2857341988; authors Soni, Lu, Hansen, Purchase, Kobourov, Maciejewski (not Jianu) |
| Mayr 2019 | OpenAlex / S2 | third author is Saminu Salisu, not Salisbury |
| Elhamdadi 2022 | arXiv 2209.14276 | used directly |
| others | OpenAlex doi:… | matched the brief |

## Keyword searches
| # | Engine | Query | Hits looked at | Kept |
|---|---|---|---|---|
| 1 | Semantic Scholar (2016–2026) | spatialization distance similarity user study | none (429) | — |
| 2 | Semantic Scholar (2016–2026) | node-link diagram layout perception centrality user study | none (429) | — |
| 3 | Semantic Scholar (2016–2026) | network visualization layout misleading users clusters empirical | none (429) | — |
| 4 | Crossref (from 2016) | node-link diagram layout perception centrality cluster judgment experiment | 15, mostly link prediction | lead: "Perception of node-link diagrams: the effect of layout on the perception of graph properties" (Diagrams 2022, 10.1007/978-3-031-15146-0_32) |
| 5 | Crossref (from 2016) | spatialization distance similarity metaphor user study cognitive; network visualization layout bias misinterpretation communities | empty bodies | — |
| 6 | WebSearch | user study perception of clusters communities in node-link diagram layouts crowdsourced (2019–2025) | 9 | **alnaami-2024-saliency** (card); leads: visual summaries 10.1145/3769872.3769895; homophily GD 2015; Okoe 2019 |
| 7 | WebSearch (cartography / cognitive geography; null results) | Science map metaphors comparison network versus hexmap-based visualizations user study | 9 | **borner-2018-metaphors** (card; null result) |
| 8 | WebSearch (trust) | Xiong "Examining the components of trust in map-based visualizations" TrustVis 2019 | 10 | **pandey-2023-trust** (card); leads: Xiong 2019, Vistrust 2024, Prestby 2023 "Trust in maps" (CaGIS) |
| 9 | WebSearch (finding copies) | Venturini/Jacomy/Jensen pdf; Fabrikant/Montello/Mark pdf; Saket recall pdf; Purchase 1997 pdf; Blythe pdf; Hogräfer pdf | — | located author/repository copies; found fabrikant-2004-network via the author's /pubs/ directory |

## Citation chasing
- fabrikant-2006-regions → ref. 3 → **fabrikant-2004-network** (read, carded).
- fabrikant-2006-regions → Fabrikant & Montello 2008 IJGIS (instructions): author PDF is
  password-protected → missing file.
- hograefer-2020-maplike → Tory et al. 2007, 2009 (points vs landscapes; recall) → leads.

## Cluster `privacy`

API notes: OpenAlex answered single-work lookups for the first 8 DOIs, then returned
"Rate limit exceeded" (shared daily budget used up); no OpenAlex keyword search ran. Semantic
Scholar returned HTTP 429 on every search (and on some lookups). Searches therefore ran on
Crossref (`/works?query.bibliographic=`) and the arXiv export API; web search was used only to
find legal author copies.

| # | Where | Query | Results scanned | Kept |
|---|---|---|---|---|
| 1 | OpenAlex `/works/doi:` | 10.1145/1242572.1242598, 10.14778/1453856.1453873, 10.1145/1376616.1376629, 10.1109/COMST.2016.2633620, 10.1145/773153.773173, 10.1145/3287287, 10.1145/3219819.3226070, 10.1111/cgf.14032 | 8 records | all (records for cards) |
| 2 | OpenAlex `/works?search=` | "privacy-preserving data visualization reflections state of the art"; "GraphProtector"; "Visualizing privacy-utility trade-offs ..." | failed: rate limit | — |
| 3 | Semantic Scholar `/paper/DOI:` | Backstrom, Liu–Terzi, Ji, Dinur–Nissim, Garfinkel, arXiv:2201.05964, cgf.14032 | 7 (one 429) | openAccessPdf empty for all but arXiv |
| 4 | Crossref `/works?query.bibliographic=` | "GraphProtector visual interface privacy preserving graph" | 2 | 10.1109/tvcg.2018.2865021 |
| 5 | Crossref `/works/<doi>` | Kuo, Mundra, Garfinkel CACM, Abowd KDD, GraphProtector, STAR, Hundepool 2012 book, Clarkson 2010 chapter, Nguyen WPES, Boninsegna, Nilizadeh | 11 | records for cards |
| 6 | DataCite `/dois/` | 10.48786/edbt.2024.86 | 1 | Brito record |
| 7 | Crossref search | "graph summarization privacy attack" | 12 | 0 (all off topic: audit logs, GNN attacks) |
| 8 | Crossref search | "community structure release privacy attack social network" | 12 | 0 (Wondracek 2010 noted, not about summaries) |
| 9 | Crossref search | "differencing attack hierarchical tables geographic" | 12 | 0 (noise) |
| 10 | Crossref search | "differentially private hierarchical graph release community structure" | 12 | Boninsegna & Silvestri, PETS 2025 (carded); Seif et al. CISS 2023 (lead) |
| 11 | Semantic Scholar search | "graph summarization privacy attack", "privacy community structure release attack", "differencing attack hierarchical tables geographic", "differentially private hierarchical graph release community", "graph summarization privacy", "community-enhanced de-anonymization" | failed: 429 every time | — |
| 12 | arXiv API | all:graph AND all:summarization AND all:privacy | 15 | 0 (off topic) |
| 13 | arXiv API | all:differentially AND private AND hierarchical AND graph AND release (2022–2026 DP release with hierarchy) | 3 | Eliáš et al. 2611.06670 (lead), Imola et al. 2609.10877 (lead) |
| 14 | arXiv API | all:community AND all:de-anonymization | 15 | Fu et al. 1703.09028 (lead) |
| 15 | arXiv API | all:reconstruction AND attack AND aggregate AND graph | 8 | 0 |
| 16 | Web search (copies only) | Liu–Terzi pdf; Dinur–Nissim pdf; Garfinkel ACM Queue; Ji survey pdf; STAR pdf; GraphProtector pdf; Hundepool handbook pdf; Nilizadeh pdf | — | author/institutional copies found for all except the original Liu–Terzi SIGMOD paper |

Strong additions carded: boninsegna-2025-topdown (hierarchical pair counts under DP),
nilizadeh-2014-community (attack that maps a weighted community graph, i.e. a summary, to outside
data). Chen et al. 2019 (arXiv 1911.09534, periodic releases) fetched and logged as a lead, not carded.

## Cluster `nonvisual`

OpenAlex was unavailable for most of the work: the free daily budget for this IP was used up
("Rate limit exceeded", reset at 00:00 UTC). Seven record lookups by DOI succeeded before that
(Zong, Lundgard, Thompson, Srinivasan, Chundury, Sharif 2021, Sharif 2022). Semantic Scholar
returned 429 on the first calls. Searches below use Crossref (`/works?query.bibliographic=...
&filter=from-pub-date:2015-01-01`), the arXiv export API, Unpaywall and web search.

## Records and copies of the given list
| Query / lookup | Service | Result |
|---|---|---|
| doi 10.1111/cgf.14519, 10.1109/TVCG.2021.3114770, 10.1145/3544548.3581186, 10.1145/3597638.3608405, 10.1109/TVCG.2021.3114829, 10.1145/3441852.3471202, 10.1145/3491102.3517431 | OpenAlex works/doi | records W4280523692, W3202687543, W4366549553, W4387793649, W3202733979, W3205973265, W4225166214 |
| id_list 2311.04502, 2308.08475 | arXiv export API | TADA = 10.1145/3613904.3642222 (CHI'24); Data Navigator = 10.1109/TVCG.2023.3327393 (VIS 2023, TVCG) |
| the 9 DOIs | Crossref works/doi | all confirmed (titles, venues, pages) |
| "Understanding Screen-Reader Users' Experiences with Online Data Visualizations" pdf wobbrock | web search | faculty.washington.edu/wobbrock/pubs/assets-21.01.pdf |
| "Chart Reader" ... pdf microsoft | web search | cutrell.org/papers/Thompson-CHI2023-ChartReader.pdf |
| VoxLens | Wobbrock pubs index | chi-22.04.pdf (chi-22.01 is Ga11y, discarded) |
| Azimuth pdf | web search; Tableau page 403; dl.acm.org pdf = HTML (bot wall, not retried) | arjun010.github.io/assets/papers/azimuth-assets23.pdf |
| "Towards Understanding Sensory Substitution..." pdf | web search x2, Unpaywall (none), Europe PMC (subscription), pure.au.dk (no file), ca3.dk, Patnaik site | no legal copy |

## Topic searches (Crossref, 2015-)
| Query | Useful hits |
|---|---|
| screen reader network diagram blind | none on networks (artboards CHI'21 10.1145/3411764.3445242, off topic) |
| blind users graph exploration audio node-link | none on networks; tabular exploration DIS'24 10.1145/3643834.3661609 (lead) |
| accessible tree navigation screen reader hierarchy | Chart Reader, Azimuth, Zong (already listed); AccessViz'24 screen reader + sonification 10.1109/accessviz64636.2024.00009 (lead) |
| audio-tactile interactive map visually impaired | Brock et al. SIGACCESS 2015 10.1145/2850440.2850441; Visually augmented audio-tactile graphics TACCESS 2018 10.1145/3186894 |
| accessible node-link diagram screen reader | TADA (already listed) |
| sonification network graph blind | nothing on networks of size |
| tactile presentation of network data text matrix or diagram | Yang et al. CHI'20 10.1145/3313831.3376367 -> carded |
| accessible interactive maps for visually impaired users review | Ducasse, Brock, Jouffrais 2018 10.1007/978-3-319-54446-5_17 -> carded; Cartographic Perspectives 2017 10.14714/cp88.1391 (lead) |
| AltGeoViz accessible geovisualization screen reader pan zoom | AltGeoViz VIS'24 10.1109/vis55277.2024.00020 -> carded |
| geospatial data visualizations screen-reader users information extraction | Sharif ASSETS'22 10.1145/3517428.3550363 (lead); drill-down W4A'23 10.1145/3587281.3587284 (lead) |
| non-visual auditory map viewer Audiom | Biggs et al. ICAD'22 10.21785/icad2022.027 -> carded; Audiom Indoor W4A'26 10.1145/3800424.3800435 (lead) |
| Umwelt accessible structured editing multi-modal data representations | Umwelt CHI'24 10.1145/3613904.3641996 (lead) |
| screen reader hierarchical data treemap accessible | nothing new |
| blind people network graph comprehension accessible | nothing new |
| Olli accessible visualization screen reader tree | nothing new in Crossref (Olli is a VIS'22 short/toolkit; lead) |
| chart question answering blind low vision | Crossref error (no result) |

## Copies of the additions
| Work | Where found |
|---|---|
| Yang CHI'20 | Unpaywall -> arxiv.org/pdf/2003.14274 |
| AltGeoViz | arXiv export API ti:AltGeoViz -> 2406.13853 |
| Biggs ICAD'22 | Unpaywall -> smartech (DNS dead), PMC pdf (bot wall, not bypassed), Europe PMC render (HTML); repository.gatech.edu handle 1853/67387 bitstream via its public REST API |
| Ducasse 2018 | Unpaywall -> arxiv.org/pdf/2208.14685 (also inria HAL hal-01515347) |

## Decisions
- Four additions chosen for the m5-16 question: one network study with blind readers (Yang),
  one screen-reader zoom/pan map (AltGeoViz), two from the geographic-map accessibility
  community (Biggs Audiom; Ducasse/Brock/Jouffrais review).
- Not carded, kept as leads: Sharif ASSETS'22 geospatial, Umwelt, Olli, Brock 2015.
- Raw Crossref outputs: raw/nonvisual-crossref-1.txt, raw/nonvisual-crossref-2.txt

