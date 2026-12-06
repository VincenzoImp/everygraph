# Review of 2026-12: sources not obtained

The sources each area searched for and could not obtain, by area. The ACM Digital Library,
IEEE Xplore, Springer and HAL answer scripts with HTTP 403 or a bot check, and the review did
not bypass them; the owner can download these from a browser. A source obtained since has a
card in its area's `cards.md` and is no longer listed.

## r1-ooc

Searched on 2026-11-30 for every entry: the DOI page, the publisher's PDF URL, arXiv, the
authors' pages, OpenAlex, Semantic Scholar (`openAccessPdf`), and a web search. The ACM
Digital Library answers HTTP 403 to scripts and Springer a "Client Challenge"; the review
does not bypass either. A browser download by the owner is enough.

Store each file in `/home/tux/graphlab/papers/r1-ooc/` with the name given.

| Priority | Title | Authors, year | DOI | Download URLs | Why it matters, and the part missing | Decision it blocks | File name |
|---|---|---|---|---|---|---|---|
| 3 | TurboGraph: A Fast Parallel Graph Engine Handling Billion-scale Graphs in a Single PC | Han, Lee, Park, Lee, Kim, Kim, Yu, 2013 (KDD) | 10.1145/2487575.2487581 | https://dl.acm.org/doi/pdf/10.1145/2487575.2487581 ; DGIST repository https://scholar.dgist.ac.kr/handle/20.500.11750/6104 (no file found) | the whole text: pin-and-slide, its buffer manager and overlap of I/O and compute on SSD (the earliest single-machine SSD design; NXgraph and the survey describe it second-hand) | none now; confirms H2 and § 2 from the original | `han-2013-turbograph.pdf` |
| 4 | Memory-mapped I/O on steroids (Aquila), EuroSys paper | Papagiannis, Marazakis, Bilas, 2021 | 10.1145/3447786.3456242 | https://dl.acm.org/doi/pdf/10.1145/3447786.3456242 | the Ligra (graph) experiment, which is not in the thesis chapter that was read | none (Aquila needs a library OS; rejected for the product) | `papagiannis-2021-aquila.pdf` |
| 4 | Partially preemptible hash joins | Pang, Carey, Livny, 1993 (SIGMOD) | 10.1145/170035.170051 | local scan `/home/tux/graphlab/papers/found/10_1145_170035_170051.pdf` (image only) | the text: the scan has no text layer and `tesseract` is not installed on this host, so it was not OCRed; a text PDF or an OCR pass is needed | § 3 (operators that give memory back); the memory-adaptive sort of the same authors was read in full | `pang-1993-pphj.pdf` (a text version) |
| 4 | An evaluation of buffer management strategies for relational database systems (Algorithmica version) | Chou, DeWitt, 1986 | 10.1007/BF01840450 | local scan `/home/tux/graphlab/papers/found/10_1007_BF01840450.pdf` (image only) | same OCR problem; the VLDB'85 version (DBMIN) was read in full by r11 (`chou-1985-dbmin`), which covers the model | none | – |
| 4 | RealGraph+ (WWW'23 Companion), user-space asynchronous I/O | named in the earlier review; record to be resolved | to resolve | https://dl.acm.org (search by title) | abstract only in the earlier review | none now | – |

Not missing (read elsewhere): ChunkGraph ATC'24, Seraph FAST'24, ACGraph (arXiv), LUMOS,
FlashGraph, GridGraph, Graphene, GraphMP, Mosaic, CAVE (authors' copy), the Blaze chapter of
Kim's dissertation; the DuckDB papers (authors' pages); DBMIN VLDB'85 (r11).

## r10-users

Sources not obtained after a real search. The owner can supply them. Each block gives the
URLs, the priority, why it matters, the part missing, where we searched and the decision it
blocks.

**Summary.** The ACM Digital Library,
IEEE Xplore, Springer and some university sites answer scripts with bot walls; they were not
bypassed. The four that matter most:

1. Card, Moran, Newell 1980, "The keystroke-level model …" (CACM, 10.1145/358886.358895) —
   high; m5-06 and m7-10 count time with its operator table, unchecked.
2. Fabrikant, Montello 2008, "The effect of instructions on distance and similarity
   judgements in information spatializations" (IJGIS) — high; tests whether a caption fixes
   the distance reading (m5-12).
3. Vigo, Brown, Conway 2013, "Benchmarking web accessibility evaluation tools" (W4A,
   10.1145/2461121.2461124) — medium; the academic counterpart of Deque's coverage figures.
4. Faulkner 2003, "Beyond the five-user assumption" (BRMIC, 10.3758/BF03195514) — medium;
   still abstract-only after two reviews.

### Cluster `main`

#### Compiler Error Messages Considered Unhelpful: The Landscape of Text-Based Programming Error Message Research
- Authors: Brett A. Becker, Paul Denny, Raymond Pettit, et al. (ITiCSE Working Group). Year: 2019. DOI: 10.1145/3344429.3372508
- URLs: https://dl.acm.org/doi/pdf/10.1145/3344429.3372508 ; https://www.researchgate.net/publication/339039595
- Priority: low
- Why it matters: the guideline list behind `docs/ux-contract.md` § 6 (errors). The guidelines were read through a secondary source that quotes them (WG21 P2429R0); the evidence class of each guideline (historical, anecdotal, empirical) is only in the original.
- Part missing: the whole report (§ guidelines and their evidence classes).
- Where searched: Unpaywall (not OA), Semantic Scholar page, web search, the first author's site (brettbecker.com answers HTTP 406 to scripts: not bypassed), ResearchGate (login wall: not used).
- Decision it blocks: none (§ 6 already meets the quoted guidelines; card becker-2019-errormessages).

#### Approaches for diagrams accessibility for blind people: a systematic review
- Authors: Torres, Barwaldt. Year: 2019. DOI: 10.1109/FIE43999.2019.9028522
- URLs: https://ieeexplore.ieee.org/document/9028522
- Priority: low
- Why it matters: named as a gap by the earlier review (`sota-human-factors.md` § 1); a systematic review of diagram accessibility approaches.
- Part missing: whole text.
- Where searched: Unpaywall (not OA), OpenAlex (before the budget ran out: no OA location), web search.
- Decision it blocks: none; m5-16's design rests on zong-2022-screenreader, zhao-2024-tada, yang-2020-tactilenetwork and ducasse-2018-interactivemaps, which were read.

### Cluster `tasks`

#### Low-level components of analytic activity in information visualization
- Authors: Robert Amar, James Eagan, John Stasko
- Year: 2005
- DOI: 10.1109/INFVIS.2005.1532136
- Download URLs: https://faculty.cc.gatech.edu/~stasko/papers/infovis05.pdf (author page; timed out five times on 2026-11-30, also www.cc.gatech.edu and sites.cc.gatech.edu mirrors) ; https://ieeexplore.ieee.org/document/1532136
- Priority: low
- Why it matters: the base list of ten low-level tasks that Lee et al. build on
- Part missing: whole text (method, corpus of questions)
- Searched: OpenAlex (no OA location), Semantic Scholar (closed, abstract elided), Georgia Tech author pages (timeout), web search
- Decision it blocks: none; the task list is known from two citing papers
- Card: amar-2005-lowlevel (read: secondary)

### Cluster `tools`

No missing sources in cluster tools: every assigned work and every addition was read from a legal copy.

### Cluster `misreading`

#### Fabrikant & Montello 2008, "The effect of instructions on distance and similarity judgements in information spatializations"
- Journal: International Journal of Geographical Information Science 22(4), 463–478. DOI: not verified (Crossref lookup not run; find via the title).
- URLs: https://user.geo.uzh.ch/sfabri/pubs/fabrikant_montello_ijgis08.pdf (PDF is password-protected); Taylor & Francis page via the DOI.
- Priority: high.
- Why: the only direct test found of whether telling viewers what distance means changes the distance–similarity reading — exactly what the m5-12 caption assumes.
- Missing: whole text.
- Searched: author's /pubs/ directory; WebSearch result list. OpenAlex and Semantic Scholar unavailable (rate limits).
- Blocks: whether a caption alone is expected to correct the "near = related" reading, or whether the map must change.

#### Tory, Swindells, Dreezer 2009, "Comparing dot and landscape spatializations for visual memory differences" (TVCG 15(6))
- DOI: not verified. Priority: medium. Why: a negative result for map-like (landscape) displays on memory, cited in hograefer-2020-maplike §5.3. Searched: not yet (time). Blocks: strength of any "maps are memorable" claim.

### Cluster `nonvisual`

### Cluster `a11y`

#### Benchmarking web accessibility evaluation tools: measuring the harm of sole reliance on automated tests
- Authors: Markel Vigo, Justin Brown, Vivienne Conway. Year: 2013. DOI: 10.1145/2461121.2461124 (W4A '13).
- URLs: https://dl.acm.org/doi/pdf/10.1145/2461121.2461124 ; https://www.researchgate.net/publication/262352732 (author upload; anti-bot site, not fetched)
- Priority: medium.
- Why it matters: the academic measurement of coverage (<= 50% of WCAG 2.0 SC), completeness (14-38%) and correctness (66-71%) of six tools against experts. Independent of Deque.
- Part missing: whole text (method, expert ground truth, per-tool tables).
- Searched: Unpaywall (closed), OpenAlex (closed, no repository full text), Semantic Scholar (429, then no PDF), ECU repository ro.ecu.edu.au/ecuworks2013/236 (metadata and abstract only), web search for Manchester repository and author pages (none), ACM DL (bot wall).
- Decision it blocks: none on its own; it would sharpen the m5-11 claim wording (card vigo-2013-benchmarking).

#### How People with Low Vision Access Computing Devices: Understanding Challenges and Opportunities
- Authors: Sarit Felicia Anais Szpiro, Shafeka Hashash, Yuhang Zhao, Shiri Azenkot. Year: 2016. DOI: 10.1145/2982142.2982168 (ASSETS '16).
- URLs: https://dl.acm.org/doi/pdf/10.1145/2982142.2982168
- Priority: low (wang-2024-lowvision and sechayk-2026-oncursor, read in full, carry the chart-specific evidence).
- Why it matters: foundational observation of 11 low-vision users with magnifiers.
- Part missing: whole text.
- Searched: Unpaywall, OpenAlex (closed), Semantic Scholar (closed, abstract elided), web search x2, AmpliLab Haifa publications page (links to ACM only), Haifa CRIS (metadata), Yuhang Zhao's Wisconsin pages (no copy found).
- Decision it blocks: none.

#### Accessible Visualization: Design Space, Opportunities, and Challenges
- Authors: Nam Wook Kim, Shakila Cherise Joyner, Amalia Riegelhuth, Yea-Seul Kim. Year: 2021. DOI: 10.1111/cgf.14298 (EuroVis 2021, CGF 40(3) 173-188).
- URLs: https://diglib.eg.org/items/5ebb6c6f-3c48-4ac9-84c9-6a74864706b9 (file v40i3pp173-188.pdf behind a DSpace login); https://onlinelibrary.wiley.com/doi/abs/10.1111/cgf.14298
- Priority: low.
- Why it matters: survey and design space of visualization accessibility (visual disabilities).
- Part missing: whole text.
- Searched: Unpaywall (closed), OpenAlex (closed), Semantic Scholar (abstract only), EG Digital Library (login page returned), web search x2 (no author copy; BC faculty page lists it without PDF).
- Decision it blocks: none.

### Cluster `provenance`

#### NetworkCanvas: Supporting Progressive Network Visualization Exploration via Adaptive Recommendations
- Authors: not verified (Crossref record not fetched); year 2026 (CHI 2026, per the DOI prefix)
- DOI: 10.1145/3772318.3791211
- URLs: https://dl.acm.org/doi/10.1145/3772318.3791211 ; https://dl.acm.org/doi/pdf/10.1145/3772318.3791211
- Priority: medium
- Why it matters: the only 2020-2026 network-exploration tool found with a provenance tree of exploration branches; it may report whether analysts of networks used the history.
- Part missing: everything (no open copy found).
- Where searched: web search (search 13), arXiv API title search (0 hits). ACM DL not tried (bot wall).
- Decision it blocks: none in 0.1; informs m9-06 ("project files remembering views and annotations").

### Cluster `privacy`

#### Towards identity anonymization on graphs (SIGMOD 2008 original)
- Authors: Kun Liu, Evimaria Terzi. Year: 2008. DOI: 10.1145/1376616.1376629
- URLs: https://dl.acm.org/doi/pdf/10.1145/1376616.1376629 ; https://dl.acm.org/doi/10.1145/1376616.1376629
- Priority: low
- Why it matters: original statement of k-degree anonymity; the extended book chapter (Clarkson, Liu, Terzi 2010, open on Terzi's page) was read instead and covers the same algorithms.
- Part missing: the SIGMOD text and its own experiments (the chapter's experiments were read).
- Where searched: OpenAlex (no OA location), Semantic Scholar (CLOSED), Unpaywall (is_oa false), Terzi's BU page (cs-people.bu.edu/evimaria/papers/sigmod08.pdf and www.cs.bu.edu path: not a PDF), web search.
- Decision it blocks: none (card liu-2008-identity written from the chapter).

### Cluster `llmgraphs`



### Cluster `evalmethods`

#### Card, Moran, Newell 1980 — The keystroke-level model for user performance time with interactive systems
- Authors: Stuart K. Card, Thomas P. Moran, Allen Newell. Year: 1980. DOI: 10.1145/358886.358895 (CACM 23(7), 396–410)
- URLs: https://dl.acm.org/doi/pdf/10.1145/358886.358895 (ACM marks it open; Unpaywall publisher/publishedVersion); https://dl.acm.org/doi/10.1145/358886.358895; tech report Xerox PARC SSL-79-1 (1979)
- Priority: high
- Why: m5-06 counts session time "at the operator times of the keystroke-level model"; the operator table, the M-placement rules and the stated scope (expert, error-free) must be quoted from the source.
- Part missing: whole text (operator table, heuristics for M, validation section).
- Searched: Unpaywall, Semantic Scholar (openAccessPdf = ACM), Crossref, web search (author pages: none), ACM DL (bot page to curl, 403 to WebFetch). A Wayback copy exists but fetching it was refused by this session's permission classifier.
- Blocks: the wording of m5-06's time measure and of m7-10's "first map under five minutes".

#### Nielsen, Landauer 1993 — A mathematical model of the finding of usability problems
- DOI: 10.1145/169059.169166 (INTERCHI '93, pp. 206–213)
- URLs: https://dl.acm.org/doi/pdf/10.1145/169059.169166 (ACM open per Unpaywall)
- Priority: medium
- Why: source of the "about five users" model; values of p per study and the cost-benefit optimum.
- Part missing: whole text (Tables of the 11 studies, fitted λ/p).
- Searched: Unpaywall, Semantic Scholar, Crossref, web search (ACM DL, DeepDyve preview, Scribd upload not used), ACM DL blocked to scripts.
- Blocks: any number of sessions justified by problem discovery (m5-06, m8-08).

#### Faulkner 2003 — Beyond the five-user assumption
- DOI: 10.3758/BF03195514 (Behavior Research Methods, Instruments, & Computers 35(3), 379–383)
- URLs: https://link.springer.com/content/pdf/10.3758/BF03195514.pdf (free per Springer metadata and Europe PMC); https://link.springer.com/article/10.3758/BF03195514; https://paperity.org/p/19095147/
- Priority: medium
- Why: the only empirical resampling of problem discovery by n with a large pool (60 users); method and means needed beyond the abstract.
- Part missing: whole text (abstract read via Europe PMC).
- Searched: Unpaywall, Europe PMC (PMID 14587545, no PMC copy), Semantic Scholar, Springer (anti-bot "Client Challenge"), Paperity (Cloudflare), web search.
- Blocks: nothing on its own (the plan's numbers do not depend on it); strengthens the "5 sessions are formative" wording.

#### Forsell, Johansson 2010 — An heuristic set for evaluation in information visualization
- DOI: 10.1145/1842993.1843029 (AVI 2010, pp. 199–206)
- URLs: https://dl.acm.org/doi/abs/10.1145/1842993.1843029; https://www.researchgate.net/publication/220944700 (login)
- Priority: medium
- Why: candidate vis-specific heuristic set to use beside or instead of Nielsen's ten in m5-06.
- Part missing: whole text (the ten heuristics, method, ratings).
- Searched: Unpaywall (none), Semantic Scholar (no openAccessPdf), Crossref, web search, DiVA (no record found), Wayback (no snapshot of the PDF).
- Blocks: the choice of heuristic set in m5-06 / DECISIONS row "Usability, accessibility and hardware checks".

## r11-architecture

Each row: title, authors, year, DOI, the URLs where it can be downloaded, its priority,
why it matters, the part missing, where we searched, and the decision it blocks.

| Source | DOI | URLs | Priority | Why it matters, part missing | Searched | Blocks |
|---|---|---|---|---|---|---|
| Chou, DeWitt, journal version, Algorithmica 1(1–4), 1986 | 10.1007/BF01840450 | https://link.springer.com/article/10.1007/BF01840450 (paywalled) | low | The journal version; the VLDB 1985 version was read | Crossref | none |
| Pang, Carey, Livny, "Partially preemptible hash joins", SIGMOD 1993 | 10.1145/170035.170051 | found by the owner's pass as a Wisconsin tech report, `/home/tux/graphlab/papers/found/10_1145_170035_170051.pdf`; it is a scan with no text layer, so it was not read (needs OCR, which this host lacks) | low | Partition-level spilling and restoring; read through Davison 1994 | OpenAlex, Semantic Scholar, the SMU repository (bot wall), owner download | none |
| **Aguilar-Saborit, Jalali, Sharpe, Muntés Mulero, "Exploiting pipeline interruptions for efficient memory allocation", CIKM 2008** | 10.1145/1458082.1458169 | https://dl.acm.org/doi/pdf/10.1145/1458082.1458169 | **medium** | A static memory assignment computed before execution for bushy plans: the closest published design to our plan-time division (Kuiper 2026 §5.2 describes it); whole paper | Crossref (record), Unpaywall (closed), citation from kuiper-2026-thesis | T4 (it would confirm or refine the plan-time form) |
| Babu, Bizarro, DeWitt, "Proactive re-optimization", SIGMOD 2005 | 10.1145/1066157.1066171 | https://dl.acm.org/doi/pdf/10.1145/1066157.1066171 | low | Bounding boxes around estimates and switchable plans; whole paper | citation graph (no open copy) | none (T11, T12 rest on other full reads) |
| Kabra, DeWitt, "Efficient mid-query re-optimization of sub-optimal query execution plans", SIGMOD 1998 | 10.1145/276304.276315 | https://dl.acm.org/doi/pdf/10.1145/276304.276315 | low | The first statistics-collector re-optimization; whole paper | citation graph (no open copy) | none |
| "Robust Query Processing: A Survey", Foundations and Trends in Databases, 2024 | 10.1561/1900000089 | https://www.nowpublishers.com/article/Details/DBS-089 (publisher; not verified open) | low | A current map of the field, for the anti-echo-chamber check; whole survey | citation graph (no open copy) | none |

## r12-interfaces

Searched on 2026-11-30 at the DOI page, the authors' pages named below, and arXiv
(title search). Web search was used up for the session after the first rounds, so some
searches stopped at the first author URL; the owner may find other open copies. ACM
papers are open on the ACM Digital Library but it blocks scripts.

| # | Priority | Work | Year | DOI | Where it can be downloaded | Why it matters, part missing | Decision it blocks |
|---|---|---|---|---|---|---|---|
| 1 | high | Becker, Denny, Pettit et al., "Compiler Error Messages Considered Unhelpful: The Landscape of Text-Based Programming Error Message Research" (ITiCSE WG reports) | 2019 | 10.1145/3344429.3372508 | https://dl.acm.org/doi/pdf/10.1145/3344429.3372508 | The survey of error-message research; the guidelines to check against the error pattern of ux-contract § 6.1. Whole text. | Whether the refusal and error texts follow the evidence (m8-08 review) |
| 2 | high | Barik, Smith, Lubick et al., "Do Developers Read Compiler Error Messages?" | 2017 | 10.1109/ICSE.2017.59 | https://www.barik.net/archive/2017_icse_compiler_errors.pdf (failed: empty); IEEE Xplore | Eye-tracking evidence on how error text is read; the order of what, why, ways forward. Whole text. | Same as 1 |
| 3 | high | Grill, Polacek, Tscheligi, "Methods towards API Usability: A Structural Analysis of Usability Problem Categories" (HCSE 2012, LNCS 7623) | 2012 | 10.1007/978-3-642-34347-6_10 | https://link.springer.com/chapter/10.1007/978-3-642-34347-6_10 | Shows heuristic evaluation and lab observation find mostly different API problems (cited by Myers 2016); the primary table. | T12: adding a heuristic evaluation to m8-08 |
| 4 | medium | Rauf, Troubitsyna, Porres, "A systematic mapping study of API usability evaluation methods" | 2019 | 10.1016/j.cosrev.2019.05.001 | https://doi.org/10.1016/j.cosrev.2019.05.001 (publisher page, closed) | The map of evaluation methods; the anti-echo-chamber check against the CMU-dominated set. Whole text. | Choice of evaluation methods for the pre-launch review |
| 5 | low | Scheller, Kühn, "Automated measurement of API usability: The API Concepts Framework" | 2015 | 10.1016/j.infsof.2015.01.009 | https://doi.org/10.1016/j.infsof.2015.01.009 (publisher page, closed) | Automated API usability metrics that could run in CI on the Python stubs. Whole text. | Whether an automated usability metric is worth adding to CI |
| 6 | medium | Rule, Tabard, Hollan, "Exploration and Explanation in Computational Notebooks" (CHI) | 2018 | 10.1145/3173574.3173606 | https://dl.acm.org/doi/pdf/10.1145/3173574.3173606; https://adamrule.com/files/papers/chi_2018_computational_notebooks_final_web.pdf (failed) | Corpus study of 1 M notebooks; how results are displayed and explained. Whole text. | Notebook card design (m5-10) |
| 7 | medium | Watt, Rossberg, Pichon-Pharabod, "Weakening WebAssembly" (OOPSLA) | 2019 | 10.1145/3360559 | https://dl.acm.org/doi/pdf/10.1145/3360559 (PACMPL, open access) | The memory model of Wasm threads; what determinism threaded kernels keep in the browser. Whole text. | ADR 0014 promise on the threaded browser build (#108) |
| 8 | low | Myers, "The importance of percent-done progress indicators for computer-human interfaces" (CHI) | 1985 | 10.1145/1165385.317459 | https://dl.acm.org/doi/pdf/10.1145/1165385.317459 | The seminal progress-indicator study. Whole text. | None directly (supports ux-contract § 4) |
| 9 | low | Hagberg, Schult, Swart, "Exploring Network Structure, Dynamics, and Function using NetworkX" (SciPy) | 2008 | none | https://conference.scipy.org/proceedings/SciPy2008/paper_2/full_text.pdf and the lowercase variant (both returned HTML); OSTI 960616 (returned HTML) | NetworkX's original design rationale. Whole text. | None directly |
| 10 | low | Clarke, "Measuring API Usability" (Dr. Dobb's Journal) | 2004 | none | www.drdobbs.com (does not resolve); a web archive copy may exist | The cognitive-dimensions questionnaire for APIs used by Microsoft. Whole text. | T12 checklist content |
| 11 | medium | Ahmad, Geewax, Macvean, Karger, Ma, "API Governance at Scale" (ICSE-SEIP) | 2024 | 10.1145/3639477.3639713 | https://dspace.mit.edu/bitstream/handle/1721.1/155197/3639477.3639713.pdf (open, but returns an HTML page to scripts); https://dl.acm.org/doi/pdf/10.1145/3639477.3639713 | Google's API design rules (AIPs), API linter and readability program, evaluated by action research; the industrial, non-CMU evidence for T12. Whole text. | T12: what form the pre-launch API review takes (linter rules vs reviewers) |
| 12 | medium | Macvean, Maly, Daughtry, "API Design Reviews at Scale" (CHI EA) | 2016 | 10.1145/2851581.2851602 | https://dl.acm.org/doi/pdf/10.1145/2851581.2851602 | Google's API design review process and what reviewers find. Whole text. | T12, same as 11 |
| 13 | low | Murphy-Hill, Sadowski, Head, Daughtry et al., "Discovering API Usability Problems at Scale" (WAPI) | 2018 | 10.1145/3194793.3194795 | https://dl.acm.org/doi/pdf/10.1145/3194793.3194795 | Mining compiler errors at Google to find API usability problems. Whole text. | None before 0.1 (needs a user base) |

Checked again on 2026-11-30 (continuation round): `/home/tux/graphlab/papers/owner-downloads/`
holds only LINKS.html and LINKS.txt, and `found.tsv` has no row for this area. Rows 1-10
are still missing. Row 5 (Scheller and Kühn) drops to low priority: `zimmerle-2024-uax`
shows the same family of metrics is unvalidated against users.

## r2-kernels

Each entry was searched at the DOI page, arXiv, the authors' pages, OpenAlex and Semantic
Scholar. The ACM Digital Library returns HTTP 403 to scripts; the owner can download
these by hand.

### 1. GPOP, journal version (priority: medium)

- Title: GPOP: A Scalable Cache- and Memory-efficient Framework for Graph Processing over
  Parts
- Authors: Kartik Lakhotia, Rajgopal Kannan, Sourav Pati, Viktor Prasanna
- Year, venue: 2020, ACM Transactions on Parallel Computing 7(1)
- DOI: 10.1145/3380942
- Download: https://dl.acm.org/doi/pdf/10.1145/3380942
- Where searched: dl.acm.org (403 by script); OpenAlex (`is_oa: false`, closed, no
  repository copy); Semantic Scholar (`openAccessPdf: CLOSED`); arXiv 1806.08092 (v3 of
  2019-11-19 is the latest; its DOI field points to the PPoPP'19 poster
  10.1145/3293883.3299108, not to the journal).
- Why it matters: the owner's handoff cites "Tab. 3" of the ACM version for GPOP's
  Friendster time (8.05 s, 10 iterations). The arXiv v3 Table 3 has the same 8.05 s on a
  68.35 M-vertex, 2,568 M-edge "friend" graph, but does not say whether Table 3 used the
  36-core or the 16-core machine.
- Part missing: the journal's experimental setup and Table 3, to settle the machine and
  check for changes against arXiv v3.
- Decision it blocks: none directly. The #22 experiment does not depend on it; the
  scale check in the GPOP card stays labelled "machine not certain" until it is read.
- Update 2026-11-30: the file supplied as `papers/found/10_1145_3380942.pdf` is arXiv v3
  (first page "arXiv:1806.08092v3"), byte-identical to the file supplied for the PPoPP'19
  DOI (sha256 394b92e8…). The journal text is still missing; please download the PDF from
  the ACM link above by hand.

### 2. Locality and convergence sources (priority: low to medium)

All searched at the DOI page, the authors' pages, OpenAlex/Unpaywall and Semantic Scholar
by the reader agents on 2026-11-30. None blocks a decision on its own: the #22 experiment
answers the question on our machine.

| Work | DOI or id | URLs tried | Why it matters | Blocks |
|---|---|---|---|---|
| Chen et al., Syze (IEEE TPDS 2023) | ieeexplore 10012415 | https://www.cs.nthu.edu.tw/~ychung/Journal/2023-IEEE-TPDS.pdf (403) | claims up to 2.81× over GPOP | the choice of arm in the #22 prototype (weakly) |
| Huang, Liu, Wu, APPR (ICPADS 2020) | – | https://liuzhidan.github.io/files/2020-ICPADS-APPR.pdf (404) | claims a large gain over PCPM | nothing |
| Locality analysis of graph reordering (IISWC'21) | 10.1109/iiswc53511.2021.00020 | blogs.qub.ac.uk/DIPSA/wp-content/uploads/sites/319/2023/02/Locality-Analysis-AuthorsCopy.pdf (HTTP 500 twice) | ordering and PageRank locality (shared with r5) | nothing |
| Del Corso, Gullì, Romani, fast PageRank computation via a sparse linear system (Internet Math. 2(3), 2005) | Project Euclid im/1150474883 | projecteuclid.org …/im/1150474883.full (Incapsula bot wall); pages.di.unipi.it/delcorso/cur.html (no PDF) | Gauss–Seidel and block iteration counts with reordering: the most valuable missing convergence source | the block Gauss–Seidel experiment's prior (weakly) |
| Zhang, Qin, Zhang, Liu, HisOrder (FCPC'25) | 10.1145/3711708.3723445 | https://dl.acm.org/doi/pdf/10.1145/3711708.3723445 | BFS-aware ordering (r5) | nothing |
| Loukil, Sfaxi, Robbana, Scaling down to scale up (Computing 2025) | 10.1007/s00607-025-01510-2 | OpenAlex: closed, no open copy | the only reproduction-style single-machine framework benchmark found (anti-echo-chamber check) | nothing |

### 3. Kernel frontier sources (priority: low unless noted)

| Work | DOI | URLs tried | Part missing | Blocks |
|---|---|---|---|---|
| Chen, Chung, Rebo (IPDPS'26) | 10.1109/IPDPS65963.2026.00088 | IEEE CSDL (paywall); yuang-chen.github.io; arXiv | baselines, machine | the PageRank frontier check (medium) |
| FCPC'25 papers (7, e.g. cache-optimized BFS) | 10.1145/3711708.3723443 – 3723452 | ACM DL (403) | full texts | nothing likely |
| Montresor et al., TPDS journal version | 10.1109/TPDS.2012.124 | IEEE (paywall); arXiv 1103.5320 (6-page version read) | journal extensions | nothing |
| Algorithm 1037, final ACM version | 10.1145/3577195 | https://dl.acm.org/doi/pdf/10.1145/3577195 (403); the 2022 preprint read | differences from the preprint, if any | nothing |
| Hu, Li, Du, Ji, Adaptive optimizations for parallel SSSP (FCPC'25) | 10.1145/3711708.3723450 | https://dl.acm.org/doi/pdf/10.1145/3711708.3723450 | full text | the SSSP frontier check (low) |
| Borassi, Natale, KADABRA (ACM JEA 2019) | 10.1145/3284359 | https://dl.acm.org/doi/pdf/10.1145/3284359 | journal extensions (arXiv v4 read) | nothing |
| Yang et al., Oasis extension (ACM TOS 2026) | 10.1145/3813113 | https://dl.acm.org/doi/pdf/10.1145/3813113 | extensions (FAST'25 read) | nothing |
| HoneyComb parallel WCOJ (SIGMOD'25) | 10.1145/3725307 | https://dl.acm.org/doi/pdf/10.1145/3725307 | full text | nothing |

### Added 2026-11-30 (citation-graph triage)

Each was searched at the DOI page, arXiv (export API, title words) and the open-access
column of the citation-graph TSV; none has an open copy there.

| Priority | Title | Authors, year, venue | DOI and URLs | Why it matters; part missing; decision it blocks |
|---|---|---|---|---|
| high | Accelerating SpMV for Scale-Free Graphs with Optimized Bins | ICDE 2024 | 10.1109/ICDE60146.2024.00190; https://doi.org/10.1109/ICDE60146.2024.00190 | A binning SpMV newer than propagation blocking and PCPM; whole paper; the arm list and the kill threshold of P1 |
| medium | Speeding Up SpMV for Power-Law Graph Analytics by Enhancing Locality & Vectorization | SC 2020 | 10.1109/SC41405.2020.00090; https://doi.org/10.1109/SC41405.2020.00090 | Locality plus SIMD for pull SpMV; whole paper; P1 arms |
| medium | Thrifty Label Propagation: Fast Connected Components for Skewed-Degree Graphs | Koohi Esfahani, Kilpatrick, Vandierendonck, Cluster 2021 | 10.1109/CLUSTER48925.2021.00042; https://pure.qub.ac.uk/en/publications/e1058742-5117-4ad8-85d2-2d12e274f1ce (Cloudflare) | Claims faster WCC than Afforest on skewed graphs; Tables of the evaluation; the WCC row of synthesis § 2 |
| medium | Connectivity-Aware Link Analysis for Skewed Graphs | ICPP 2023 | 10.1145/3605573.3605579; https://dl.acm.org/doi/pdf/10.1145/3605573.3605579 | PageRank on skewed graphs from the iHTL group; whole paper; P1 arms |
| low | The Implications of Page Size Management on Graph Analytics | IISWC 2022 | 10.1109/IISWC55918.2022.00026; https://doi.org/10.1109/IISWC55918.2022.00026 | THP vs explicit huge pages on graph kernels; whole paper; P4 (prior already set by beamer-2015-locality) |

## r3-communities

Sources not obtained after a real search. The ACM Digital Library is open access but
answers HTTP 403 to scripts; the owner can download these from a browser.

| # | title | authors | year | DOI | where it can be downloaded | priority | why it matters | part missing | where searched | decision it blocks |
|---|---|---|---|---|---|---|---|---|---|---|
| 3 | Parallel Louvain Algorithms with Convergence Guarantee | Jason Niu, M. Yusuf Özkaya, Ahmet Erdem Sarıyüce, Ümit V. Çatalyürek | 2026 (IPDPS '26, pp. 73–86) | 10.1109/IPDPS65963.2026.00019 | https://doi.org/10.1109/IPDPS65963.2026.00019 (IEEE Xplore); dblp lists an "unpaywalled version": https://dblp.org/rec/conf/ipps/NiuOSC26 ; authors' pages https://faculty.cc.gatech.edu/~umit/publications.html , http://tda.gatech.edu/publications (both timed out to a script) | medium | the only parallel Louvain with a convergence proof; our coarse levels end at the iteration cap (m1-04 finding 5); "community versioning" may be the principled fix — or may not be deterministic | whole text | Semantic Scholar API (openAccessPdf CLOSED), arXiv API (no preprint), web search, author pages (timeout) | whether a convergence-guaranteed local moving replaces the iteration cap on coarse levels (m4-01, E1) |
| 4 | C++ vs. Rust for Shared-Memory Community Detection with the Leiden Algorithm | (UiB master's thesis) | 2025 | none; NVA 0198f10e9074-ec51bf72-454e-44d0-a51a-24c6c14c6baf | https://bora.uib.no/bora-xmlui/bitstream/handle/11250/3207862/70076523.pdf?sequence=-1&isAllowed=y ; https://nva.sikt.no/registration/0198f10e9074-ec51bf72-454e-44d0-a51a-24c6c14c6baf | low | a Rust/Rayon parallel Leiden measured against C++/OpenMP; architecture comparison for r11 and our crate | whole text | the BORA link returned an HTML page to curl; web search | none directly (evidence for Rust-vs-C++ cost claims) |

## r4-maps

Each row: what, where it can be downloaded, priority, why it matters, the part missing,
where we searched (2026-11-30), and the decision it blocks. The owner can supply these.

| # | Source | Download URLs | Priority | Why it matters / part missing | Searched | Blocks |
|---|---|---|---|---|---|---|
| M3 | Fangyan Zhang, PhD thesis (Big Graph Surfer and distributed graph sampling), Mississippi State University | https://scholarsjunction.msstate.edu/td/2923/ ; https://scholarsjunction.msstate.edu/cgi/viewcontent.cgi?article=3922&context=td (Cloudflare challenge) | medium | Sampling benchmark and BGS design; full text | landing page read (abstract) | same as M2; sampling as an overview strategy |
| M13 | Tory, Sprague, Wu, So, Munzner, "Spatialization Design: Comparing Points and Landscapes", IEEE TVCG 13(6) 2007, DOI 10.1109/TVCG.2007.70596 | https://doi.org/10.1109/TVCG.2007.70596 (IEEE Xplore) | high | The one controlled study of points vs filled regions (landscapes) for spatializations; hograefer-2020-maplike (r10) reports area-based imitation worse than points for some tasks. It decides whether a "cells" style misleads more than discs and points | Unpaywall (is_oa false), OpenAlex (no OA location), two guessed UBC URLs (HTML), 2026-11-30 | the cells-vs-discs reading claim in § 10 of the synthesis (now argued from design papers and r10 evidence) |
| M14 | Tory, Swindells, Dreezer, "Comparing Dot and Landscape Spatializations for Visual Memory Differences", IEEE TVCG 15(6) 2009, DOI 10.1109/TVCG.2009.127 | https://doi.org/10.1109/TVCG.2009.127 | medium | Memory effect of filled regions vs dots; tests the "maps are memorable" claim behind map-like designs | Unpaywall (is_oa false), OpenAlex, 2026-11-30 | wording on memorability (m5-12, docs) |
| M15 | McGuffin, Robert, "Quantifying the Space-Efficiency of 2D Graphical Representations of Trees", Information Visualization 9(2) 2010, DOI 10.1057/ivs.2009.4 | https://doi.org/10.1057/ivs.2009.4 ; author site michaelmcguffin.com (guessed PDF URL returned HTML) | medium | Measures the space efficiency of nested circles against treemaps and other tree drawings; quoted by goertler-2018 for "a perfect partition might not be ideal" | Unpaywall (is_oa false), OpenAlex, one guessed author URL, 2026-11-30 | the disc-area arithmetic's comparison with published numbers |
| M17 | Pang, Biuk-Aghai, Yang, "What makes you think this is a map? Suggestions for creating map-like visualisations", VINCI 2016, DOI 10.1145/2968220.2968239 | https://dl.acm.org/doi/pdf/10.1145/2968220.2968239 | low | Which visual features make users treat a view as a map (and so apply map-reading rules) | cited by pang-2019-mapsvstreemaps; not searched further | none (wording) |
| M18 | Wu, Nöllenburg, Viola, "Multi-Level Area Balancing of Clustered Graphs", IEEE TVCG 28(7) 2022 (online 2020), DOI 10.1109/TVCG.2020.3038154 | https://ieeexplore.ieee.org/ielx7/2945/9782589/09262073.pdf (CC BY; returns HTML to scripts); http://hdl.handle.net/10754/666110 (KAUST repository, timed out) | medium | Area allocation for nested clusters in a node-link layout: the § 10 takeaway 3 question (more node area inside the bubble style) | OpenAlex locations, Semantic Scholar, arXiv title search, 2026-11-30 | m5-01 tuning of region area |

## r5-storage

Each entry: what, where it can be downloaded, priority, why it matters, the part missing,
where we searched, the decision it blocks. The owner can download ACM and IEEE papers
from a browser; scripts get HTTP 403 there.

| # | Work | DOI and URLs | Priority | Why it matters, part missing | Searched | Blocks |
|---|---|---|---|---|---|---|
| 2 | Cologni, Vigna, "Fast, parallel, and scalable differential graph compression", WAW 2026, LNCS pp. 97–111 | 10.1007/978-3-032-27193-8_7; https://link.springer.com/chapter/10.1007/978-3-032-27193-8_7 (paywall); https://hdl.handle.net/10278/5122651 (preprint, embargoed to 2027-06-30) | medium | the only numbers for BvCompZ, π codes and the hybrid Huffman on non-web graphs, and their random access; whole text | arXiv, Vigna's page, unimi AIR, IRIS unive, Unpaywall, Semantic Scholar, OpenAlex (429), web search | a webgraph-rs import path or compact tier (m2-15, m2-20); not the default codec |
| 6 | Barik et al., vertex reordering empirical evaluation, IISWC 2020 | 10.1109/IISWC50251.2020.00031; OSTI 1755111 (no full text) | low | the whole paper | OSTI, WSU and PNNL pages, Semantic Scholar | nothing directly |

| # | Work | DOI and URLs | Priority | Why it matters, part missing | Searched | Blocks |
|---|---|---|---|---|---|---|
| 11 | Wheatman, Burns, Xu, "Batch-parallel CSR", HPEC 2024 | 10.1109/HPEC62836.2024.10938461 (IEEE) | medium | batch updates on a CSR; whole text | Semantic Scholar (closed), Crossref | the merge cost of segments for m9-04 |

## r6-systems

Searched on 2026-11-30: DOI page, OpenAlex (open-access status and locations), arXiv
title search through the web tool. The ACM Digital Library returns an HTML challenge to
scripts, so these need the owner's browser.

| Title | Authors, year | DOI | Download URLs | Priority | Why it matters | Part missing | Decision it blocks |
|---|---|---|---|---|---|---|---|
| Algorithm 1000: SuiteSparse:GraphBLAS: Graph Algorithms in the Language of Sparse Linear Algebra | Timothy A. Davis, 2019, ACM TOMS 45(4) | 10.1145/3322125 | https://dl.acm.org/doi/pdf/10.1145/3322125 (OpenAlex: open access, "bronze"; no repository copy) | low | the design of the GraphBLAS formats and the determinism statements the LAGraph card relies on | whole paper | none now; the user guide (local copy) covers the same facts. Needed only if r2 adopts format switching by density |
| Algorithm 1037: SuiteSparse:GraphBLAS: Parallel Graph Algorithms in the Language of Sparse Linear Algebra | Timothy A. Davis, 2023, ACM TOMS 49(3) | 10.1145/3577195 | https://dl.acm.org/doi/pdf/10.1145/3577195 (OpenAlex: open access, "bronze"; no repository copy) | medium | the parallel and JIT design; the reference behind the LAGraph Graphalytics baseline (S14) | whole paper | the LAGraph baseline's expected behaviour on S and M classes (m8-11); also requested by r2 in the handoff |
| Fast, Parallel, and Scalable Differential Graph Compression | Cologni, Vigna, 2026, WAW 2026, LNCS 16630:97-111 | 10.1007/978-3-032-27193-8_7 | https://link.springer.com/chapter/10.1007/978-3-032-27193-8_7 (paywalled); no arXiv copy by title or author (arXiv API, 2026-11-30) | medium | newest random-access numbers for BV-family formats against Zuckerli | whole paper | ADR 0004 point-query question (m7-08); also r5 |
| Partitioned Elias-Fano Indexes | Ottaviano, Venturini, 2014, SIGIR | 10.1145/2600428.2609615 | https://dl.acm.org/doi/pdf/10.1145/2600428.2609615 | low | partitioned EF access costs; used through pibiri-2021 meanwhile | whole paper | none now; m7-08 if the offsets tier is rejected |
| Scaling down to scale up: benchmarking single-machine graph processing frameworks in a hardware-constrained environment | Mariem Loukil, Lilia Sfaxi, Riadh Robbana, 2025, Computing (Springer) | 10.1007/s00607-025-01510-2 | https://link.springer.com/content/pdf/10.1007/s00607-025-01510-2.pdf (OpenAlex 2026-11-30: closed, no repository copy); already listed in /home/tux/graphlab/review-2026-12/owner-downloads.tsv | medium | an independent comparison of single-machine frameworks under small memory, the only one found; would add a non-vendor row to the matrix | whole paper | E-r6-4 design (capacity under a budget); README competitor claims |

Not missing but not reachable on 2026-11-30 (DNS failure, to retry): the LadybugDB blog
post "Ladybug flying solo" (https://blog.ladybugdb.com/post/ladybug-flying-solo/) and
the docs page https://docs.ladybugdb.com/import/icebug/. The repository docs used instead
cover the same mechanisms.

## r7-trust

Each source stayed closed after a real search (DOI page, arXiv, authors' pages,
institutional repositories, OpenAlex/Unpaywall where the budget allowed, Semantic Scholar).
HAL (`hal.science` and its portals) and the ACM Digital Library answer scripts with an
anti-bot page or HTTP 403; the owner can download from a browser.

| Priority | Title | Authors, year | DOI | Download URLs | Why it matters | Part missing | Searched | Decision it blocks |
|---|---|---|---|---|---|---|---|---|
| medium | Automatic Detection of Performance Bugs in Database Systems using Equivalent Queries (AMOEBA) | Liu, Zhou, Arulraj, Orso, 2022 (ICSE) | 10.1145/3510003.3510093 | https://dl.acm.org/doi/pdf/10.1145/3510003.3510093 | Metamorphic performance testing, the run-time counterpart of CERT's estimate-only check; its false-positive rate is quoted only second-hand (CERT: 6 of 25 confirmed) | whole paper | DOI page, arXiv (no version), jarulraj.github.io and faculty.cc.gatech.edu/~jarulraj, cc.gatech.edu/~orso, Semantic Scholar (openAccessPdf: closed) | whether a run-time "budget monotonicity" test (measured, not estimated) is worth its noise |
| low | A Note on Performance Profiles for Benchmarking Software | Gould, Scott, 2016 (ACM TOMS 43(2)) | 10.1145/2950048 | https://dl.acm.org/doi/pdf/10.1145/2950048 | The known critique of performance profiles (the curves change when a solver is added); needed before m8-03 adopts profiles | whole paper | ACM (403 to scripts), STFC ePubs guessed URL (HTML), no arXiv | the wording of the aggregation rule in m8-03 (profiles beside per-case ratios) |
| low | How not to lie with statistics: the correct way to summarize benchmark results | Fleming, Wallace, 1986 (CACM 29(3)) | 10.1145/5666.5673 | https://dl.acm.org/doi/pdf/10.1145/5666.5673 | The classic argument for the geometric mean of normalized ratios, cited by m8-03 rule 8 through van der Kouwe and Hoefler | whole paper | ACM only (no open copy known) | none (the rule is already supported by Hoefler and Belli's rule 4) |
| low | RAPL in Action: Experiences in Using RAPL for Power Measurements | Khan, Hirki, Niemi, Nurminen, Ou, 2018 (ACM TOMPECS 3(2)) | 10.1145/3177754 | https://dl.acm.org/doi/pdf/10.1145/3177754 ; http://hdl.handle.net/10138/321707 (HELDA, anti-bot page) | The standard RAPL validation study (Intel only); background for m9-17 | whole paper | ACM (403), HELDA (anti-bot), paperity (Cloudflare), Aalto repositories (record only) | none (Intel only; our host is AMD) |

## r8-scale

| Priority | Title | Authors, year | DOI | URLs | Why it matters | Part missing | Searched | Decision blocked |
|---|---|---|---|---|---|---|---|---|
| medium | Efficient computation of PageRank | Taher H. Haveliwala, 1999 | none (Stanford TR 1999-31) | http://ilpubs.stanford.edu:8090/386/1/1999-31.pdf (HTTP 500 on 2026-11-30); http://infolab.stanford.edu/~taherh/papers/efficient-pr.pdf ; https://courses.cs.washington.edu/courses/cse454/15au/papers/fast-pagerank.pdf | the scheme the m9-07 note proposes; its own timings | whole report (read through Chen et al.) | direct fetch ×4, web search | none (the cost formula is known); confirms numbers |
| medium | Software Heritage graph dataset documentation | Software Heritage | none | https://docs.softwareheritage.org/devel/swh-dataset/graph/dataset.html ; https://datasets.softwareheritage.org/graphs/compressed/ | node/edge counts, BV graph size, licence of the m9-07 real acceptance graph | the primary page (anti-bot wall; not bypassed) | WebFetch ×2 | m9-07 acceptance graph choice (needs size and licence) |
| low | MMap: Fast billion-scale graph computation on a PC via memory mapping | Zhiyuan Lin, Minsuk Kahng, Kaeser Md. Sabrin, Duen Horng Chau, Ho Lee, U Kang, 2014 | 10.1109/bigdata.2014.7004226 (Crossref) | https://ieeexplore.ieee.org/document/7004226 ; author pages at Georgia Tech (poloclub.github.io returned 404) | the pro-mmap view, against DFOGraph's thrash result (L6) | whole paper | arXiv title search, poloclub.github.io | none blocked; anti-echo check of L6 |

## r9-dynamic

Sources not obtained after a real search. Legal sources only. The owner can supply them.

| Priority | Title | Authors, year | DOI | Where it may be downloaded | Why it matters | Part missing | Where searched | Decision it blocks |
|---|---|---|---|---|---|---|---|---|
| medium | Enabling Efficient Update on Rule-Based Compressed Graph | 2026 | 10.1145/3786646 | https://dl.acm.org/doi/pdf/10.1145/3786646 | Updates on grammar-compressed graphs (CompressGraph); shared with r5 | whole | S2, arXiv | Whether a compressed static base can take in-place updates (alternative to runs) |
| low | ImmortalGraph: A System for Storage and Analysis of Temporal Graphs | authors per the DOI record, 2015 | (TOS 2015) | ACM DL | Journal version of Chronos | whole | S2 | None (Chronos carded) |
| low | iTurboGraph: Scaling and Automating Incremental Graph Analytics | 2021 | (SIGMOD 2021) | ACM DL | Disk-based incremental analytics | whole | S2 | None decisive |
| medium | Naiad: a timely dataflow system (OpenAlex lists https://dl.acm.org/ft_gateway.cfm?id=2522738&type=pdf as open access, 2026-11-30; ACM blocks scripts) | Murray, McSherry, Isaacs, Isard, Barham, Abadi, 2013 | 10.1145/2517349.2522738 | https://dl.acm.org/doi/pdf/10.1145/2517349.2522738; Microsoft Research publication page | Timely dataflow semantics behind differential dataflow and Graphsurge | whole | Microsoft and CMU URLs (HTML only), ACM (scripts blocked) | None decisive (differential dataflow carded) |
| low | Compact Data Structures for Temporal Graphs | (DCC 2013) | 10.1109/dcc.2013.59 | IEEE Xplore | Compressed temporal adjacency (adjacent community; r5) | whole | Unpaywall (not OA) | Whether a time-sorted event layer can be compressed below 4 bytes per event |
| low | Data structures for temporal graphs based on compact sequence representations | (Information Systems 2015) | 10.1016/j.is.2015.02.002 | ScienceDirect | Same line as above | whole | Unpaywall (not OA) | Same as above |
| low | Characterizing History Independent Data Structures | (Algorithmica 2005) | 10.1007/s00453-004-1140-z | Springer | Theory of history independence | whole | Unpaywall (not OA) | None (Naor & Teague carded) |
| high | Postmortem Computation of Pagerank on Temporal Graphs | (ICPP 2022; authors per the DOI record) | 10.1145/3545008.3545055 | https://dl.acm.org/doi/pdf/10.1145/3545008.3545055 (open access; scripts blocked) | PageRank at many time points of a temporal event database: the closest work to m7-05's k-time-point PageRank | whole | Unpaywall (ACM OA link only) | The design of batched time points for PageRank (synthesis § 6) |
| medium | TeGraph: A Novel General-Purpose Temporal Graph Computing Engine | (ICDE 2022) | 10.1109/icde53745.2022.00048 | IEEE Xplore | General temporal path engine | whole | Unpaywall (not OA) | Temporal path semantics in m7-05's design note |
