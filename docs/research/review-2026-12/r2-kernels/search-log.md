# r2-kernels: search log

Every query and citation hop, with tool, date, terms, hits, what was kept and why. Reader
agents' logs are merged here when they report.

## Code read (clones under /home/tux/graphlab/scratch/competitors/)

| Project | Commit | Licence | Read for |
|---|---|---|---|
| gpop | 3feaee73f7c8c53fba01b5781d34e9790275605a | MIT | PageRank layout, memory, sum order |
| pcpm | bef886ca10eb2a9f6d7efef761a4820b8749f412 | none (read only) | allocation sizes |
| graphit | 2e0149719b10484ae4caf99257fa9448bc1aa9a9 | MIT | CSR segmenting, PageRank schedule |
| gbbs | dbd1dcad582c0a316c5ba0d5524319d596dd82da | MIT | extension points, BFS, primitives |
| ligra | 8763202ef09ebf8c5f7d7787cf72f3ca55efbe4c | MIT | edgeMap direction threshold, app layout |
| LAGraph | 7543de1f310371c540c23ff5da82705aa4e94ea0 | BSD-2 | Graph object, cached properties, src/experimental tiers |
| networkit | 0c622017978899c9e8dfc052ee16ae62d935990d | MIT | Algorithm base class, Centrality, Cython |
| icebug | 3299989df9ec954285dffcfc90483fc2ce58bd0d | MIT | ReferenceGraph variant, GraphR |
| gapbs | 941462c7c42e786e4e006a9211b0576ef78d23f7 | BSD (Regents) | pr_spmv sum order |
| GoGraph, szu-pagerank, prpack | see cards | none / Apache-2.0 / none | convergence reader |

## Queries and hops

| Date | Tool | Terms or hop | Hits | Kept | Why |
|---|---|---|---|---|---|
| 2026-11-30 | arXiv API | id_list=1806.08092 | 1 | GPOP v3 metadata | the arXiv DOI field is the PPoPP'19 poster, not TOPC |
| 2026-11-30 | OpenAlex | doi:10.1145/3380942 | 1 | record W3011374900; is_oa false | GPOP journal version closed → missing.md |
| 2026-11-30 | Semantic Scholar | DOI:10.1145/3380942 | 1 | openAccessPdf CLOSED | confirms missing |
| 2026-11-30 | WebFetch | dl.acm.org/doi/10.1145/3380942 | 403 | – | ACM blocks scripts |
| 2026-11-30 | OpenAlex | doi:10.1109/IPDPS.2017.112 | 1 | W2730999914 | record for PB card |
| 2026-11-30 | OpenAlex | search titles (PCPM, GraphIt) | 0 | – | anonymous daily budget exhausted (shared host IP) |
| 2026-11-30 | citegraph.py | 23 seeds (`citegraph/seeds.txt`), 2 hops, 17 keywords | partial | – | many OpenAlex pages failed on the budget; to re-run after the reset |
| 2026-11-30 | Crossref | DOI → BibTeX transform | 14 of 20 cards | references.bib | the scholarly record while OpenAlex is out |
| 2026-11-30 | arXiv API | id_list for arXiv-only cards | 3 | references.bib | same |
| 2026-11-30 | local count | PNG pairs on orkut, lj, twitter-sym, Friendster | – | `counts/png-count.md` | input to the #22 model |

Convergence reader (Opus, medium), 2026-11-30, as it reported:
- `arxivsearch.py` (6 queries) returned the latest listings and ignored the query: the
  helper is broken. `s2search.py` (6 queries) returned 0 hits: it is limited to
  2025–2026. `dblp.py` failed (JSON decode error). S2 API direct: 2 lookups worked, a
  search hit 429.
- Unpaywall, 5 DOIs: open copies only for the LAA adaptive paper (Elsevier, 403 to curl)
  and SIAM Review (arXiv).
- Web search, 12 queries: Kamvar extrapolation (Stanford host unreachable; kept via the
  Wayback copy of the author page); Kamvar adaptive (kept); Gleich inner-outer (Greif's
  UBC page; 3 PDFs kept); Sahu dynamic frontier (2401.03256, 2401.15870 kept;
  2407.19562, 2404.08299 not kept: lock-free and GPU); Anderson acceleration for
  PageRank (no direct paper); Wu PACMMOD (author PDF kept); parallel residual/skipping
  (2302.03245, 2112.07363, 2507.00949 not fetched: push or threshold methods); Whang
  data-driven (kept); Del Corso (missing); Arasu (kept); Gleich 2004 (kept); McSherry
  2005 (not fetched, ACM); block Gauss–Seidel measurements (Hespanha kept, weak).
- GitHub API: puzzlef repositories (76): pagerank-optimization kept for its
  skip-converged result.

Catalog reader (Opus, medium), 2026-11-30: the documentation pages, clones and PyPI
lookups listed in `catalogs.md` (versions and URLs per catalog), plus two web searches
(GDS "billions", cuGraph "billion edges").
