# r10-users: missing sources

Sources not obtained after a real search. The owner can supply them. Each block gives the
URLs, the priority, why it matters, the part missing, where we searched and the decision it
blocks.

## Cluster `tasks`

## Understanding Barriers to Network Exploration with Visualization: A Report from the Trenches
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

## Low-level components of analytic activity in information visualization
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

## Cluster `misreading`

## Fabrikant & Montello 2008, "The effect of instructions on distance and similarity judgements in information spatializations"
- Journal: International Journal of Geographical Information Science 22(4), 463–478. DOI: not verified (Crossref lookup not run; find via the title).
- URLs: https://user.geo.uzh.ch/sfabri/pubs/fabrikant_montello_ijgis08.pdf (PDF is password-protected); Taylor & Francis page via the DOI.
- Priority: high.
- Why: the only direct test found of whether telling viewers what distance means changes the distance–similarity reading — exactly what the m5-12 caption assumes.
- Missing: whole text.
- Searched: author's /pubs/ directory; WebSearch result list. OpenAlex and Semantic Scholar unavailable (rate limits).
- Blocks: whether a caption alone is expected to correct the "near = related" reading, or whether the map must change.

## Blythe, McGrath, Krackhardt 1996, "The effect of graph layout on inference from social network data"
- GD'95, LNCS 1027, 40–51. DOI 10.1007/BFb0021789 (the brief's 10.1007/BFb0021784 is a different chapter).
- URLs: https://link.springer.com/content/pdf/10.1007/BFb0021789.pdf (S2 says "bronze"; the request redirects to a Springer login/cookie endpoint, not used); ResearchGate 30508328.
- Priority: low (superseded by the journal version, mcgrath-1997-spatial, read in full).
- Searched: OpenAlex, Crossref, Semantic Scholar, Springer, ISI page of J. Blythe.
- Blocks: nothing.

## Purchase 1997, "Which aesthetic has the greatest effect on human understanding?"
- GD'97, LNCS 1353, 248–261. DOI 10.1007/3-540-63938-1_67.
- URLs: https://link.springer.com/content/pdf/10.1007/3-540-63938-1_67.pdf (login redirect); https://eprints.gla.ac.uk/35804/ (abstract only, "full text not currently available").
- Priority: low.
- Missing: whole text (only the abstract read).
- Searched: Springer, Glasgow Enlighten, Monash research portal, WebSearch.
- Blocks: nothing for this cluster (edge-crossing aesthetics are r4-maps' ground).

## Tory, Swindells, Dreezer 2009, "Comparing dot and landscape spatializations for visual memory differences" (TVCG 15(6))
- DOI: not verified. Priority: medium. Why: a negative result for map-like (landscape) displays on memory, cited in hograefer-2020-maplike §5.3. Searched: not yet (time). Blocks: strength of any "maps are memorable" claim.

## Cluster `privacy`

## Towards identity anonymization on graphs (SIGMOD 2008 original)
- Authors: Kun Liu, Evimaria Terzi. Year: 2008. DOI: 10.1145/1376616.1376629
- URLs: https://dl.acm.org/doi/pdf/10.1145/1376616.1376629 ; https://dl.acm.org/doi/10.1145/1376616.1376629
- Priority: low
- Why it matters: original statement of k-degree anonymity; the extended book chapter (Clarkson, Liu, Terzi 2010, open on Terzi's page) was read instead and covers the same algorithms.
- Part missing: the SIGMOD text and its own experiments (the chapter's experiments were read).
- Where searched: OpenAlex (no OA location), Semantic Scholar (CLOSED), Unpaywall (is_oa false), Terzi's BU page (cs-people.bu.edu/evimaria/papers/sigmod08.pdf and www.cs.bu.edu path: not a PDF), web search.
- Decision it blocks: none (card liu-2008-identity written from the chapter).

## The U.S. Census Bureau adopts differential privacy (KDD 2018, 1-page abstract)
- Author: John M. Abowd. Year: 2018. DOI: 10.1145/3219819.3226070
- URLs: https://dl.acm.org/doi/pdf/10.1145/3219819.3226070
- Priority: low
- Why it matters: the ACM item is a one-page abstract of the talk; the full talk slides (Cornell eCommons, hdl 1813/60392) were read.
- Part missing: the 1-page abstract text.
- Where searched: OpenAlex locations (eCommons slides only), Crossref, eCommons item page.
- Decision it blocks: none.

## Cluster `nonvisual`

## Towards Understanding Sensory Substitution for Accessible Visualization: An Interview Study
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

