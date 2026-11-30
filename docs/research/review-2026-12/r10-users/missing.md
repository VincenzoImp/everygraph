# r10-users: missing sources

Sources not obtained after a real search. The owner can supply them. Each block gives the
URLs, the priority, why it matters, the part missing, where we searched and the decision it
blocks.

**Summary.** 19 sources listed: 3 high, 7 medium, 9 low priority; three were closed by the owner's downloads (late papers f: AlKadi, Chundury, the Abowd abstract). The ACM Digital Library,
IEEE Xplore, Springer and some university sites answer scripts with bot walls; they were not
bypassed. The five that matter most:

1. AlKadi et al. 2022 — **closed** (late papers f), read in full.
2. Card, Moran, Newell 1980, "The keystroke-level model …" (CACM, 10.1145/358886.358895) —
   high; m5-06 and m7-10 count time with its operator table, unchecked.
3. Fabrikant, Montello 2008, "The effect of instructions on distance and similarity
   judgements in information spatializations" (IJGIS) — high; tests whether a caption fixes
   the distance reading (m5-12).
4. Vigo, Brown, Conway 2013, "Benchmarking web accessibility evaluation tools" (W4A,
   10.1145/2461121.2461124) — medium; the academic counterpart of Deque's coverage figures.
5. Faulkner 2003, "Beyond the five-user assumption" (BRMIC, 10.3758/BF03195514) — medium;
   still abstract-only after two reviews.

## Cluster `main`

### Compiler Error Messages Considered Unhelpful: The Landscape of Text-Based Programming Error Message Research
- Authors: Brett A. Becker, Paul Denny, Raymond Pettit, et al. (ITiCSE Working Group). Year: 2019. DOI: 10.1145/3344429.3372508
- URLs: https://dl.acm.org/doi/pdf/10.1145/3344429.3372508 ; https://www.researchgate.net/publication/339039595
- Priority: low
- Why it matters: the guideline list behind `docs/ux-contract.md` § 6 (errors). The guidelines were read through a secondary source that quotes them (WG21 P2429R0); the evidence class of each guideline (historical, anecdotal, empirical) is only in the original.
- Part missing: the whole report (§ guidelines and their evidence classes).
- Where searched: Unpaywall (not OA), Semantic Scholar page, web search, the first author's site (brettbecker.com answers HTTP 406 to scripts: not bypassed), ResearchGate (login wall: not used).
- Decision it blocks: none (§ 6 already meets the quoted guidelines; card becker-2019-errormessages).

### Approaches for diagrams accessibility for blind people: a systematic review
- Authors: Torres, Barwaldt. Year: 2019. DOI: 10.1109/FIE43999.2019.9028522
- URLs: https://ieeexplore.ieee.org/document/9028522
- Priority: low
- Why it matters: named as a gap by the earlier review (`sota-human-factors.md` § 1); a systematic review of diagram accessibility approaches.
- Part missing: whole text.
- Where searched: Unpaywall (not OA), OpenAlex (before the budget ran out: no OA location), web search.
- Decision it blocks: none; m5-16's design rests on zong-2022-screenreader, zhao-2024-tada, yang-2020-tactilenetwork and ducasse-2018-interactivemaps, which were read.

## Cluster `tasks`

### Understanding Barriers to Network Exploration with Visualization: A Report from the Trenches
- **Closed (late papers f, 2026-11-30):** owner download, read in full; see the card.
- Authors: Mashael AlKadi, Vanessa Serrano, James Scott-Brown, Catherine Plaisant, Jean-Daniel Fekete, Uta Hinrichs, Benjamin Bach
- Year: 2022 online; IEEE TVCG 29(1), 2023 (VIS 2022)
- DOI: 10.1109/TVCG.2022.3209487
- Download URLs: https://inria.hal.science/hal-03738500v1/file/Understanding_Vistorian_Users_VIS_2022.pdf (HAL, author copy) ; https://www.research.ed.ac.uk/files/295185672/Understanding_Vistorian_Users_VIS_2022_7_.pdf (Edinburgh Research Explorer, CC BY per Semantic Scholar) ; https://doi.org/10.1109/TVCG.2022.3209487 (IEEE Xplore)
- Priority: high
- Why it matters: the only observation study of network-visualization analysts on the list; the earlier review (H10) and m5-12 rely on its abstract
- Part missing: full text (participants, stages, barrier models, numbers)
- Searched: OpenAlex locations; Semantic Scholar API (abstract only); HAL (Anubis anti-bot wall, also via WebFetch); Edinburgh Pure (page fine, file behind a Cloudflare challenge); web search (ResearchGate: no full text); arXiv (no copy)
- Decision it blocks: how much guidance (goal page, tours) the viewer needs, and for whom (novice or expert); m5-12 "questions to ask of this map" scope
- Card: alkadi-2022-barriers (read: abstract)

