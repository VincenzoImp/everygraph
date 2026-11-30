# r10-users: queue

## Scope

**Question.** Does Everygraph's whole workflow (import, inspect, analyze, query, map,
compare, annotate, share, reproduce) fit what analysts of large graphs actually do; is it
usable and accessible; does its map invite misreading; what does a shared map reveal;
what does an LLM agent need from it; and what can each evaluation method (agent-driven
sessions, studies with people, automated checks) claim?

**Sub-topics and terms.**
- Tasks and workflows: graph visualization task taxonomy, analytic activity, sensemaking,
  interview study analysts, exploratory data analysis practice, knowledge graph
  practitioners, network exploration barriers.
- Tools evaluated with people: large graph exploration, degree of interest, exploration
  history, NodeXL, Gephi, Cytoscape, network wrangling.
- Misreading and trust: spatial arrangement judgments, distance–similarity metaphor,
  spatialization, node-link-group diagrams, map-based recall, perception of graph
  properties, visualization mirages, trust in visualization, t-SNE distances.
- Accessibility: screen reader visualization, non-visual navigation, natural-language
  descriptions, node-link diagrams blind, audio-tactile maps, Chartability, WCAG 2.2,
  automated accessibility testing coverage, low vision, colour-vision deficiency,
  cognitive accessibility, command-line accessibility.
- Provenance and sharing: visualization provenance, graphical history, storytelling,
  annotation, collaborative visual analytics, notebook reproducibility, RO-Crate, PROV.
- Privacy: structural re-identification, de-anonymization, reconstruction attacks,
  statistical disclosure control, differential privacy for hierarchies and graphs,
  privacy-preserving visualization.
- LLM agents and graphs: graph RAG, graph reasoning benchmarks, tool use, code generation
  with graph libraries, indirect prompt injection, MCP security.
- Evaluation methods: seven scenarios, insight-based evaluation, MILCs, heuristic
  evaluation, evaluator effect, number of users, binomial intervals for completion rates,
  keystroke-level model; LLM simulated users, LLM heuristic evaluation, synthetic
  participants, VLM reading charts and graphs.

**Inclusion.** Empirical studies with people (any size, stated), systems evaluated with
people, surveys and taxonomies that later work uses, standards that the plan cites (WCAG,
WAI-ARIA, PROV), attacks and defences with a stated threat model, benchmarks with
published tables. 1990–2026; seminal older works where the plan relies on them.

**Exclusion.** Layout algorithms, representation comparisons, coordinated views,
progressive analytics and map formats (area r4-maps, unless the work's contribution is
the human-perception result); API design of Python/CLI (area r12-interfaces, except
evaluation methods); dynamic-graph tasks (area r9-dynamic); works with no evaluation and
no method that a decision could use; graph RAG variants that only build graphs from text.

**Scale.** Full survey (50 or more works read in full where the literature exists).

**Stopping rule.** Two search passes in a row, with different query families and one hop
of citation chasing both ways from the five most relevant works, find no new technique or
result that changes a decision; then the anti-echo-chamber checks of PROTOCOL.md. If the
budget ends first, the unexpanded frontier stays below as `pending (frontier)` rows.

**Tools available.** OpenAlex (budget shared by all agents on this IP: used up on
2026-11-30 at about 14:00 UTC, so pass 1 used Crossref, the arXiv API and Semantic Scholar
for records and searches), the citation-graph tool `citegraph.py` (OpenAlex), DBLP blocked.

## Candidates

Rows for read works come from the cards; `pending (frontier)` rows come from the citation
leads of the cards and are not yet triaged.

