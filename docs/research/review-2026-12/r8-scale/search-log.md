# r8-scale: search log

Pass 1, 2026-11-30. Query families: (A) fully external / external-memory graph processing;
(B) extreme graphs, generators, single-machine web scale, id width; (C) NUMA, huge pages,
memory tiers; (D) checkpoint, recovery, build systems, hierarchy at scale. Pass 2 is not
done.

| Date | Tool | Terms | Filters | Hits | Kept | Why |
|---|---|---|---|---|---|---|
| 2026-11-30 | citegraph.py (OpenAlex) | 25 seeds in `citegraph/seeds.txt`, 2 hops, keywords numa, single machine, out-of-core, external memory, semi-external, billion, trillion, huge page, checkpoint, recovery, web graph, hyperlink, pagerank, ssd, flash, scale-up, multicore, generator | — | 0 | 0 | failed: HTTP 429, the keyless daily budget for this IP was spent; run stopped by PID; **pending**, to be run by the coordinator with a key |
| 2026-11-30 | Semantic Scholar API | search "Efficient computation of PageRank Haveliwala", "I/O-efficient techniques for computing pagerank", "TurboGraph++", "GraFBoost", "G-Store" | limit 2 | 2 answered, then 429 | 0 | rate-limited; used only to find open copies |
| 2026-11-30 | Crossref API | query.bibliographic for TurboGraph++, Chen–Gan–Suel, Vitter, G-Store, NXgraph, SWH SANER, WDC journal, KaGen, R-MAT, Kronecker, Sahu, COST, four degrees, DFOGraph, Beamer IISWC | rows 1–3 | 15 | 15 records | bibliographic records and DOIs |
| 2026-11-30 | DBLP API | 6 titles without DOI | h=1 | 0 | 0 | the API returned non-JSON (blocked); BibTeX written from title pages |
| 2026-11-30 | WebSearch | Haveliwala "Efficient computation of PageRank" 1999 pdf | — | 9 | 1 | open copy (server error 500 on fetch) |
| 2026-11-30 | WebSearch | Chen Gan Suel "I/O-efficient techniques for computing pagerank" pdf | — | 10 | 1 | author copy found |
| 2026-11-30 | WebSearch | GraFBoost sort-reduce external graph analytics ISCA 2018 pdf | — | 9 | 2 | GraFBoost; PartitionedVC (citer) |
| 2026-11-30 | WebSearch | TurboGraph++ SIGMOD 2018 pdf | — | 10 | 2 | no open copy; DFOGraph found (citer, negative note on GridGraph and TurboGraph++) |
| 2026-11-30 | WebSearch | G-Store SC16 pdf tile smallest number of bits | — | 10 | 1 | author copy (http only) |
| 2026-11-30 | WebSearch | Software Heritage graph dataset 2024 compressed nodes edges | — | 10 | 2 | 2024 export counts (secondary); SANER 2020 paper |
| 2026-11-30 | WebSearch | Boldi Pietri Vigna Zacchiroli ultra-large-scale repository analysis pdf | — | 10 | 1 | author copy |
| 2026-11-30 | WebSearch | Meusel Vigna Lehmberg Bizer graph structure in the web revisited pdf | — | 10 | 1 | WWW'14 closed; journal version open |
| 2026-11-30 | WebFetch | webdatacommons.org hyperlinkgraph 2012-08 download page | — | 1 | 1 | sizes, formats, terms |
| 2026-11-30 | WebFetch | graph500.org specification | — | 1 | 1 | generator, classes, 48-bit ids |
| 2026-11-30 | WebFetch | docs.softwareheritage.org swh-graph and swh-dataset pages | — | 0 | 0 | anti-bot wall (Anubis); not bypassed |
| 2026-11-30 | WebSearch | Manocha page size management graph analytics IISWC 2022 pdf | — | 9 | 2 | IISWC'22 and MICRO'23 (forward) |
| 2026-11-30 | WebSearch | Polymer NUMA-aware graph-structured analytics PPoPP 2015 pdf | — | 9 | 0 | author host does not resolve (DNS); missing |
| 2026-11-30 | WebSearch | "Analytics with smart arrays" EuroSys 2018 pdf | — | 10 | 1 | co-author copy |
| 2026-11-30 | WebSearch | Mitosis self-replicating page-tables ASPLOS 2020 | — | 10 | 1 | arXiv copy |
| 2026-11-30 | direct fetch | USENIX open PDFs: Malicevic ATC'17, Shoal ATC'15, Ingens OSDI'16, COST HotOS'15, Seraph FAST'24, GridGraph ATC'15 | — | 6 | 6 | open access |
| 2026-11-30 | direct fetch | arXiv: NXgraph, Sage, KaGen, four degrees, TeraHAC, TPP, DFOGraph, PartitionedVC, Mitosis, DMTCP | — | 10 | 10 | open access |
| 2026-11-30 | WebSearch | Schelter optimistic recovery CIKM 2013 pdf (adjacent: dataflow systems) | — | 9 | 1 | author group copy |
| 2026-11-30 | WebSearch | Daly higher order optimum checkpoint interval pdf (adjacent: HPC) | — | 10 | 1 | paper closed; UTEP TR restates the model |
| 2026-11-30 | WebSearch | Mokhov Mitchell Peyton Jones build systems à la carte pdf (adjacent: build systems) | — | 10 | 1 | open copy |
| 2026-11-30 | WebSearch | Ghosh Halappanavar distributed Louvain IPDPS 2018 Vite | — | 10 | 0 | rejected: distributed, small graphs in the open preprint |
| 2026-11-30 | code reading | gapbs @ 941462c, ligra @ 8763202, gbbs @ dbd1dca, webgraph 0.7.0 (cargo registry) | id width | 4 | 3 | id-width practice |

**Failure and negative-result queries in pass 1** (anti-echo): NUMA-aware partitioning
slower than interleave (Malicevic 2017), THP under memory pressure (Manocha 2022),
external techniques losing at small data/memory ratios (Chen 2002 §7), GridGraph's mmap
thrashing (DFOGraph §1.1), GraFSoft vs FlashGraph (GraFBoost §I-B).

**Adjacent communities queried:** databases (morsels), build systems, operating systems
(huge pages, page tables, tiering), HPC checkpointing.
