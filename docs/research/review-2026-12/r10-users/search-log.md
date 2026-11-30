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
| 2026-11-30 | Web search (fallback; arXiv API and OpenAlex unavailable) | "study comparing LLM agent simulated users with real users usability test behavior differences 2025 2026" | — | 9 | 3 | Pass 2, negative/contrastive query. Kept 2603.11245 (Sim2Real, 451 people), 2601.17087 (Lost in Simulation), 2601.15777 (UXCascade, seeded issues); seen and not carded: 2509.17619 (human vs agent in conversations), 2605.20204 (RealUserSim): same finding, conversational tasks. |
| 2026-11-30 | Semantic Scholar, one hop both ways (`tools/s2snowball.py`) | seeds: zong-2022-screenreader, fabrikant-2006-regions, hay-2008-resisting, duan-2024-uifeedback, hamalainen-2023-synthetic, dunne-2012-graphtrail | title keyword filter; not already carded | 634 | 4 | Pass 2 snowball (`pass2/snowball-top5.tsv` in scratch). Hay 2008 not resolved by S2. Kept: Exploring MLLMs perception of network visualization principles (miller-2026-mllmstress), "This human study did not involve human subjects" (hullman-2026-llmsimulations); frontier rows: HindSight (Feng 2017), Cognitive biases in visualizations (Dimara 2018 book), AI in automated and remote UX evaluation review (2025), "Will AI also replace inspectors?" (2025). Most other hits: LLM persona and social-simulation work outside usability, chart accessibility systems (VizAbility, MAIDR, chart QA for BLV) for charts not networks, and r4-area map-like layouts (Cartograph, Mapsets). |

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

## Cluster `tools`

API status: OpenAlex answered "Rate limit exceeded" (free daily budget for this IP used up)
on the first call; not retried. Crossref worked for DOI records and keyword searches.
Unpaywall worked for open-access lookups. Keyword searches on Crossref returned mostly
noise, so the web-search tool was used as a fallback and is logged as such.

### Locating full texts of the assigned list

| # | Tool | Terms or id | Result |
|---|---|---|---|
| 1 | Unpaywall ×8 | the 8 DOIs of the list | only Nobre 2019 open (OSF preprint upbm2); others closed at the publisher |
| 2 | poloclub.github.io/polochau page | links matching bigcomp, vigor | author PDFs: 15-bigcomp-sensemaking.pdf, 17-vast-vigor.pdf |
| 3 | perer.org page | PDF links | only CV listed; papers found by web search |
| 4 | Web search | Perer Shneiderman "Balancing systematic and flexible exploration of social networks" pdf | cs.umd.edu/~ben/papers/Perer2006Balancing.pdf used (gatech course copy timed out) |
| 5 | Web search | van Ham Perer "Search, show context, expand on demand" pdf | perer.org/papers/adamPerer-DOIGraphs-InfoVis2009.pdf |
| 6 | Web search | "Integrating statistics and visualization" Perer Shneiderman CHI 2008 pdf | HCIL TR URL returned HTML; cs.umd.edu/~ben/papers/Perer2008Integrating.pdf used |
| 7 | Web search | "First steps to NetViz Nirvana" NodeXL Bonsignore pdf | cs.umd.edu/users/ben/papers/Bonsignore2009First.pdf |
| 8 | Web search ×2 | Batch Elmqvist "interactive visualization gap" pdf; visgap umd/aarhus | umiacs URLs dead; cs.au.dk/~elm/pdf/visgap.pdf (submitted version) |
| 9 | r4-maps cards directory | grep van Ham, TVCG.2009.108, Nobre, cgf.13728 | no r4 card for either; both carded here |

### Keyword searches for additions