### Low-level components of analytic activity in information visualization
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

## Cluster `tools`

No missing sources in cluster tools: every assigned work and every addition was read from a legal copy.

## Cluster `misreading`

### Fabrikant & Montello 2008, "The effect of instructions on distance and similarity judgements in information spatializations"
- Journal: International Journal of Geographical Information Science 22(4), 463–478. DOI: not verified (Crossref lookup not run; find via the title).
- URLs: https://user.geo.uzh.ch/sfabri/pubs/fabrikant_montello_ijgis08.pdf (PDF is password-protected); Taylor & Francis page via the DOI.
- Priority: high.
- Why: the only direct test found of whether telling viewers what distance means changes the distance–similarity reading — exactly what the m5-12 caption assumes.
- Missing: whole text.
- Searched: author's /pubs/ directory; WebSearch result list. OpenAlex and Semantic Scholar unavailable (rate limits).
- Blocks: whether a caption alone is expected to correct the "near = related" reading, or whether the map must change.

### Blythe, McGrath, Krackhardt 1996, "The effect of graph layout on inference from social network data"
- **Closed 2026-11-30:** owner download; read in full (card blythe-1996-layout).
- GD'95, LNCS 1027, 40–51. DOI 10.1007/BFb0021789 (the brief's 10.1007/BFb0021784 is a different chapter).
- URLs: https://link.springer.com/content/pdf/10.1007/BFb0021789.pdf (S2 says "bronze"; the request redirects to a Springer login/cookie endpoint, not used); ResearchGate 30508328.
- Priority: low (superseded by the journal version, mcgrath-1997-spatial, read in full).
- Searched: OpenAlex, Crossref, Semantic Scholar, Springer, ISI page of J. Blythe.
- Blocks: nothing.