| Title | Id | Found via | Decision |
|---|---|---|---|
| The U.S. Census Bureau adopts differential privacy (2018) | 10.1145/3219819.3226070 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `abowd-2018-census`, read: full |
| The Illusion of Artificial Inclusion (2024) | 10.1145/3613904.3642703 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `agnew-2024-illusion`, read: full |
| Understanding barriers to network exploration with visualization: a report from the trenches (2022) | 10.1109/TVCG.2022.3209487 | pass 1, cluster `tasks` (seed list or cluster search) | accepted (abstract only); card `alkadi-2022-barriers`, read: abstract |
| Improved visual saliency of graph clusters with orderable node-link layouts (2025) | 10.1109/TVCG.2024.3456167 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `alnaami-2024-saliency`, read: full |
| Futzing and moseying: interviews with professional data analysts on exploration practices (2019) | 10.1109/TVCG.2018.2865040 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `alspaugh-2019-futzing`, read: full |
| Low-level components of analytic activity in information visualization (2005) | 10.1109/INFVIS.2005.1532136 | pass 1, cluster `tasks` (seed list or cluster search) | accepted (secondary only); card `amar-2005-lowlevel`, read: secondary |
| Wherefore art thou R3579X? Anonymized social networks, hidden patterns, and structural steganography (2007) | 10.1145/1242572.1242598 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `backstrom-2007-wherefore`, read: full |
| GraphPolaris: a system for query, analysis, and visualization of graph databases (2026) | arXiv:2607.12845 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `behrisch-2026-graphpolaris`, read: partial |
| Privacy-preserving data visualization: reflections on the state of the art and research opportunities (2020) | 10.1111/cgf.14032 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `bhattacharjee-2020-ppvis`, read: partial |
| Origraph: Interactive Network Wrangling (2019) | 10.1109/VAST47406.2019.8986909 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `bigelow-2019-origraph`, read: full |
| Evaluation of a Non-Visual Auditory Choropleth and Travel Map Viewer (2022) | 10.21785/icad2022.027 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `biggs-2022-audiom`, read: full |
| The effect of graph layout on inference from social network data (1996) | 10.1007/BFb0021789 | pass 1, cluster `misreading` (seed list or cluster search) | missing; card `blythe-1996-layout`, read: inaccessible |
| Differentially private release of hierarchical origin/destination data with a TopDown approach (2025) | 10.56553/popets-2025-0087 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `boninsegna-2025-topdown`, read: partial |
| Science map metaphors: a comparison of network versus hexmap-based visualizations (2018) | 10.1007/s11192-017-2596-3 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `borner-2018-metaphors`, read: full |
| Narrating networks: exploring the affordances of networks as storytelling devices in journalism (2017) | 10.1080/21670811.2016.1186497 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `bounegru-2017-narrating`, read: full |
| A multi-level typology of abstract visualization tasks (2013) | 10.1109/TVCG.2013.124 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `brehmer-2013-typology`, read: full |
| A differentially private guide for graph analytics (2024) | 10.48786/edbt.2024.86 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `brito-2024-dpguide`, read: full |
| Apolo: making sense of large network data by combining rich user interaction and machine learning (2011) | 10.1145/1978942.1978967 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `chau-2011-apolo`, read: full |
| Towards Understanding Sensory Substitution for Accessible Visualization: An Interview Study (2022) | 10.1109/TVCG.2021.3114829 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted (abstract only); card `chundury-2022-sensory`, read: abstract |
| Revealing information while preserving privacy (2003) | 10.1145/773153.773173 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `dinur-2003-revealing`, read: full |
| Generating Automatic Feedback on UI Mockups with Large Language Models (2024) | 10.1145/3613904.3642782 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `duan-2024-uifeedback`, read: full |
| Accessible Interactive Maps for Visually Impaired Users (2017) | 10.1007/978-3-319-54446-5_17 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `ducasse-2018-interactivemaps`, read: full |
| GraphTrail: Analyzing Large Multivariate, Heterogeneous Networks while Supporting Exploration History (2012) | 10.1145/2207676.2208293 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `dunne-2012-graphtrail`, read: full |
| Data Navigator: An Accessibility-Centered Data Navigation Toolkit (2023) | 10.1109/TVCG.2023.3327393 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `elavsky-2023-datanavigator`, read: full |
| How do we measure trust in visual data communication? (2022) | arXiv:2209.14276 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `elhamdadi-2022-trust`, read: full |
| The distance–similarity metaphor in network-display spatializations (2004) | 10.1559/1523040042742402 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `fabrikant-2004-network`, read: full |
| The distance-similarity metaphor in region-display spatializations (2006) | 10.1109/MCG.2006.90 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `fabrikant-2006-regions`, read: full |
| Understanding database reconstruction attacks on public data (2019) | 10.1145/3287287 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `garfinkel-2019-reconstruction`, read: full |
| Can AI serve as a substitute for human subjects in software engineering research? (2024) | 10.1007/s10515-023-00409-6 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `gerosa-2024-substitute`, read: partial |
| Can GPT-4o Evaluate Usability Like Human Experts? A Comparative Study on Issue Identification in Heuristic Evaluation (2025) | arXiv:2506.16345 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `guerino-2025-gpt4oheuristic`, read: full |
| Evaluating Large Language Models in Generating Synthetic HCI Research Data: a Case Study (2023) | 10.1145/3544548.3580688 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `hamalainen-2023-synthetic`, read: full |
| Resisting structural re-identification in anonymized social networks (2008) | 10.14778/1453856.1453873 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `hay-2008-resisting`, read: full |
| Boosting the accuracy of differentially private histograms through consistency (2010) | 10.14778/1920841.1920970 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `hay-2010-consistency`, read: partial |
| The state of the art in map-like visualization (2020) | 10.1111/cgf.14031 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `hograefer-2020-maplike`, read: partial |
| Handbook on Statistical Disclosure Control, second edition (2026) | none for this edition (first edition book: 10.1002/9781118348239) | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `hundepool-2026-sdchandbook`, read: partial |
| Graph data anonymization, de-anonymization attacks, and de-anonymizability quantification: a survey (2017) | 10.1109/COMST.2016.2633620 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `ji-2017-survey`, read: partial |
| How to display group information on node-link diagrams: an evaluation (2014) | 10.1109/TVCG.2014.2315995 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `jianu-2014-groups`, read: full |
| Enterprise data analysis and visualization: an interview study (2012) | 10.1109/TVCG.2012.219 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `kandel-2012-enterprise`, read: full |
| Differentially private hierarchical count-of-counts histograms (2018) | 10.14778/3236187.3236202 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `kuo-2018-countofcounts`, read: partial |
| Task taxonomy for graph visualization (2006) | 10.1145/1168149.1168168 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `lee-2006-graphtasks`, read: full |
| Knowledge graphs in practice: characterizing their users, challenges, and visualization opportunities (2023) | 10.1109/TVCG.2023.3326904 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `li-2023-kgpractice`, read: full |
| NetworkNarratives: data tours for visual network exploration and analysis (2023) | 10.1145/3544548.3581452 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `li-2023-networknarratives`, read: partial |
| AltGeoViz: Facilitating Accessible Geovisualization (2024) | 10.1109/VIS55277.2024.00020 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `li-2024-altgeoviz`, read: full |
| VisionGraph: Leveraging Large Multimodal Models for Graph Theory Problems in Visual Context (2024) | arXiv:2405.04950 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `li-2024-visiongraph`, read: partial |
| Towards identity anonymization on graphs (read via the extended chapter "Towards identity anonymization in social networks", Clarkson, Liu, Terzi 2010) (2008) | 10.1145/1376616.1376629   # chapter: 10.1007/978-1-4419-6515-8_14 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `liu-2008-identity`, read: partial |
| How Good (Or Bad) Are LLMs at Detecting Misleading Visualizations? (2024) | 10.1109/tvcg.2024.3456333 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `lo-2025-misleading`, read: partial |
| UXAgent: An LLM Agent-Based Usability Testing Framework for Web Design (2025) | 10.1145/3706599.3719729 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `lu-2025-uxagent`, read: full |
| Accessible Visualization via Natural Language Descriptions: A Four-Level Model of Semantic Content (2022) | 10.1109/TVCG.2021.3114770 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `lundgard-2022-fourlevel`, read: full |
| Trust in information visualization (2019) | 10.2312/trvis.20191187 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `mayr-2019-trust`, read: full |
| The effect of spatial arrangement on judgments and errors in interpreting graphs (1997) | 10.1016/S0378-8733(96)00299-7 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `mcgrath-1997-spatial`, read: full |
| Surfacing visualization mirages (2020) | 10.1145/3313831.3376420 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `mcnutt-2020-mirages`, read: full |
| Revisiting Graph Analytics Benchmark (2025) | 10.1145/3725345 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `meng-2025-revisiting`, read: partial |
| Testing the first law of cognitive geography on point-display spatializations (2003) | 10.1007/978-3-540-39923-0_21 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `montello-2003-firstlaw`, read: full |
| Practical and accurate local edge differentially private graph algorithms (2025) | 10.14778/3749646.3749687 | pass 1, cluster `privacy` (seed list or cluster search) | accepted (abstract only); card `mundra-2025-ledp`, read: abstract |
| Visualizing privacy-utility trade-offs in differentially private data releases (2022) | arXiv:2201.05964 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `nanayakkara-2022-vip`, read: partial |
| De-anonymizing social networks (2009) | 10.1109/SP.2009.22 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `narayanan-2009-deanonymizing`, read: partial |
| Detecting communities under differential privacy (2016) | 10.1145/2994620.2994624 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `nguyen-2016-dpcommunities`, read: partial |
| Community-enhanced de-anonymization of online social networks (2014) | 10.1145/2660267.2660324 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `nilizadeh-2014-community`, read: partial |
| Do you trust what you see? Toward a multidimensional measure of trust in visualization (2023) | arXiv:2308.04727 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `pandey-2023-trust`, read: full |
| Empirical Comparison of Visualization Tools for Larger-Scale Network Analysis (2017) | 10.1155/2017/1278932 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `pavlopoulos-2017-tools`, read: full |
| The sensemaking process and leverage points for analyst technology as identified through cognitive task analysis (2005) | none | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `pirolli-2005-sensemaking`, read: full |
| Tasks for multivariate network analysis (2014) | 10.1007/978-3-319-06793-3_5 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `pretorius-2014-mvntasks`, read: full |
| Which aesthetic has the greatest effect on human understanding? (1997) | 10.1007/3-540-63938-1_67 | pass 1, cluster `misreading` (seed list or cluster search) | accepted (abstract only); card `purchase-1997-aesthetic`, read: abstract |
| The ubiquity of large graphs and surprising challenges of graph processing: extended survey (2019) | 10.1007/s00778-019-00548-x | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `sahu-2019-ubiquity`, read: full |
| Group-level graph visualization taxonomy (2014) | arXiv:1403.7421 | pass 1, cluster `tasks` (seed list or cluster search) | accepted; card `saket-2014-grouptasks`, read: full |
| Node, node-link, and node-link-group diagrams: an evaluation (2014) | 10.1109/TVCG.2014.2346422 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `saket-2014-nodelinkgroup`, read: full |
| Map-based visualizations increase recall accuracy of data (2015) | 10.1111/cgf.12656 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `saket-2015-recall`, read: full |
| Understanding Screen-Reader Users' Experiences with Online Data Visualizations (2021) | 10.1145/3441852.3471202 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `sharif-2021-screenreader`, read: full |
| VoxLens: Making Online Data Visualizations Accessible with an Interactive JavaScript Plug-In (2022) | 10.1145/3491102.3517431 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `sharif-2022-voxlens`, read: full |
| The perception of graph properties in graph layouts (2018) | 10.1111/cgf.13410 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `soni-2018-perception`, read: full |
| Azimuth: Designing Accessible Dashboards for Screen Reader Users (2023) | 10.1145/3597638.3608405 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `srinivasan-2023-azimuth`, read: full |
| AXNav: Replaying Accessibility Tests from Natural Language (2024) | 10.1145/3613904.3642777 | pass 1, cluster `main` (seed list or cluster search) | accepted; card `taeb-2024-axnav`, read: partial |
| Chart Reader: Accessible Visualization Experiences Designed with Screen Reader Users (2023) | 10.1145/3544548.3581186 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `thompson-2023-chartreader`, read: full |
| What do we see when we look at networks: visual network analysis, relational ambiguity, and force-directed layouts (2021) | 10.1177/20539517211018488 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `venturini-2021-networks`, read: full |
| GraphProtector: a visual interface for employing and assessing multiple privacy preserving graph algorithms (2019) | 10.1109/TVCG.2018.2865021 | pass 1, cluster `privacy` (seed list or cluster search) | accepted; card `wang-2019-graphprotector`, read: partial |
| Large language models that replace human participants can harmfully misportray and flatten identity groups (2025) | 10.1038/s42256-025-00986-z | pass 1, cluster `main` (seed list or cluster search) | accepted; card `wang-2025-misportray`, read: full |
| How to use t-SNE effectively (2016) | 10.23915/distill.00002 | pass 1, cluster `misreading` (seed list or cluster search) | accepted; card `wattenberg-2016-tsne`, read: full |
| Tactile Presentation of Network Data: Text, Matrix or Diagram? (2020) | 10.1145/3313831.3376367 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `yang-2020-tactilenetwork`, read: full |
| TADA: Making Node-link Diagrams Accessible to Blind and Low-Vision People (2024) | 10.1145/3613904.3642222 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `zhao-2024-tada`, read: full |
| Rich Screen Reader Experiences for Accessible Data Visualization (2022) | 10.1111/cgf.14519 | pass 1, cluster `nonvisual` (seed list or cluster search) | accepted; card `zong-2022-screenreader`, read: full |
| A task taxonomy of network evolution analysis (Ahn, Plaisant, Shneiderman, HCIL TR 2012-13; TVCG 2014) | 10.1109/TVCG.2013.238 (to verify) | lee-2006-graphtasks and pretorius-2014-mvntasks, forward/backward | pending (frontier): temporal graph tasks; our time strip and window need a checklist |
| A design space of visualization tasks (Schulz, Nocke, Heitzler, Schumann, TVCG 2013) | 10.1109/TVCG.2013.120 (to verify) | brehmer-2013-typology, backward | pending (frontier): five-dimension task space; alternative to Brehmer for coverage |
| Does This Have a Particular Meaning? Interactive Pattern Explanation for Network Visualizations (Shu, Pister, Tang, Chevalier, Bach, 2024) | arXiv 2408.01272 | web search for alkadi-2022-barriers | pending (frontier): helps users interpret network patterns, the barrier AlKadi names; PDF downloaded (2024-shu-patternexplanation.pdf), not read |
| An analysis of the graph processing landscape (Coimbra, Francisco, Veiga, J. Big Data 2021) | 10.1186/s40537-021-00443-9 | sahu-2019-ubiquity, search | pending (frontier): survey of graph processing usage beyond Sahu |
| Goals, process, and challenges of exploratory data analysis: an interview study (Wongsuphasawat, Liu, Heer, 2019) | arXiv 1911.00568 (to verify) | alspaugh-2019-futzing, related | pending (frontier): another analyst interview study, with EDA goals |
| Characterizing users' (KG) exploration: Lissandrini, Mottin, Hose, Pedersen, "Knowledge graph exploration systems: are we lost?" (CIDR 2022) | to verify | li-2023-kgpractice, backward | pending (frontier): tasks of KG exploration systems |
| Dagstuhl Seminar 22031, Visualization of graph databases / network visualization (2022 report) | to verify | li-2023-kgpractice, backward | pending (frontier): the closest prior to graph-DB + vis practice |
| Kandogan, Balakrishnan, Haber, Pierce, "From data to insight: work practices of analysts in the enterprise" (IEEE CG&A 2014) | 10.1109/MCG.2014.62 (to verify) | alspaugh-2019-futzing, backward | pending (frontier): 34 business analysts at one company |
| Kang and Stasko, "Characterizing the intelligence analysis process" (VAST 2011) | 10.1109/VAST.2011.6102438 (to verify) | alspaugh-2019-futzing, backward | pending (frontier): longitudinal field study of analysts, links Pirolli's model to observed work |
| Yang and Goodwin, "What-why analysis of expert interviews: analysing geographically-embedded flow data" (PacificVis 2019) | to verify | li-2023-networknarratives, backward | pending (frontier): method to turn expert interviews into network tasks |
| Fabrikant & Montello 2008, The effect of instructions on distance and similarity judgements in information spatializations (IJGIS 22(4)) | DOI not verified | fabrikant-2006-regions / author site (backward) | pending (frontier): tests whether instructions fix the distance reading; direct input to the m5-12 caption |
| Tory, Sprague, Wu, So, Munzner 2007, Spatialization design: comparing points and landscapes (InfoVis) | DOI not verified | hograefer-2020-maplike (backward) | pending (frontier): landscapes worse than points on some tasks; bears on Cells vs Bubbles |
| Tory, Swindells, Dreezer 2009, Comparing dot and landscape spatializations for visual memory differences (TVCG) | DOI not verified | hograefer-2020-maplike (backward) | pending (frontier): density/landscape displays hindered recall |
| Xiong, Padilla, Grayson, Franconeri 2019, Examining the components of trust in map-based visualizations (TrustVis) | 10.2312/trvis.20191186 | WebSearch / elhamdadi-2022-trust | pending (frontier): rated trust and chosen map disagreed |
| Vistrust: a multidimensional framework and empirical study of trust in data visualizations (TVCG 2024) | 10.1109/TVCG.2023.3326579 | WebSearch | pending (frontier): validated trust instrument candidate for m8-08 |
| Prestby 2023, Trust in maps: what we know and what we need to know (CaGIS) | 10.1080/15230406.2023.2281306 | WebSearch | pending (frontier): cartography review of map trust |
| Perception of node-link diagrams: the effect of layout on the perception of graph properties (Diagrams 2022) | 10.1007/978-3-031-15146-0_32 | Crossref search | pending (frontier): follow-up to soni-2018-perception |
| Design and evaluation of visual summaries to improve readability of large network visualizations (~2025) | 10.1145/3769872.3769895 | WebSearch | pending (frontier): low agreement on which clusters exist in uniform-looking node-link views |
| A tale of two communities: assessing homophily in node-link diagrams (GD 2015) | 10.1007/978-3-319-27261-0_40 | WebSearch | pending (frontier): cluster separation alone did not improve homophily perception |
| Okoe, Jianu, Kobourov 2019, Node-link or adjacency matrices: old question, new insights (TVCG) | DOI not verified | alnaami-2024-saliency (backward) | pending (frontier): matrices better for cluster tasks; supports the ordered Connections matrix (representation topic: r4-maps) |
| Kindlmann & Scheidegger 2014, An algebraic process for visualization design (TVCG) | DOI not verified | mcnutt-2020-mirages (backward) | pending (frontier): hallucinator/confuser tests for the map's layout and partition |
| Huang, Hong, Eades 2005–2007, layout effects on sociogram perception | not looked up | mcgrath-1997-spatial (forward, from memory of the field; verify) | pending (frontier): larger replications of layout-bias effects |
| Active re-identification attacks on periodically released dynamic social graphs (Chen, Këpuska, Mauw, Ramírez-Cruz) | arXiv:1911.09534 | keyword search 14 / web search (fetched, not carded) | pending (frontier): attacks on repeated releases of a changing graph: the "two versions" case for full maps |
| De-anonymization of social networks with communities: when quantifications meet algorithms (Fu et al.) | arXiv:1703.09028 | arXiv search 14; forward from nilizadeh-2014-community | pending (frontier): theory that community structure is side information for de-anonymization |
| Polynomial-time differentially private synthetic graph release with nearly-linear additive error (Eliáš et al.) | arXiv:2611.06670 | arXiv search 13 | pending (frontier): DP release preserving all cut values; inter-region pair weights are cut-type queries; possible m9-12 alternative |
| Lower bounds for private graph optimization problems using reconstruction attacks (Imola, Pagh, Retschmeier) | arXiv:2609.10877 | arXiv search 13 | pending (frontier): reconstruction-based lower bounds incl. private hierarchical clustering |
| Differentially private community detection over stochastic block models with graph sketching (Seif, Goldsmith, Poor) | 10.1109/CISS56502.2023.10089679 | Crossref search 10 | pending (frontier): DP partition, input to "private hierarchy" problem of m9-12 |
| SecGraph: uniform open-source evaluation system for graph anonymization and de-anonymization (Ji et al.) | DOI not checked | backward from ji-2017-survey | pending (frontier): could host m5-15-style adversarial tests |
| TopDown algorithm paper of the 2020 Census (Abowd et al.) | not checked | forward from abowd-2018-census, backward from boninsegna-2025-topdown (ref. [1]) | pending (frontier): the full algorithm behind the m9-12 template |
| Opportunities and challenges for privacy-preserving visualization of electronic health record data (Dasgupta, Maguire, Abdul-Rahman, Chen 2014, IEEE VIS workshop) | ora.ox.ac.uk uuid:1b116aca-36fd-4add-b11f-72d33856bb46 | name mix-up in the brief | pending (frontier): the paper the brief's author list belongs to; disclosure risks per chart type |
| Dasgupta, Kosara, Chen 2019: risk metrics for clustered scatter plots and parallel coordinates | not checked | backward from bhattacharjee-2020-ppvis [DKC19] | pending (frontier): quantifies attacker guesses in aggregated views |
| Costemalle 2019; Möhler et al. 2024 (geographic differencing in SDC) | not checked | backward from hundepool-2026-sdchandbook §5.2 | pending (frontier): methods to detect slivers between overlapping area systems; analogue of two maps with different partitions |
| Kleinberg, Papadimitriou, Raghavan 2000, Auditing Boolean attributes (PODS) | not checked | backward from garfinkel-2019-reconstruction | pending (frontier): why per-query refusal (m9-02) is hard |
| Pygmalion: dK-series DP graph model (Sala et al.) | not checked | backward from ji-2017-survey | pending (frontier): DP graph release alternative |
| Understanding and Improving Information Extraction From Online Geospatial Data Visualizations for Screen-Reader Users (Sharif et al., ASSETS 2022) | 10.1145/3517428.3550363 | sharif-2022-voxlens, forward (same group) | pending (frontier): geospatial maps for screen-reader users; closest published work to a non-visual map; check its navigation and summary design |
| Understanding and Improving Drilled-Down Information Extraction from Online Data Visualizations for Screen-Reader Users (Sharif et al., W4A 2023) | 10.1145/3587281.3587961 | sharif-2021-screenreader, forward (same group) | pending (frontier): drill-down after overview; relevant to m5-16 moves from region to children |
| Data Sonification for Users with Visual Impairment: a case study with georeferenced data (Zhao, Plaisant, Shneiderman, Lazar, TOCHI 2008) | 10.1145/1352782.1352786 | sharif-2021-screenreader and sharif-2022-voxlens, backward | pending (frontier): iSonic: keyboard navigation of a region hierarchy on a map with speech and sound, 7 blind users; nearest prior to a navigable map of nested regions |
| Understanding Blind Screen-Reader Users' Experiences of Digital Artboards (Schaadhardt, Hiniker, Wobbrock, CHI 2021) | 10.1145/3411764.3445242 | sharif-2021-screenreader, backward | pending (frontier): screen-reader use in 2-D spatial layouts; relevant to spatial moves on a canvas |
| Answering Questions about Charts and Generating Visual Explanations (Kim, Hoque, Agrawala, CHI 2020) | 10.1145/3313831.3376467 | sharif-2022-voxlens, backward | pending (frontier): non-visual question types are mainly compositional; informs a query or "answer key" set |
| Inclusive data visualization for people with disabilities: a call to action (Marriott et al., Interactions 2021) | 10.1145/3457875 | sharif-2022-voxlens, backward | pending (frontier): position paper; agenda only, low priority |
| Sociotechnical Considerations for Accessible Visualization Design (Lundgard, Lee, Satyanarayan, VIS 2019) | DOI not checked (IEEE VIS 2019 short paper) | lundgard-2022-fourlevel, backward [67] | pending (frontier): participatory design and who writes descriptions; framing for m5-16 user sessions |
| Guiding Novice Web Workers in Making Image Descriptions Using Templates (Morash et al., TACCESS 2015) | DOI not checked | lundgard-2022-fourlevel, backward [72] | pending (frontier): template-based descriptions versus free text; direct input to the m5-16 description template |
| Evaluating the Accessibility of Line Graphs Through Textual Summaries for Visually Impaired Users (Moraes et al., ASSETS 2014) | DOI not checked | lundgard-2022-fourlevel, backward [71] | pending (frontier): tested textual summaries with blind users; outcome measures beyond preference |
| Understanding Blind People's Experiences with Computer-Generated Captions of Social Media Images (MacLeod et al., CHI 2017) | DOI not checked | lundgard-2022-fourlevel, backward [69] | pending (frontier): trust in automatic descriptions; relevant to an LLM or MCP agent describing a map |
| Would You Like A Chart With That? Incorporating Visualizations into Conversational Interfaces (Hearst, Tory, VIS 2019) | DOI not checked | lundgard-2022-fourlevel, backward [42] | pending (frontier): text-only answers in chat interfaces; relevant to m9-02 agent output |
| Forward citers of the four-level model that apply it to chart captioning datasets or LLM captions | 10.1109/TVCG.2021.3114770 forward | lundgard-2022-fourlevel, forward | pending (frontier): whether L3 can be generated reliably and how blind readers rate generated L3 |
| Supporting Accessible Data Visualization Through Audio Data Narratives (Siu, Kim, O'Modhrain, Follmer, CHI 2022) | 10.1145/3491102.3517678 | thompson-2023-chartreader and srinivasan-2023-azimuth, backward | pending (frontier): speech plus sonification guidelines (duration, context); basis for any sonification in m5-16 |
| The Accessibility of Data Visualizations on the Web for Screen Reader Users: Practices and Experiences During COVID-19 (Fan et al., TACCESS 2022) | 10.1145/3557899 | thompson-2023-chartreader, backward | pending (frontier): survey of SRU practice; multiple representations; context for m5-16 scope |
| Infosonics: Accessible Infographics for People Who Are Blind Using Sonification and Voice (Holloway et al., CHI 2022) | 10.1145/3491102.3517465 | thompson-2023-chartreader, backward | pending (frontier): interactive sonification of non-chart graphics; may inform sonification of a region map |
| Accessible Web Maps for Visually Impaired Users: Recommendations and Example Solutions (Hennig, Zobl, Wasserburger, Cartographic Perspectives 2017) | 10.14714/CP88.1391 | thompson-2023-chartreader, backward | pending (frontier): web maps for BLV users; nearest to a navigable map |
| COVID-19 highlights the issues facing blind and visually impaired people in accessing data on the web (Siu et al., W4A 2021) | 10.1145/3430263.3452432 | srinivasan-2023-azimuth, backward | pending (frontier): dashboard barriers; working-memory load across views |
| What's new? Making web page updates accessible (Borodin, Bigham, Raman, Ramakrishnan, ASSETS 2008) | DOI not resolved (Crossref search throttled) | srinivasan-2023-azimuth, backward | pending (frontier): announcing dynamic page updates; basis for live-region policy of the map, panel and breadcrumb |
| Augmenting Visualizations with Interactive Data Facts to Facilitate Interpretation and Communication (Srinivasan et al., TVCG 2018) | 10.1109/tvcg.2018.2865145 | srinivasan-2023-azimuth, backward | pending (frontier): data-fact generation used for Azimuth descriptions; could drive automatic "insight" lines per region |
| Examining visual semantic understanding in blind and low-vision technology users (Potluri, Grindeland, Froehlich, Mankoff, CHI 2021) | DOI not resolved (Crossref search throttled) | srinivasan-2023-azimuth, backward | pending (frontier): describing layout and visual structure to BLV users; layout summary of the map |
| Olli: an extensible visualization library for screen reader accessibility (Blanco, Zong, Satyanarayan, VIS 2022 short) | DOI not verified | zong-2022-screenreader / elavsky-2023-datanavigator (backward) | pending (frontier): toolkit form of Zong's trees; closest existing library to m5-16's structure layer |
| Umwelt: Accessible Structured Editing of Multi-Modal Data Representations | 10.1145/3613904.3641996 | search (Crossref) and zong-2022-screenreader (forward) | pending (frontier): adds sonification and user-editable structure to Zong's trees; tests verbosity/modality choice |
| Chartability (Elavsky, Bennett, Moritz, EuroVis 2022) | DOI not verified | elavsky-2023-datanavigator (backward) | pending (frontier): 50 criteria; m5-16's manual checklist for the map |
| Interactive audio-tactile maps for visually impaired people (Brock, Jouffrais) | 10.1145/2850440.2850441 | zhao-2024-tada (backward), search | pending (frontier): geographic-map community overview |
| Skeleton: Visual Authoring of Non-visual Data Experiences (Elavsky) | arXiv 2607.14579 | web search | pending (frontier): follow-up of Data Navigator; may contain a user study of the navigation graph |
| Sound, Touch, or the Full Monty? A Comparative Study of Accessible Data Exploration Systems for Blind Users | 10.1145/3798100 (TACCESS 2026, PMC13227614) | web search | pending (frontier): rare comparative study of modalities; may bound the sonification question |
| Enabling Tabular Data Exploration for Blind and Low-Vision Users (DIS 2024) | 10.1145/3643834.3661609 | search (Crossref) | pending (frontier): bears on "children as a table" with sort/filter |
| A Screen reader and Sonification Approach for non-sighted Users to explore Data Visualizations (AccessViz 2024) | 10.1109/accessviz64636.2024.00009 | search (Crossref) | pending (frontier): screen reader plus sonification combination |
| Audiom Indoor: The First Indoor Digital Map Everyone Can Use (W4A 2026) | 10.1145/3800424.3800435 | search (Crossref) | pending (frontier): follow-up of Biggs' Audiom viewer |
| Effectiveness of Tactile Scatter Plots: Comparison of Non-visual Data Representations (Watanabe, Mizukami, ICCHP 2018) | 10.1007/978-3-319-94277-3_97 | yang-2020-tactilenetwork, backward [40] | pending (frontier): text vs table vs tactile graphic for a global (trend) task; same local/global split as Yang |
| Including blind people in computing through access to graphs (Balik et al., ASSETS 2014) | 10.1145/2661334.2661364 | yang-2020-tactilenetwork, backward [5] | pending (frontier): keyboard and audio access to node-link graphs (GSK); screen-reader graph navigation, not tactile |
| Enabling access to geo-referenced information: Atlas.txt (Thomas et al., W4A 2008) | 10.1145/1368044.1368066 | li-2024-altgeoviz, backward [31] | pending (frontier): data-to-text summaries of maps by region growing; alternative to grid summaries for a description template |
| Tactile Presentation of Network Data, forward citers (search Semantic Scholar citations of 10.1145/3313831.3376367) | 10.1145/3313831.3376367 | yang-2020-tactilenetwork, forward | pending (frontier): later BLV network studies at larger scale or with screen readers, if any |
| Interactivity Improves Usability of Geographic Maps for Visually Impaired People (Brock, Truillet, Oriola, Picard, Jouffrais, HCI 2015) | 10.1080/07370024.2014.924412 | ducasse-2018-interactivemaps and biggs-2022-audiom, backward | pending (frontier): only n=24 blind comparison of interactive vs plain tactile map; source of the spatial-knowledge question set |
| Non-visual exploration of geographic maps: Does sonification help? (Delogu et al., Disabil Rehabil Assist Technol 2010) | 10.3109/17483100903100277 | ducasse-2018-interactivemaps, backward | pending (frontier): keyboard vs tablet on a sonified region map; keyboard users lose position; relevant to a keyboard-only tree |
| Access Overlays: Improving Non-Visual Access to Large Touch Screens for Blind Users (Kane et al., UIST 2011) | 10.1145/2047196.2047232 | ducasse-2018-interactivemaps, backward | pending (frontier): 14 blind users; techniques to locate and relate targets beat VoiceOver |
| TouchOver map: Audio-Tactile Exploration of Interactive Maps (Poppinga et al., MobileHCI 2011) | 10.1145/2037373.2037458 | ducasse-2018-interactivemaps, backward | pending (frontier): only study found with a zoomed-in vs zoomed-out condition (8 blindfolded sighted) |
| Interactive Audio-haptic Map Explorer on a Tactile Display (Zeng, Miao, Weber, IwC 2014) | 10.1093/iwc/iwu006 | ducasse-2018-interactivemaps, backward | pending (frontier): pan/zoom on a pin display; tablet DIM failed for 10 blind users |
| Adaptive level of detail in dynamic, refreshable tactile graphics (Levesque et al., 2012) | DOI not checked | ducasse-2018-interactivemaps, backward | pending (frontier): level-of-detail switching for non-visual maps; nearest precedent to zoom levels as hierarchy |
| Verbal assistance for virtual tactile maps, relational descriptions (Lohmann and Habel, 2012) | DOI not checked | ducasse-2018-interactivemaps, backward | pending (frontier): relation descriptions improve spatial knowledge (24 blindfolded); input to the m5-16 template |
| From tactile to virtual: Using a Smartwatch to Improve Spatial Map Exploration (Bardot et al., MobileHCI 2016) | 10.1145/2935334.2935342 | ducasse-2018-interactivemaps, backward | pending (frontier): overview and semantic filtering techniques, 12 VI users |
| A multimodal interactive system to create and explore graph structures (Bernareggi et al., CHI EA 2008) | 10.1145/1358628.1358747 | ducasse-2018-interactivemaps, backward | pending (frontier): early non-visual node-link graph exploration |
| Design and evaluation of an audio game-inspired auditory map interface (Biggs, Coughlan, Coppin, ICAD 2019) | https://icad2019.icad.org/wp-content/uploads/2019/06/ICAD_2019_paper_51.pdf | biggs-2022-audiom, backward | pending (frontier): first Audiom study (10 BVI users, overview knowledge) |
| Spearcons (speech-based earcons) improve navigation performance in advanced auditory menus (Walker et al., Human Factors 2013) | 10.1177/0018720812450587 | biggs-2022-audiom, backward | pending (frontier): fast menu navigation by compressed speech; relevant to long sibling lists (64) |
| Audiom follow-up work after 2022 (Biggs et al.) | search needed | biggs-2022-audiom, forward | pending (frontier): may address the hierarchy (state/county/city) problem the paper leaves open |