| # | Tool | Date | Terms | Filters | Hits | Kept | Why |
|---|---|---|---|---|---|---|---|
| 10 | OpenAlex `/works?search=` | 2026-11-30 | large graph exploration user study | from 2019 | error (rate limit) | — | API unavailable |
| 11 | Crossref `query.bibliographic` | 2026-11-30 | large graph exploration visualization user study evaluation | from-pub-date 2019, rows 20 | 5,053,381 total; top 20 read | 0 | KG exploration tools, temporal encodings, hybrid layouts; none an evaluated large-graph exploration tool with analysts |
| 12 | Crossref `query.bibliographic` | 2026-11-30 | Gephi users study network analysis practice | as 11 | 7,900,797; top 20 read | 0 | all are studies that *use* Gephi, none studies its users |
| 13 | Crossref `query.bibliographic` | 2026-11-30 | NetworkX igraph users usability study | as 11 | 3,478,353; top 20 read | 0 | noise (generic usability); matlab-igraph JOSS paper only |
| 14 | Web search (fallback) | 2026-11-30 | user study large network exploration tool analysts evaluation TVCG 2022–2024 node-link scalable graph exploration participants | none | 9 | 1 | Yoghourdjian et al. 2021 (22 participants, node-link scalability limit) → yoghourdjian-2021-scalability. Seen, not kept: bipartite vs node-link vs matrix crowd study (TVCG 2022, r4-maps territory); GEGraph embedding-guided layouts (arXiv 2208.13699, lead) |
| 15 | Web search (fallback) | 2026-11-30 | study of how researchers use Gephi Cytoscape interviews network visualization practice users survey | none | 9 | 1 | Alzahrani & Fernstad 2023 (98-person survey + 5 interviews) → alzahrani-2023-biotools (weak). DiVA requirement survey (25 users) → lead. Li 2023 KG practice already carded |
| 16 | Web search (fallback) | 2026-11-30 | NetworkX igraph user study usability network analysis library programmers interview notebook | none | 9 | 0 | only benchmarks (Research Square 2024 SNA tool comparison), the igraph software paper and notebook studies without graph libraries |
| 17 | Unpaywall + figshare API | 2026-11-30 | 10.1177/14738716231181545 | — | CC BY copies; SAGE PDF returned HTML; Newcastle eprints has a self-signed TLS certificate (not bypassed); figshare file 70130808 used | — | — |
| 18 | Crossref `query.bibliographic` | 2026-11-30 | Scalability of Network Visualisation from a Cognitive Load Perspective Yoghourdjian | rows 3 | 1 match | — | DOI 10.1109/tvcg.2020.3030459 |

### Verdict on the NetworkX / igraph / graph-tool gap

Confirmed, within the limits of searches 13 and 16 (no OpenAlex, no Semantic Scholar):
no study that observes or interviews users of NetworkX, igraph or graph-tool was found.
Studies of Gephi and Cytoscape users exist only as surveys of opinion on predefined
factors (Alzahrani 2023) or as requirement surveys inside tool papers (DiVA). A rerun of
search 10 on OpenAlex after the budget reset is advisable.

## Cluster `misreading`

### Service status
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

### Identifier lookups (brief list)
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

### Keyword searches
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

### Citation chasing
- fabrikant-2006-regions → ref. 3 → **fabrikant-2004-network** (read, carded).
- fabrikant-2006-regions → Fabrikant & Montello 2008 IJGIS (instructions): author PDF is
  password-protected → missing file.
- hograefer-2020-maplike → Tory et al. 2007, 2009 (points vs landscapes; recall) → leads.

## Cluster `nonvisual`

OpenAlex was unavailable for most of the work: the free daily budget for this IP was used up
("Rate limit exceeded", reset at 00:00 UTC). Seven record lookups by DOI succeeded before that
(Zong, Lundgard, Thompson, Srinivasan, Chundury, Sharif 2021, Sharif 2022). Semantic Scholar
returned 429 on the first calls. Searches below use Crossref (`/works?query.bibliographic=...
&filter=from-pub-date:2015-01-01`), the arXiv export API, Unpaywall and web search.

### Records and copies of the given list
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

### Topic searches (Crossref, 2015-)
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

### Copies of the additions
| Work | Where found |
|---|---|
| Yang CHI'20 | Unpaywall -> arxiv.org/pdf/2003.14274 |
| AltGeoViz | arXiv export API ti:AltGeoViz -> 2406.13853 |
| Biggs ICAD'22 | Unpaywall -> smartech (DNS dead), PMC pdf (bot wall, not bypassed), Europe PMC render (HTML); repository.gatech.edu handle 1853/67387 bitstream via its public REST API |
| Ducasse 2018 | Unpaywall -> arxiv.org/pdf/2208.14685 (also inria HAL hal-01515347) |

### Decisions
- Four additions chosen for the m5-16 question: one network study with blind readers (Yang),
  one screen-reader zoom/pan map (AltGeoViz), two from the geographic-map accessibility
  community (Biggs Audiom; Ducasse/Brock/Jouffrais review).
- Not carded, kept as leads: Sharif ASSETS'22 geospatial, Umwelt, Olli, Brock 2015.
- Raw Crossref outputs: raw/nonvisual-crossref-1.txt, raw/nonvisual-crossref-2.txt

## Cluster `a11y`

OpenAlex answered normally during this run (used for open-access checks and the Szpiro abstract).
Semantic Scholar returned 429 on the first batch, then two single calls succeeded. Bibliographic
records come from Crossref through tools/reccr.py. ACM DL PDF links returned the bot wall (HTML),
not retried.