### Purchase 1997, "Which aesthetic has the greatest effect on human understanding?"
- **Closed 2026-11-30:** owner download; read in full (card purchase-1997-aesthetic).
- GD'97, LNCS 1353, 248–261. DOI 10.1007/3-540-63938-1_67.
- URLs: https://link.springer.com/content/pdf/10.1007/3-540-63938-1_67.pdf (login redirect); https://eprints.gla.ac.uk/35804/ (abstract only, "full text not currently available").
- Priority: low.
- Missing: whole text (only the abstract read).
- Searched: Springer, Glasgow Enlighten, Monash research portal, WebSearch.
- Blocks: nothing for this cluster (edge-crossing aesthetics are r4-maps' ground).

### Tory, Swindells, Dreezer 2009, "Comparing dot and landscape spatializations for visual memory differences" (TVCG 15(6))
- DOI: not verified. Priority: medium. Why: a negative result for map-like (landscape) displays on memory, cited in hograefer-2020-maplike §5.3. Searched: not yet (time). Blocks: strength of any "maps are memorable" claim.

## Cluster `nonvisual`

### Towards Understanding Sensory Substitution for Accessible Visualization: An Interview Study
- **Closed (late papers f, 2026-11-30):** owner download, read in full; see the card.
- Authors: Pramod Chundury, Biswaksen Patnaik, Yasmin Reyazuddin, Christine Tang, Jonathan Lazar, Niklas Elmqvist
- Year: 2022 (IEEE TVCG 28(1):1084-1094, VIS 2021)
- DOI: 10.1109/TVCG.2021.3114829
- Download URLs: https://doi.org/10.1109/TVCG.2021.3114829 (resolves to the IEEE Xplore page) ; PubMed 34587061 (https://pubmed.ncbi.nlm.nih.gov/34587061/)
- Priority: medium
- Why it matters: interview study (10 blind O&M experts) on sound and touch for spatial layouts; motivates a sonification or touch channel for the map
- Part missing: full text (themes, guidelines, any counts)
- Searched: OpenAlex locations, Unpaywall, Europe PMC (subscription only), pure.au.dk portal (no file), ca3.dk publication page, Patnaik's site, web search, Semantic Scholar API (openAccessPdf empty), arXiv export API title search (no hit)
- Decision it blocks: none now; a future sound or touch channel for m5-16. Does not block the ARIA-tree choice
- Card: chundury-2022-sensory (read: abstract)

## Cluster `a11y`

### Benchmarking web accessibility evaluation tools: measuring the harm of sole reliance on automated tests
- Authors: Markel Vigo, Justin Brown, Vivienne Conway. Year: 2013. DOI: 10.1145/2461121.2461124 (W4A '13).
- URLs: https://dl.acm.org/doi/pdf/10.1145/2461121.2461124 ; https://www.researchgate.net/publication/262352732 (author upload; anti-bot site, not fetched)
- Priority: medium.
- Why it matters: the academic measurement of coverage (<= 50% of WCAG 2.0 SC), completeness (14-38%) and correctness (66-71%) of six tools against experts. Independent of Deque.
- Part missing: whole text (method, expert ground truth, per-tool tables).
- Searched: Unpaywall (closed), OpenAlex (closed, no repository full text), Semantic Scholar (429, then no PDF), ECU repository ro.ecu.edu.au/ecuworks2013/236 (metadata and abstract only), web search for Manchester repository and author pages (none), ACM DL (bot wall).
- Decision it blocks: none on its own; it would sharpen the m5-11 claim wording (card vigo-2013-benchmarking).

### How People with Low Vision Access Computing Devices: Understanding Challenges and Opportunities
- Authors: Sarit Felicia Anais Szpiro, Shafeka Hashash, Yuhang Zhao, Shiri Azenkot. Year: 2016. DOI: 10.1145/2982142.2982168 (ASSETS '16).
- URLs: https://dl.acm.org/doi/pdf/10.1145/2982142.2982168
- Priority: low (wang-2024-lowvision and sechayk-2026-oncursor, read in full, carry the chart-specific evidence).
- Why it matters: foundational observation of 11 low-vision users with magnifiers.
- Part missing: whole text.
- Searched: Unpaywall, OpenAlex (closed), Semantic Scholar (closed, abstract elided), web search x2, AmpliLab Haifa publications page (links to ACM only), Haifa CRIS (metadata), Yuhang Zhao's Wisconsin pages (no copy found).
- Decision it blocks: none.

### Accessible Visualization: Design Space, Opportunities, and Challenges
- Authors: Nam Wook Kim, Shakila Cherise Joyner, Amalia Riegelhuth, Yea-Seul Kim. Year: 2021. DOI: 10.1111/cgf.14298 (EuroVis 2021, CGF 40(3) 173-188).
- URLs: https://diglib.eg.org/items/5ebb6c6f-3c48-4ac9-84c9-6a74864706b9 (file v40i3pp173-188.pdf behind a DSpace login); https://onlinelibrary.wiley.com/doi/abs/10.1111/cgf.14298
- Priority: low.
- Why it matters: survey and design space of visualization accessibility (visual disabilities).
- Part missing: whole text.
- Searched: Unpaywall (closed), OpenAlex (closed), Semantic Scholar (abstract only), EG Digital Library (login page returned), web search x2 (no author copy; BC faculty page lists it without PDF).
- Decision it blocks: none.

## Cluster `provenance`

### NetworkCanvas: Supporting Progressive Network Visualization Exploration via Adaptive Recommendations
- Authors: not verified (Crossref record not fetched); year 2026 (CHI 2026, per the DOI prefix)
- DOI: 10.1145/3772318.3791211
- URLs: https://dl.acm.org/doi/10.1145/3772318.3791211 ; https://dl.acm.org/doi/pdf/10.1145/3772318.3791211
- Priority: medium
- Why it matters: the only 2020-2026 network-exploration tool found with a provenance tree of exploration branches; it may report whether analysts of networks used the history.
- Part missing: everything (no open copy found).
- Where searched: web search (search 13), arXiv API title search (0 hits). ACM DL not tried (bot wall).
- Decision it blocks: none in 0.1; informs m9-06 ("project files remembering views and annotations").

## Cluster `privacy`

### Towards identity anonymization on graphs (SIGMOD 2008 original)
- Authors: Kun Liu, Evimaria Terzi. Year: 2008. DOI: 10.1145/1376616.1376629
- URLs: https://dl.acm.org/doi/pdf/10.1145/1376616.1376629 ; https://dl.acm.org/doi/10.1145/1376616.1376629
- Priority: low
- Why it matters: original statement of k-degree anonymity; the extended book chapter (Clarkson, Liu, Terzi 2010, open on Terzi's page) was read instead and covers the same algorithms.
- Part missing: the SIGMOD text and its own experiments (the chapter's experiments were read).
- Where searched: OpenAlex (no OA location), Semantic Scholar (CLOSED), Unpaywall (is_oa false), Terzi's BU page (cs-people.bu.edu/evimaria/papers/sigmod08.pdf and www.cs.bu.edu path: not a PDF), web search.
- Decision it blocks: none (card liu-2008-identity written from the chapter).

### The U.S. Census Bureau adopts differential privacy (KDD 2018, 1-page abstract)
- **Closed (late papers f, 2026-11-30):** owner download, read in full; see the card.
- Author: John M. Abowd. Year: 2018. DOI: 10.1145/3219819.3226070
- URLs: https://dl.acm.org/doi/pdf/10.1145/3219819.3226070
- Priority: low
- Why it matters: the ACM item is a one-page abstract of the talk; the full talk slides (Cornell eCommons, hdl 1813/60392) were read.
- Part missing: the 1-page abstract text.
- Where searched: OpenAlex locations (eCommons slides only), Crossref, eCommons item page.
- Decision it blocks: none.

## Cluster `llmgraphs`



## Cluster `evalmethods`

### Card, Moran, Newell 1980 — The keystroke-level model for user performance time with interactive systems
- Authors: Stuart K. Card, Thomas P. Moran, Allen Newell. Year: 1980. DOI: 10.1145/358886.358895 (CACM 23(7), 396–410)
- URLs: https://dl.acm.org/doi/pdf/10.1145/358886.358895 (ACM marks it open; Unpaywall publisher/publishedVersion); https://dl.acm.org/doi/10.1145/358886.358895; tech report Xerox PARC SSL-79-1 (1979)
- Priority: high
- Why: m5-06 counts session time "at the operator times of the keystroke-level model"; the operator table, the M-placement rules and the stated scope (expert, error-free) must be quoted from the source.
- Part missing: whole text (operator table, heuristics for M, validation section).
- Searched: Unpaywall, Semantic Scholar (openAccessPdf = ACM), Crossref, web search (author pages: none), ACM DL (bot page to curl, 403 to WebFetch). A Wayback copy exists but fetching it was refused by this session's permission classifier.
- Blocks: the wording of m5-06's time measure and of m7-10's "first map under five minutes".

### Nielsen, Landauer 1993 — A mathematical model of the finding of usability problems
- DOI: 10.1145/169059.169166 (INTERCHI '93, pp. 206–213)
- URLs: https://dl.acm.org/doi/pdf/10.1145/169059.169166 (ACM open per Unpaywall)
- Priority: medium
- Why: source of the "about five users" model; values of p per study and the cost-benefit optimum.
- Part missing: whole text (Tables of the 11 studies, fitted λ/p).
- Searched: Unpaywall, Semantic Scholar, Crossref, web search (ACM DL, DeepDyve preview, Scribd upload not used), ACM DL blocked to scripts.
- Blocks: any number of sessions justified by problem discovery (m5-06, m8-08).

### Faulkner 2003 — Beyond the five-user assumption
- DOI: 10.3758/BF03195514 (Behavior Research Methods, Instruments, & Computers 35(3), 379–383)
- URLs: https://link.springer.com/content/pdf/10.3758/BF03195514.pdf (free per Springer metadata and Europe PMC); https://link.springer.com/article/10.3758/BF03195514; https://paperity.org/p/19095147/
- Priority: medium
- Why: the only empirical resampling of problem discovery by n with a large pool (60 users); method and means needed beyond the abstract.
- Part missing: whole text (abstract read via Europe PMC).
- Searched: Unpaywall, Europe PMC (PMID 14587545, no PMC copy), Semantic Scholar, Springer (anti-bot "Client Challenge"), Paperity (Cloudflare), web search.
- Blocks: nothing on its own (the plan's numbers do not depend on it); strengthens the "5 sessions are formative" wording.

### Forsell, Johansson 2010 — An heuristic set for evaluation in information visualization
- DOI: 10.1145/1842993.1843029 (AVI 2010, pp. 199–206)
- URLs: https://dl.acm.org/doi/abs/10.1145/1842993.1843029; https://www.researchgate.net/publication/220944700 (login)
- Priority: medium
- Why: candidate vis-specific heuristic set to use beside or instead of Nielsen's ten in m5-06.
- Part missing: whole text (the ten heuristics, method, ratings).
- Searched: Unpaywall (none), Semantic Scholar (no openAccessPdf), Crossref, web search, DiVA (no record found), Wayback (no snapshot of the PDF).
- Blocks: the choice of heuristic set in m5-06 / DECISIONS row "Usability, accessibility and hardware checks".

