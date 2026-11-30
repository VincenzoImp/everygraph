# r6-systems: search log

All on 2026-11-30. "Web" is the WebSearch tool (US results); "fetch" is WebFetch; "gh" is
the GitHub CLI; code was read from shallow clones under
`/home/tux/graphlab/scratch/competitors/`.

## Pass 1: the seeded systems and product families

| # | Tool | Terms or target | Hits | Kept | Why |
|---|---|---|---|---|---|
| C1 | git clone | ArcadeData/arcadedb, ldbc_graphalytics_platforms_arcadedb, LadybugDB/ladybug, LadybugDB/extensions, Ladybug-Memory/icebug, icebug-format, LadybugDB/bugscope | 7 repos | 7 | AREAS seeds; commits in the cards |
| C2 | subagent clones | alibaba/neug, alibaba/GraphScope, neo4j/graph-data-science, graphistry/pygraphistry, networkit, igraph, graph-tool, LAGraph, python-graphblas, graphblas-algorithms, nx-parallel | 11 repos | 11 | AREAS seeds; two Opus subagents at medium effort read them; their reports are the source of the cards marked "subagent" |
| F1 | fetch | docs.arcadedb.com graph-olap | 1 | 1 | GAV contract |
| F2 | fetch | arcadedb.com/benchmarks | 1 | 1 | vendor numbers |
| F3 | fetch | blog.ladybugdb.com "flying solo"; docs.ladybugdb.com import/icebug | 0 | 0 | DNS failure (EAI_AGAIN); replaced by the repository's docs/icebug-disk.md and docs/design_arrow_csr_zero_copy.md |
| F4 | curl | arxiv.org/pdf/2611.07971 | 1 | 1 | read in full |
| F5 | gh release | LadybugDB/ladybug releases 0.19-0.23.1; Ladybug-Memory/icebug releases | 2 lists | 2 | version history after 0.23.0 |
| Q1 | web | LDBC Graphalytics 2026 results single machine graph analytics | 9 | 3 | ArcadeDB pages; GraphAlg (arXiv 2601.06705); ArcadeDB issue #11011. No audited 2026 Graphalytics results exist |
| Q2 | web | NeuG graph database GDS Friendster benchmark GraphBLAS Gemini | 9 | 3 | NeuG blog and repository; graph-bench PR #6 |
| Q3 | web | embedded graph analytics library Rust 2026 PageRank Leiden billion edges single machine | 9 | 2 | sparx; graphframes-rs. arrow-graph rejected (small). It also returned Everygraph itself |
| Q8 | web | Grafeo graph-bench embedded comparison ten databases results PageRank WCC | 9 | 1 | graph-bench repository (pending) |
| Q9 | web | "out-of-core" graph analytics Python library 2026 memory budget billion edges laptop | 9 | 2 | graphframes-rs (again), Graphyti (r1); Tempest rejected |
| Q10 | web | DuckDB graph algorithms extension 2026 PageRank Leiden onager OR duckpgq OR duckdb-gql | 10 | 2 | onager (pending), DuckPGQ docs |
| F6 | fetch | semyonsinchenko.github.io datafusion-graphs-cc-2 | 1 | 1 | graphframes-rs numbers |
| F7 | fetch | github.com/alexfaisca/sparx | 1 | 1 | README |

## Pass 2: technique and venue families, failures, adjacent communities

