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

## Not done

- The citation graph's output is not triaged yet (run in progress at checkpoint 1).
- Pass 2 does not yet satisfy the stopping rule for the whole-product scope (PROTOCOL.md
  "Scope"): queries on query-engine analytics (Memgraph MAGE, FalkorDB), on Rust graph
  crates, and on map and visual tools were only started.