### Records and copies of the given list
| Query / lookup | Service | Result |
|---|---|---|
| 8 DOIs of the list | Unpaywall | OA only for 10.1145/3411764.3445544 and 10.1145/3557899, both ACM links (bot wall) |
| "How accessible is my visualization" Chartability pdf | web search | domoritz.de/papers/2022-Chartability.pdf -> read |
| "Accessibility of Command Line Interfaces" Sampath pdf | web search | research.google page -> storage.googleapis.com/.../6065.pdf -> read |
| Kim et al. 2021 design space pdf (x2, incl. filetype:pdf) | web search, EG DL, S2, OpenAlex | EG DL bitstream needs login; supplementary zip only; no author copy -> missing |
| Vigo et al. 2013 pdf (x3: generic, Manchester, ECU) | web search, OpenAlex, ECU repository | ECU record has abstract only; RG not fetched (anti-bot) -> missing |
| Angerbauer CVD pdf | web search | visvar.github.io PDF -> read |
| Szpiro et al. 2016 pdf (x2, incl. filetype:pdf) | web search, AmpliLab, OpenAlex, S2 | no copy; OpenAlex abstract index -> abstract |
| Wu/Szafir IDD pdf | web search | stateofthestates.ku.edu copy -> read |
| Fan/Siu COVID TACCESS pdf | web search, NSF PAR | par.nsf.gov/servlets/purl/10379157 -> read |
| WCAG 2.2; APG tree view; APG grid | w3.org | fetched HTML, converted to text, read |
| Deque "automated testing coverage" report 57% | web search; deque.com page | blog -> PDFs on accessibility.deque.com (automated and semi-automated) -> read |

### Topic searches (2019-2026)
| # | Query | Service | Useful hits |
|---|---|---|---|
| a11y-1 | empirical comparison automated web accessibility testing tools axe WAVE Lighthouse missed issues manual audit study 2020..2025 | web search | Pool W4A 2023 "Accessibility Metatesting" (arXiv 2304.07591) -> carded; Frazao & Duarte W4A 2020 (lead); vendor Evinced 2026 figure (secondhand, not used) |
| a11y-1b | study percentage of accessibility issues found by axe-core automated tools versus manual audit 2020..2025 empirical | web search | Deque semi-automated report PDF (primary); otherwise blogs (not used) |
| a11y-2 | low vision screen magnifier interactive data visualization zoom study arXiv 2025 2026 | web search | Sechayk et al. CHI 2026 (arXiv 2603.02498) -> carded; GraphLite TVCG 2025 (lead); VeasyGuide (lead) |
| a11y-2b | "How People with Low Vision Access Computing Devices" filetype:pdf | web search | Wang, Zhao, Kim CHI 2024 (citing paper) -> carded |
| a11y-3 (negative) | accessibility overlay harm study screen reader users overlays empirical | web search | ASSETS 2024 "Promise and pitfalls of overlays" (lead, not carded: Everygraph plans no overlay); several blog claims of studies that could not be traced (not used) |

Not done: a Crossref keyword query for "automated accessibility testing false negatives"; the
negative query above was the overlay one. No other sources carded beyond the three additions.

## Cluster `provenance`

API notes: OpenAlex worked for one DOI lookup, then "Rate limit exceeded" (daily budget, resets 00:00 UTC); not retried. Semantic Scholar batch returned "Too Many Requests"; not retried. Crossref and Unpaywall used instead.

