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

Locality reader (Opus, high), 2026-11-30, as it reported (its raw logs are in
/home/tux/graphlab/scratch/r2-tools/{dblp,s2,arx,oa}-log.txt):
- DBLP API, 12 queries (propagation blocking, PageRank cache blocking, partition-centric
  graph, graph prefetching software, SpMV graph locality cache, Graptor, in-hub temporal
  locality, graph reordering locality analysis, P-OPT, HATS, LaganLighter, pull-based
  vectorization): 0 hits each; the API returned an Anubis "not a bot" page, not bypassed.
- Semantic Scholar, 2016–2026 and 2019–2026, 18 queries: "partition-centric PageRank"
  (30 shown; GPOP TOPC kept), "Graptor vectorized graph processing" (30; Graptor and the
  ICS'22 soft-float paper kept), "LaganLighter structure-aware graph" (15; none kept);
  the rest returned 429 or nothing.
- arXiv API from 2019: "propagation blocking" (15; COBRA kept); PageRank + cache +
  locality (1; 0); "partition-centric" (4; 0); SpMV + graph + temporal locality (1; 0);
  graph analytics + prefetch (8; 0, all hardware or ML prefetchers); ti:Graptor (0);
  ti:LaganLighter (0); graph reordering + locality (6; 0, BOBA noted); half-precision
  PageRank (0); au:Vandierendonck + graph (8; 0).
- OpenAlex, 8 queries (2 hit 429): open routes for HATS, P-OPT, PB (eScholarship),
  soft-float; none for Graptor or IISWC'21; the IPDPS'24 DOI led to UPCommons.
- Web search, 9 queries (Grazelle PDF; IPDPS'24 title; GraphGrind ICS and ICPP; iHTL;
  Graptor; P-OPT; LaganLighter; "PageRank faster than GPOP/PCPM"; "optimizing PageRank
  CPUs"; Syze; APPR): kept iHTL, Syze, APPR, P-OPT, HATS.
- Adjacent-community query (hardware architecture: "graph analytics prefetch",
  P-OPT, HATS, COBRA): all simulated hardware; recorded as rejected near-misses.

Frameworks reader (Opus, high), 2026-11-30, as it reported:
- OpenAlex single-record lookups (work by DOI or id) still answered; `search=` and
  `filter=cites:` failed on the daily budget. Records: W3161374268, W2802440256,
  W4410037283, W4253426709, W2394534308, W3107316479, W4401352238, W1807272711,
  W4396812314, W4406142257. Two guessed DOIs (Azad, BYO) resolved to wrong works and
  were corrected through a Crossref bibliographic search.
- Backward hop: PASGAL's `referenced_works` (25): all already in the corpus. GBBS TOPC
  (138 references, the Ligra lineage): not expanded.
- Forward hop (Semantic Scholar): GBBS SPAA: 202 citers, about 90 from 2023 on reviewed
  by title, 9 kept as candidates; GBBS TOPC: 0 (indexing gap); PASGAL: 14 citers, 4 kept
  (BFSBlitz, HisOrder, Orionet, Hyb-Stepping). Abstract batch: 429; fallback OpenAlex
  single lookups for 10 candidates.
- Negative results and reproductions: Crossref "reproducibility graph processing
  frameworks evaluation" (8 hits, 0 relevant); Crossref "GAP benchmark evaluation graph
  frameworks Ligra GBBS comparison" (1 kept: Ligra-DAT); arXiv "graph processing" AND
  reproducib*/"negative result" AND framework (0); arXiv ti:benchmark graph frameworks
  (6, 0 relevant). Only one reproduction-style paper found (Loukil 2025, closed).
- To re-run when OpenAlex returns: `filter=cites:` W2802440256, W3161374268, W4396812314.

Connectivity reader (Opus, high), 2026-11-30, as it reported:
- Identity: Semantic Scholar batch of 7 arXiv ids (6 resolved); OpenAlex search failed
  (budget); Semantic Scholar search 429; Crossref `query.bibliographic`, 12 queries (DOIs
  for Montresor, Khaouid, Lü, Blelloch'12, Shun'13 poster, Shun'14, Nguyen'14,
  Demmel'15, Afforest); arXiv API confirmed 1511.00367 and 1103.5320.
- Forward hop (Semantic Scholar): Liu k-core 8 citers (1 kept: Toggle Tree); BGSS 30
  (23 from 2023 on; 1 kept); ConnectIt 42 (about 29 from 2023 on; 0 carded, FastCC
  missing, Contour and "Two choices suffice" queued).
- Backward hop: OpenAlex `referenced_works` unavailable; the reference lists of ConnectIt,
  BGSS and Liu were read instead (partial hop).
- Negative results: Crossref "k-core decomposition experimental evaluation comparison"
  (8, 0 kept); Crossref "connected components algorithms experimental evaluation
  reproducibility shared memory" (8, 0); arXiv "connected components" + experimental +
  shared-memory (2, 0 new); arXiv title core + decomposition + experimental/benchmark/
  survey (10, 2 queued). No reproduction contradicting ConnectIt, BGSS or Liu was found;
  the only counter-evidence on determinism cost is Nguyen'14 against Blelloch'12.

Gaps reader (Opus, high), 2026-11-30, as it reported (with one helper for the 2025–26
search pass):
- OpenAlex doi:10.1145/3712285.3759872 → Chalmers open copy of Wasp; ACM 403.
- PKC and ParK: OpenAlex (closed), Semantic Scholar (closed / 429), web search (10 + 10
  hits; SC17 poster, PSU and ODU dissertations found but behind Cloudflare, not
  bypassed); cse.psu.edu/~kxm85 (no PDF).
- GraphBLAS: OpenAlex (bronze OA, ACM 403); `gh api` on the repository Doc/papers (the
  1037 and 1000 preprints, the JIT chapter).
- `gh api` for commits and licences of FAST-BCC, PASGAL, Toggle Tree.
- Helper: s2search.py 8 queries (429); arxivsearch.py about 40 queries (Toggle Tree
  kept; the rest GPU, distributed, theory or known); OpenAlex forward citations 2025+
  of PASGAL, Liu k-core, ConnectIt, BGSS, FAST-BCC, ρ/Δ*, Wasp, LOTUS, GBBS, GAP,
  DO-BFS, propagation blocking: 376 works, 3 kept (FastCC, Fast-SCC, Rebo); Semantic
  Scholar forward citations for 10 seeds: 278, 0 new; 8 OpenAlex keyword searches (top 50
  each, 0 kept, then the budget ran out); 16 DBLP queries (anti-bot page); web searches on
  FCPC'25, PPoPP'26, SPAA'26 and "beats X" (0 new in-scope CPU kernel papers).
- Coverage gap recorded: ICPP'26, Euro-Par'26, HPDC'26, ICS'26, CLUSTER'26, VLDB and
  SIGMOD'26 are covered only through citation graphs and web search (DBLP and S2 search
  blocked).

SSSP reader (Opus, high), 2026-11-30, as it reported:
- Semantic Scholar `/citations`: ρ-stepping 52 citers (35 from 2023–2026; kept Mind the
  Gap, AdaMW, Wen FCPC'25); ordered GraphIt 56 citers (about 29 from 2023 on; kept MBQ
  and PD3).
- arXiv title searches (MBQ, Hyb-Stepping, adaptive SSSP, practical BFS/SSSP,
  decreasing Δ): 0 hits. Crossref for licence and venue of 6 candidates.
- Author page eecg.utoronto.ca/~mcj: MBQ (kept), a 2026 thesis (queued).
- Adjacent-community query, web search "parallel label-correcting shortest path multicore
  relaxed priority queue Dijkstra": 10 hits; kept the MultiQueue TOPC'25 version; rejected
  OPMOS (multi-objective) and MLMQ (GPU).
- Negative-results query, web search "delta-stepping reproducibility … does not
  outperform GAP": 10 hits; kept PD3 (no gain over GAP on orkut and roads); queued LLP.
- KIT author directory for Meyer–Sanders (ESA'98, Euro-Par'00 copies kept); the Elsevier
  text link was blocked by the local permission classifier and not retried.
- arXiv direct: 1411.1209, 2107.01350, 2109.00657, 2504.11652.
- Backward references followed from ρ-stepping, ordered GraphIt, Mind the Gap, AdaMW.

Triangles and centrality reader (Opus, high, with two helpers), 2026-11-30, as it reported:
- Crossref works/DOI for 16 identities (all resolved except the LIPIcs KADABRA DOI, 404);
  Crossref bibliographic search gave the HyperBall venue (ICDMW, 10.1109/icdmw.2013.10),
  GMS, the Oasis TOS extension and RRB. arXiv API: Bavarian has no arXiv id; abstracts of
  2604.08374, 2502.19205, 2403.02997, 2308.16744.
- Web search: MGT (KAIST lab copy, CUHK TODS'14 extension); Brandes (KOPS).
- Semantic Scholar `/citations`: LOTUS 10 (7 from 2023 on, none carded: GPU, PIM, tensor
  cores, streaming, datasets); HyperBall 51 (9 from 2023 on, none carded); KADABRA 95 (34
  from 2023 on; one frontier paper carded).
- Adjacent-community queries: "sketch-based closeness centrality estimation HyperBall
  ADS" (RRB, Akiba–Yano); "subgraph counting worst-case optimal join" (7 recent, none
  carded); "GPU multi-core approximate betweenness" (the IPDPS'20 MPI paper).
- Out-of-core query "out-of-core triangle counting SSD semi-external 2024/2025": nothing
  new on CPU (TC-Stream GPU, Graphyti, FlashGraph).
- Negative results: "triangle counting reproducibility GAP GBBS" (the CETC comparison);
  "betweenness approximation reproducibility deterministic" (no determinism study; Matta
  et al. 2019).
- Code: clones of laganlighter (GPL-3.0, no LOTUS code), oasis (no licence), peregrine,
  silvan, kadabra-orig; webgraph-rs hyperball.rs and gapbs tc.cc read.

Citation graph: the run of 2026-11-30 (`citegraph/seeds.txt`, 2 hops) failed on the
OpenAlex keyless budget and was stopped by PID; no output was kept. The pass is pending in
`queue.md`, to be run by the coordinator once an API key is in place (brief, third addendum).

## Continuation round, 2026-11-30 (area author, no subagents)

- Citation graph: triaged the coordinator's run
  (`/home/tux/graphlab/review-2026-12/citegraph/r2-kernels-seeds.tsv`, 23 seeds, 2 hops,
  5,176 candidates, top 400). All 400 read at title level; decisions in `queue.md`,
  section "Citation-graph triage". No new OpenAlex request was made.
- Owner downloads checked at the start and at the end: `papers/owner-downloads/` holds only
  `LINKS.html` and `LINKS.txt` (no PDF for r2). `papers/found/` (found.tsv) gave the
  r2 files: IISWC'21 reordering locality, FCPC'25 BFS and SSSP, IISWC'20 vertex
  reordering (routed to r5), GraphBLAS 1000/1037 (already carded), HoneyComb (missing for
  #51, not needed now), and a "GPOP TOPC" file that is arXiv v3 (see `missing.md` § 1).
- Fetched: http://scottbeamer.net/pubs/beamer-iiswc2015.pdf (author copy; 200).
- arXiv export API, one query (`ti:"page size management" AND ti:graph`): no hit.
- Crossref works/DOI for 4 records (the new cards).
- Code: cloned https://github.com/ucrparlay/toggle-tree at bcac0972 (MIT) into
  `/home/tux/graphlab/scratch/competitors/toggle-tree`; read index_set.h, k_core.h,
  breadth_first_search.h and the BFS-tree benchmark driver.
- Repository evidence read for the WCC conflict with the audit (C17):
  `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` (rows wcc-ram,
  wcc-stream), the per-run outputs `bench/work/semi-external/logs/wcc-stream/rep{1,2,3}.out`
  in the main checkout, `bench/specs/semi-external.toml`,
  `bench/results/components-kcore/20261127T010952Z-2510b9c16c0a.jsonl` (engine-wcc-large),
  `crates/everygraph-kernels/src/components.rs:42–175`, `run.rs:820–830`,
  `planner/cost.rs:553–555`, `examples/edge_map_bench.rs:25–35, 196–215`.
- Full reads this round: beamer-2017-propagation and lakhotia-2018-pcpm (from partial),
  beamer-2015-locality, koohi-2021-locality, chen-2025-fcpc-bfs, hu-2025-fcpc-sssp.

## Late papers (2026-11-30, branch `research/late-papers-b`)

- /home/tux/graphlab/papers/owner-downloads: ParK (BigData'14) and the journal Δ-stepping
  (J. Algorithms 2003), both read in full and copied to /home/tux/graphlab/papers/r2-kernels/.
  ParK confirms T6; the journal corrects the Δ-stepping card (light/heavy split not
  measured by its authors) and adds two P7 arms.

## Late papers, second round (2026-11-30, branch `research/late-papers-c`)

- /home/tux/graphlab/papers/owner-downloads: 13 PDFs read in full and copied to
  /home/tux/graphlab/papers/r2-kernels/ (sha256 in each card): FastCC, RRB, PKC, GoGraph
  (TKDE), Graptor, software-defined float formats, the IPDPS'24 side-cache paper,
  Fast-SCC, BFSBlitz, Hyb-Stepping, QPID, the deterministic work–depth SCC and McSherry
  2005. All were the expected papers; none was a duplicate.
- Crossref `works/{doi}/transform/application/x-bibtex` for the 8 new cards (one call
  each). The 5 upgraded cards already had records.
- FastCC's headline checked against its Table 3 by recomputation (per-graph mean of the
  12 baselines' times over FastCC's: TW 56.1×, UK 10.5×, K27 55.4×; best baseline
  1.28–3.06× on real graphs). Result in jia-2026-fastcc and T18.