| # | Tool | Terms or target | Hits | Kept | Why |
|---|---|---|---|---|---|
| Q4 | web | Kuzu graph data science algorithms recursive joins frontier VLDB 2025 paper | 9 | 2 | Chakraborty and Salihoğlu PVLDB 2025; Kùzu tech report |
| Q5 | web | NeuG HTAP graph database arXiv 2026 GraphScope paper | 9 | 1 | no NeuG paper exists; arXiv 2611.07754 (r7) |
| F8 | fetch | arxiv.org/abs/2601.06705 | 1 | 1 | abstract |
| Q7 | web | graph database "analytical view" OR "graph projection" CSR snapshot incremental maintenance delta 2025 2026 | 9 | 3 | DuckGQL; pggraph design; graph-HTAP update handling (r9) |
| F9 | fetch | github.com/rahul-iyer/duckdb-gql | 1 | 1 | README |
| Q11 | web | VLDB 2026 OR SIGMOD 2026 graph analytics system single machine evaluation PageRank Friendster | 9 | 0 new | Planar, MiniGraph, ACGraph go to r1; GraphRTX rejected |
| Q12 | web (failure-seeking) | graph processing systems benchmark reproducibility study 2025 2026 results not reproducible PageRank comparison flawed | 9 | 2 | SoK (r7, already in m8-03); "Revisiting Graph Analytics Benchmark" (arXiv 2506.21811, pending) |
| F10 | fetch | arxiv.org/abs/2506.21811 | 1 | 1 | abstract |
| Q13 | web (adjacent community: visualization) | large graph visualization tool 2026 million nodes browser WebGPU Cosmograph Gephi Lite Graphia comparison | 9 | 0 cards | landscape rows for r4 (Cosmograph, cosmos.gl, Gephi Lite, Graphia, MSAGL.js, Carina) |
| CG1 | citegraph.py | 23 seeds (citegraph/seeds.txt), 2 hops, keywords in the command, max-citing 300 | see citegraph/ | see queue | started 14:35; OpenAlex returned some failed pages (run1.log) |

## Pass 3: the query side (scope added 2026-11-30)

One Opus subagent at medium effort read the plan files m7-01..m7-11, m9-03 and ADRs
0004, 0010, 0021, then code (LadybugDB 0.23.1, ArcadeDB, DuckPGQ @ a0f9bf3, Grafeo
@ 5e12db5, graph-tool), vendor docs (Neo4j, Memgraph, Spanner Graph, PostgreSQL 19.0
release notes) and papers from arXiv and open copies (Chakraborty 2025, Gupta 2021,
Fontana 2024 via HAL, Zuckerli, Dubuisson 2026, Ligra+, Stream VByte, Pibiri-Venturini,
Kaskade, Deutsch 2022, Highway Labelling, Query-by-Sketch, PLL). Its search terms were
not logged one by one; the sources are in the cards. I re-checked at the source: the
Stream VByte and Elias-Fano layout (eg-adjacency.md § 2; ef.rs:5-12) and DuckPGQ's
per-call allocation (shortest_path.cpp:80-85; duckpgq_utils.hpp:12).

| # | Tool | Terms or target | Kept | Why |
|---|---|---|---|---|
| Q14 | web (subagent) | GQL SQL/PGQ implementations 2026; PostgreSQL 19 GRAPH_TABLE | 3 | Neo4j conformance page, PG19 blog, Spanner Graph docs |
| Q15 | arXiv API (subagent) | Cologni Vigna differential graph compression | 0 | no open copy; missing.md |
| Q16 | web (subagent) | distance labelling Friendster landmarks | 3 | HL, QbS, PLL |

## Anti-echo-chamber checks (PROTOCOL.md § "When an area is covered")

- Seeds span project-specific (ArcadeDB, Ladybug, NeuG), seminal (NetworKit 2016,
  LAGraph, Graphalytics 2016, GAP, Ligra, Galois) and recent works (2025-2026): yes.
- Adjacent community: DataFusion and DuckDB (data engineering, Q9, Q10) and visualization
  (Q13): yes.
- Failure-seeking: Q12, and the failure of LadybugDB's extension traced in three
  independent places (our lab, ArcadeDB's harness, Bugscope's README): yes.
- Rejected near-misses looked at again: arrow-graph (last push 2025-06-24, PageRank and
  Leiden still "coming soon") and Tempest (last push 2017-06-21): rejections stand.
- Dominance: the numbers in this area come mostly from vendors (ArcadeData, Alibaba,
  Graphistry). That is stated in every card; no independent benchmark of these systems
  was found (Q1).

## Pass 4: continuation round (2026-11-30, after the usage reset)

No subagents. Owner downloads folder checked at the start and the end: only LINKS.html and
LINKS.txt, no new PDF for this area.