| # | Where | Query | Hits kept | Notes |
|---|---|---|---|---|
| 1 | Unpaywall | 13 DOIs of the assigned list | OA copies for Ragan (OSTI), Xu (OSF), Gratzl (bioRxiv/PMC), Samuel (db-thueringen), RO-Crate (arXiv 2108.06503), ManyEyes (TU/e), Rule (HAL, bot wall) | DOI 10.1109/VIS47514.2020.00024 given for Trrack is a COVID decision-making paper, not Trrack |
| 2 | Crossref | query.bibliographic="Trrack library provenance tracking web-based visualizations" | 10.1109/VIS47514.2020.00030 (VIS 2020), OSF preprint 10.31219/osf.io/wnctb | correct Trrack DOI is ...00030 |
| 3 | OpenAlex | search=Trrack ... | — | rate limit exceeded |
| 4 | Semantic Scholar | batch of 8 DOIs | — | 429 Too Many Requests |
| 5 | web | Heer Agrawala "Design considerations for collaborative visual analytics" pdf | idl.cs.washington.edu/files/2008-DesignCollabVis-IVS.pdf | author copy |
| 6 | web | "VisTrails: visualization meets data management" pdf | sci.utah.edu/~csilva/papers/sigmod2006.pdf | author copy |
| 7 | web | Shrinivasan van Wijk "Supporting the analytical reasoning process..." pdf | cs.tufts.edu course copy (used); ACM DL bot wall; TU/e portal 403 | institutional course page |
| 8 | web | Rule Tabard Hollan "Exploration and explanation in computational notebooks" pdf | adamrule.com/files/papers/chi_2018.pdf | author copy |
| 9 | author site | leomurta.github.io/papers/pimentel2019a.pdf | Pimentel MSR 2019 full text | author copy |
| 10 | web | survey annotations in information visualization empirical insights applications challenges arXiv | Rahman et al. arXiv 2410.05579 / TVCG 2025 10.1109/TVCG.2025.3600957 | chosen for item 14 |
| 11 | web (graph, 2020-2026) | provenance history sessions network graph exploration tool visual analytics 2022 2023 2024 | Provectories (TVCG 2021), VAST 2024 MC3 provenance map, Lee 2022 workflow environment, ProvenanceLens | none is a study of graph-tool users' history needs |
| 12 | web (graph, 2020-2026) | graph visualization exploration history undo bookmarks reproducible sharing state study arXiv 2021..2025 | NetworkNarratives (2023), Argo Lite (2020), Raji 2021 dataless sharing, Lee 2022 | no direct study found |
| 13 | web (graph, 2020-2026) | network exploration provenance "graph" visualization interaction history study analysts 2020..2026 node-link provenance tracking | NetworkCanvas (CHI 2026, 10.1145/3772318.3791211, not on arXiv), Visilant (arXiv 2009.09082), Lumos, ProvenanceWidgets | NetworkCanvas has no open copy found (arXiv title search empty) |
| 14 | web (contrastive) | analysts do not use provenance history feature visualization study "history" rarely used | ProvenanceLens (arXiv 2505.11784), Block et al. VIS 2022 (arXiv 2208.03900), Lee 2022 pilot | carded: ProvenanceLens, Block 2022 |
| 15 | arXiv API | ti:NetworkCanvas | 0 | |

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

## Cluster `llmgraphs`

Raw results saved in `meta/llmgraphs/` (a1–a5 arXiv XML, c1 Crossref JSON, s1 Semantic Scholar).

| # | Source | Query | Date | Hits shown | Kept (carded) | Leads |
|---|---|---|---|---|---|---|
| 1 | arXiv API | `abs:"graph" AND abs:"LLM" AND abs:"agent" AND (abs:"NetworkX" OR abs:"graph analytics" OR abs:"graph analysis")`, relevance, 25 | 2026-11-30 | 11 | 2608.01684 GABench (tan-2026-gabench), 2508.20637 GDS Agent (shi-2025-gdsagent) | 2410.18032 GraphTeam; 2602.21604 Analytics-Augmented Generation (position paper) |
| 2 | arXiv API | `abs:"prompt injection" AND (abs:"defense" OR abs:"defence") AND abs:"AgentDojo"`, 25 | 2026-11-30 | 25 | 2503.18813 CaMeL (debenedetti-2025-camel) | 2502.05174 MELON; 2507.15219 PromptArmor; 2606.15057 AutoDojo; 2510.05244 firewalls vs benchmarks; 2610.23254 low ASR in small agents |
| 3 | Crossref | `query.bibliographic=LLM agent graph analytics tool calling benchmark`, from 2024-01-01, 15 | 2026-11-30 | 15 | none (mostly off-topic) | 10.18653/2026.realm-1.51 MCPAgentBench; 10.21203/rs.3.rs-10962146/v1 "Are LLM-agent prompt-injection benchmarks still valid?"; 10.2139/ssrn.6607420 agent-facing information design in tool registries |
| 4 | Semantic Scholar | `adaptive attacks break prompt injection defenses agents`, 2024–2026 | 2026-11-30 | 0 | — | HTTP 429 (rate limit); not retried. Replaced by query 5 on arXiv. |
| 5 | arXiv API (negative/contrastive) | `abs:"adaptive attacks" AND abs:"prompt injection" AND (abs:"bypass" OR abs:"break" OR abs:"circumvent")`, 15 | 2026-11-30 | 13 | 2510.09023 (nasr-2025-attackermovessecond) | 2503.00061 Zhan et al. adaptive attacks on 8 IPI defences |
| 6 | arXiv API (negative, GraphRAG) | `abs:"GraphRAG" AND (abs:"underperforms" OR abs:"fails" OR abs:"no benefit" OR abs:"not always")`, 15 | 2026-11-30 | 15 | none | 2506.05690 When to use graphs in RAG (GraphRAG-Bench); 2508.04276 knowledge poisoning of GraphRAG |
| 7 | arXiv API | `abs:"text-to-cypher" OR (abs:"graph query" AND abs:"LLM" AND abs:"benchmark" AND abs:"agent")`, 15 | 2026-11-30 | 15 | none | 2412.18702 CypherBench; 2609.12746 agentic text-to-Cypher recovery |
| 8 | Lead from area agent | arXiv 2609.35381 | 2026-11-30 | 1 | xu-2026-mcperrors | — |

