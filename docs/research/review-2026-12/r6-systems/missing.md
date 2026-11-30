# r6-systems: missing sources

Searched on 2026-11-30: DOI page, OpenAlex (open-access status and locations), arXiv
title search through the web tool. The ACM Digital Library returns an HTML challenge to
scripts, so these need the owner's browser.

| Title | Authors, year | DOI | Download URLs | Priority | Why it matters | Part missing | Decision it blocks |
|---|---|---|---|---|---|---|---|
| Algorithm 1000: SuiteSparse:GraphBLAS: Graph Algorithms in the Language of Sparse Linear Algebra | Timothy A. Davis, 2019, ACM TOMS 45(4) | 10.1145/3322125 | https://dl.acm.org/doi/pdf/10.1145/3322125 (OpenAlex: open access, "bronze"; no repository copy) | low | the design of the GraphBLAS formats and the determinism statements the LAGraph card relies on | whole paper | none now; the user guide (local copy) covers the same facts. Needed only if r2 adopts format switching by density |
| Algorithm 1037: SuiteSparse:GraphBLAS: Parallel Graph Algorithms in the Language of Sparse Linear Algebra | Timothy A. Davis, 2023, ACM TOMS 49(3) | 10.1145/3577195 | https://dl.acm.org/doi/pdf/10.1145/3577195 (OpenAlex: open access, "bronze"; no repository copy) | medium | the parallel and JIT design; the reference behind the LAGraph Graphalytics baseline (S14) | whole paper | the LAGraph baseline's expected behaviour on S and M classes (m8-11); also requested by r2 in the handoff |
| Fast, Parallel, and Scalable Differential Graph Compression | Cologni, Vigna, 2026, WAW 2026, LNCS 16630:97-111 | 10.1007/978-3-032-27193-8_7 | https://link.springer.com/chapter/10.1007/978-3-032-27193-8_7 (paywalled); no arXiv copy by title or author (arXiv API, 2026-11-30) | medium | newest random-access numbers for BV-family formats against Zuckerli | whole paper | ADR 0004 point-query question (m7-08); also r5 |
| **Closed (late papers f, 2026-11-30):** owner download, read in full; see the card. Fully Dynamic Shortest-Path Distance Query Acceleration on Massive Networks | Hayashi, Akiba, Kawarabayashi, 2016, CIKM | 10.1145/2983323.2983731 | https://dl.acm.org/doi/pdf/10.1145/2983323.2983731 | low | bit-parallel shortest-path trees plus bidirectional BFS on billion-edge graphs; quoted in farhan-2019 Table 2 | whole paper | m7-07 design choice among landmark methods |
| **Closed (late papers f, 2026-11-30):** owner download, read in full; see the card. Scaling Up Distance Labeling on Graphs with Core-Periphery Properties | Li, Qiao, Qin, Zhang, Chang, Lin, 2020, SIGMOD | 10.1145/3318464.3389748 | https://dl.acm.org/doi/pdf/10.1145/3318464.3389748 (open copy not yet searched) | medium | labelling only the core: m7-07's "PLL on the k-core" | whole paper | m7-07 |
| Partitioned Elias-Fano Indexes | Ottaviano, Venturini, 2014, SIGIR | 10.1145/2600428.2609615 | https://dl.acm.org/doi/pdf/10.1145/2600428.2609615 | low | partitioned EF access costs; used through pibiri-2021 meanwhile | whole paper | none now; m7-08 if the offsets tier is rejected |
| Scaling down to scale up: benchmarking single-machine graph processing frameworks in a hardware-constrained environment | Mariem Loukil, Lilia Sfaxi, Riadh Robbana, 2025, Computing (Springer) | 10.1007/s00607-025-01510-2 | https://link.springer.com/content/pdf/10.1007/s00607-025-01510-2.pdf (OpenAlex 2026-11-30: closed, no repository copy); already listed in /home/tux/graphlab/review-2026-12/owner-downloads.tsv | medium | an independent comparison of single-machine frameworks under small memory, the only one found; would add a non-vendor row to the matrix | whole paper | E-r6-4 design (capacity under a budget); README competitor claims |

Not missing but not reachable on 2026-11-30 (DNS failure, to retry): the LadybugDB blog
post "Ladybug flying solo" (https://blog.ladybugdb.com/post/ladybug-flying-solo/) and
the docs page https://docs.ladybugdb.com/import/icebug/. The repository docs used instead
cover the same mechanisms.
