# r6-systems: missing sources

Searched on 2026-11-30: DOI page, OpenAlex (open-access status and locations), arXiv
title search through the web tool. The ACM Digital Library returns an HTML challenge to
scripts, so these need the owner's browser.

| Title | Authors, year | DOI | Download URLs | Priority | Why it matters | Part missing | Decision it blocks |
|---|---|---|---|---|---|---|---|
| Algorithm 1000: SuiteSparse:GraphBLAS: Graph Algorithms in the Language of Sparse Linear Algebra | Timothy A. Davis, 2019, ACM TOMS 45(4) | 10.1145/3322125 | https://dl.acm.org/doi/pdf/10.1145/3322125 (OpenAlex: open access, "bronze"; no repository copy) | low | the design of the GraphBLAS formats and the determinism statements the LAGraph card relies on | whole paper | none now; the user guide (local copy) covers the same facts. Needed only if r2 adopts format switching by density |
| Algorithm 1037: SuiteSparse:GraphBLAS: Parallel Graph Algorithms in the Language of Sparse Linear Algebra | Timothy A. Davis, 2023, ACM TOMS 49(3) | 10.1145/3577195 | https://dl.acm.org/doi/pdf/10.1145/3577195 (OpenAlex: open access, "bronze"; no repository copy) | medium | the parallel and JIT design; the reference behind the LAGraph Graphalytics baseline (S14) | whole paper | the LAGraph baseline's expected behaviour on S and M classes (m8-11); also requested by r2 in the handoff |

Not missing but not reachable on 2026-11-30 (DNS failure, to retry): the LadybugDB blog
post "Ladybug flying solo" (https://blog.ladybugdb.com/post/ladybug-flying-solo/) and
the docs page https://docs.ladybugdb.com/import/icebug/. The repository docs used instead
cover the same mechanisms.