Notes. Semantic Scholar answered 429 on most calls today (also for record lookups); the
arXiv API answered 429 from about mid-session, so the records of debenedetti-2025-camel,
nasr-2025-attackermovessecond and xu-2026-mcperrors come from OpenAlex (it answered).
OpenAlex was not used for searching.

## Cluster `evalmethods`

OpenAlex budget exhausted for the day. arXiv API and Semantic Scholar search answered
HTTP 429 when the keyword searches ran; Crossref and the web search tool were used.

| # | Engine | Query | Filters | Hits seen | Kept |
|---|---|---|---|---|---|
| 1 | Crossref /works?query.bibliographic | visualization evaluation practice review | from-pub-date 2018-01-01, rows 8 | 8, all off-topic (GAN, book reviews, BELIV front matter) | none |
| 2 | Crossref | think-aloud visual analytics evaluation | 2018+, rows 8 | 8, off-topic (think-aloud in driving, maps, learning analytics) | none |
| 3 | Crossref | number of participants usability problems replication sample size | 2018+, rows 8 | 8, psychology replication papers | none |
| 4 | Crossref | graph visualization user study evaluation tasks | 2018+, rows 8 | 8 single-system studies | none |
| 5 | Semantic Scholar search | evaluation of visual analytics systems review practice | year 2018-2026 | HTTP 429 | — |
| 6 | Semantic Scholar search | usability testing sample size problem discovery how many participants | 2018-2026 | HTTP 429 | — |
| 7 | Semantic Scholar search (contrastive) | limits of LLM simulated participants replacing human participants user studies | 2018-2026 | HTTP 429 | — |
| 8 | arXiv API | abs:visualization AND abs:evaluation AND (user study/studies) AND (review/survey/practice); abs:think-aloud AND (visualization OR visual analytics); abs:usability AND abs:"sample size"; contrastive LLM simulated participants | max 10 | HTTP 429 (empty) | — |
| 9 | Web search | systematic review evaluation of visual analytics systems user studies practice 2020..2025 TVCG | — | 9 | Islam et al. 2024 (carded: islam-2024-vareview); Khayat et al. 2019 (carded: khayat-2019-summative); arXiv 2408.16080 (lead) |
| 10 | Web search | usability problem discovery sample size reanalysis "number of participants" 2019–2023 | — | 10, mostly pre-2018 (Lewis 1994/2006, Schmettow 2012) and a MeasuringU article | leads only |
| 11 | Web search (contrastive / negative) | LLM simulated participants cannot replace human participants HCI user studies limitations arXiv | — | 9 (UXAgent, Simulacrum of Stories, surrogate-validity papers) | leads for the area agent; no card (outside this cluster's scope) |
| 12 | Crossref | Strategies for evaluating visual analytics systems systematic review new perspectives; validity generalizability feasibility summative evaluation methods visual analytics | rows 3 | records for the two additions | 10.1177/14738716231212568, 10.1109/tvcg.2019.2934264 |

Source look-ups (not keyword searches): Crossref records for all 14 listed works;
Unpaywall for open copies; one Semantic Scholar batch call (openAccessPdf); Europe PMC
(Faulkner abstract, PMID 14587545); web searches for author copies of Saraiya, Sauro,
Greenberg, Hertzum, Plaisant, Shneiderman, Forsell, Card, Nielsen, Faulkner.


## Late papers (2026-11-30, branch `research/late-papers-b`)

| Source | Target | Result |
|---|---|---|
| /home/tux/graphlab/papers/owner-downloads | Purchase 1997; Blythe et al. 1996; "Quasi-planar graphs have a linear number of edges" | first two read in full and copied to /home/tux/graphlab/papers/r10-users/; the third is the work that the brief's wrong Blythe DOI (BFb0021784) resolves to: title and abstract checked, irrelevant, not carded |
| same | Roberts 2007 (CMV survey) | read in full under r4-maps (card roberts-2007-cmv); not duplicated here |