| # | Tool | Terms or target | Hits | Kept | Why |
|---|---|---|---|---|---|
| CG2 | triage | coordinator's `citegraph/r6-systems-seeds.tsv` (400 candidates, 2 hops) | 400 | 0 new cards | grouped by owner area in queue.md; no single-machine system or technique outside the cards already held changes a decision |
| F11 | curl | cidrdb.org CIDR 2023 p48 (Kùzu), p66 (DuckPGQ); arXiv 2210.16580, 1904.08380, 2601.06705, 2608.31027 | 6 | 6 | PDFs in /home/tux/graphlab/papers/r6-systems/round3/ |
| Q17 | web | Groß ten Wolde Boncz CIDR 2025 factorized joins linear-chained hash tables pdf | 9 | 1 | vldb.org/cidrdb/papers/2025/p21-gro.pdf |
| G1 | gh api | repos memgraph/mage, memgraph/memgraph, FalkorDB/FalkorDB, Qiskit/rustworkx, petgraph/petgraph, rapidsai/cugraph, gunrock/gunrock; search clust-libreville | 8 | 4 cards, 2 rows | maintenance dates and licences in the cards and queue |
| C3 | git clone (shallow) | FalkorDB/FalkorDB @ da6fc16 | 1 | 1 | algorithm procedures read |
| C4 | raw fetch | memgraph/memgraph @ 3814651: leiden.cpp, pagerank.cpp | 2 | 2 | seeding and summation order |
| F12 | fetch | docs.rs petgraph algo index | 1 | 1 | catalog of petgraph 0.8.3 |
| O1 | OpenAlex (owner key, 5 title searches; the keyless budget was spent) | Kùzu CIDR, DuckPGQ CIDR, Adaptive Factorization, GPC, GraphAlg | 5 | 3 records | Kùzu and DuckPGQ CIDR 2023 papers have no OpenAlex record; bib records from the proceedings PDFs |
| O2 | OpenAlex (one lookup) | doi 10.1007/s00607-025-01510-2 | 1 | 0 | closed; to missing.md |

## Anti-echo-chamber checks, continuation round

- **Seed spread.** The coordinator's graph started from 23 seeds spanning seminal
  (Ligra, GraphChi, Graphalytics 2016), project (Kùzu, NetworKit, igraph, LAGraph, DuckPGQ)
  and recent (GraphAlg 2026, ArcadeDB 2026) works. Its 400 candidates fall mostly in r1,
  r2, r9 and accelerators: the graph confirms the area boundary rather than adding systems.
- **Adjacent community.** Database systems (CIDR: Kùzu, DuckPGQ, factorized joins), database
  theory (GPC), and the Rust ecosystem (petgraph, rustworkx, clust-libreville-rs, FalkorDB's
  Rust runtime).
- **Failure-seeking.** The full read of `chakraborty-2025-recursive` contradicted one safe
  claim (the "2×" buffer-manager cost holds only for one source at 32 threads); corrected
  in the card and synthesis. GraphAlg's own Table 2 shows where it loses (CDLP, BFS on
  datagen-7_7/7_8). MAGE's Leiden and PageRank were checked for nondeterminism in code.
- **Near-misses re-checked.** arXiv 2609.16731 (rejected: not graphs); Aspen (no partial
  residency); GRBench (no change to m9-03); rustworkx and petgraph (rows, no cards).
- **Dominance.** Numbers still come mostly from vendors and authors of the systems; the
  only independent multi-system numbers found are DuckPGQ's and GraphAlg's own comparisons
  (also authors' benchmarks). Stated in the cards.

## Saturation

Reached for decisions, by the Scope stopping rule: pass 3 (query side) and pass 4
(citation graph, database-systems venues, Rust ecosystem) added no system or technique
that changes a takeaway beyond one correction (T-query numbers in § 10) and one narrowing
(deterministic Leiden is no longer ours alone). Not reached for the whole literature:
the frontier not expanded is
- `#23` Demystifying Graph Databases (survey, OA), `#156` "The case against specialized
  graph analytics engines" (CIDR 2015): pending, low;
- the closed sources in missing.md (two SuiteSparse:GraphBLAS papers, Cologni-Vigna,
  Hayashi, Li et al., partitioned Elias-Fano, "Scaling down to scale up");
- full reads of QbS, GPC, Deutsch, Zuckerli, Stream VByte, Kaskade, PLL, Gupta (partial
  reads; the takeaways that rest on them say so).

## Not done

- (Done in pass 4) The citation graph's output is triaged.
- Pass 2 does not yet satisfy the stopping rule for the whole-product scope (PROTOCOL.md
  "Scope"): queries on query-engine analytics (Memgraph MAGE, FalkorDB), on Rust graph
  crates, and on map and visual tools were only started.
