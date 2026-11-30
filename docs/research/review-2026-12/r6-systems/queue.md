# r6-systems: queue

## Scope

- **Question.** Which systems overlap any part of what Everygraph is or plans to be
  (engine, kernels, communities, maps and viewer, queries and views, Python and CLI,
  formats and interop), where are they ahead, which techniques are worth taking, and
  what should we measure against?
- **Terms.** graph analytics system, graph database analytics, graph data science,
  graph OLAP, analytical view, projection, CSR snapshot, embedded graph database,
  network analysis library, out-of-core graph processing on one machine, Graphalytics,
  GDS, NetworkX backend, Arrow CSR, icebug, LadybugDB, Kùzu, NeuG, GraphScope,
  ArcadeDB, DuckPGQ, GQL, dataframe graph, graph visualization at scale.
- **Inclusion.** Maintained systems (a release or commit in 2025-2026) that run on one
  machine, and papers or vendor pages that describe their design or measure them. A
  system is in when it overlaps at least one stage of our workflow.
- **Exclusion.** Distributed-only systems (no single-machine mode worth comparing);
  GPU-only systems (ideas only, owned by r2); research prototypes whose technique is owned
  by another area (r1 out-of-core frameworks, r2 kernel libraries, r4 layout and
  visual tools, r5 formats): those get a row in the landscape and a pointer, not a card
  here. Closed cloud services without a public design.
- **Scale.** focused-sota for papers (systems are mostly software); every maintained
  overlapping system gets at least a landscape row with a source.
- **Stopping rule.** Two search passes with different query families that add no system
  or technique that changes a decision; the anti-echo-chamber checks of PROTOCOL.md done.
- **Status at checkpoint 1.** Not saturated. The frontier left is the `pending` rows.

## Candidates

Decision values: accepted (carded), pending, rejected: reason, owned: area, missing.

| Title | Id | Found via | Decision |
|---|---|---|---|
| ArcadeDB graph OLAP engine (code) | arcadedb-2026 | AREAS seed | accepted |
| ArcadeDB Graphalytics platform and benchmarks | arcadedb-graphalytics-2026 | AREAS seed | accepted |
| ArcadeDB in Python (SciPy 2026) | arXiv:2611.07971 | AREAS seed | accepted (kim-2026-arcadedb) |
| LadybugDB and the algo extension | ladybugdb-2026 | AREAS seed | accepted |
| Icebug | icebug-2026 | AREAS seed | accepted |
| icebug-format | icebug-format-2026 | Icebug README | accepted |
| Bugscope | bugscope-2026 | AREAS seed | accepted |
| NeuG and GDS extension | neug-2026 | AREAS seed | accepted |
| GraphScope | graphscope-2026 | AREAS seed | accepted (secondary) |
| Neo4j GDS | neo4j-gds-2026 | AREAS seed | accepted |
| Graphistry / GFQL | pygraphistry-2026 | AREAS seed | accepted |
| NetworKit (code, 2016, 2022) | networkit-2026 | AREAS seed | accepted |
| igraph | igraph-2026 | AREAS seed | accepted (code); paper pending |
| graph-tool | graph-tool-2026 | AREAS seed | accepted |
| LAGraph, SuiteSparse:GraphBLAS, python-graphblas | szarnyas-2021-lagraph | AREAS seed | accepted |
| NetworkX backends | networkx-backends-2026 | AREAS seed | accepted (secondary) |
| sparx (Rust, mmap) | sparx-2026 | web search Q3 | accepted (README); code read pending |
| graphframes-rs on DataFusion | sinchenko-2026-graphframes-rs | web search Q3 | accepted |
| DuckGQL (duckdb-gql) | iyer-2026-duckgql | web search Q7 | accepted (README); code read pending |
| GraphAlg / AvantGraph | arXiv:2601.06705 | web search Q1 | accepted (abstract); full read pending |
| Robust Recursive Query Parallelism in GDBMSs (Kùzu) | arXiv:2508.19379 | web search Q4 | accepted (partial, subagent) |
| KÙZU Graph Database Management System (CIDR 2023) | title | web search Q4 | pending: full read |
| igraph paper (Antonov et al. 2023) | arXiv:2311.10260 | web search Q9 | accepted (in igraph-2026, full) |
| Revisiting Graph Analytics Benchmark (Meng et al. 2025) | 10.1145/3725345; arXiv:2506.21811 | web search Q12 | accepted (meng-2025-revisiting, partial) |
| SoK: The Faults in our Graph Benchmarks | arXiv:2404.00766 | web search Q12 | owned: r7 (measurement); already cited by m8-03 |
| LDBC Graphalytics (Iosup et al. VLDB 2016) and spec | 10.14778/3007263.3007270; arXiv:2011.15028 | citegraph seed | pending: re-read for the run rules (m1-20 read the spec) |
| DuckPGQ (current, DuckDB 2.0) | github cwida/duckpgq-extension | earlier review | accepted (duckpgq-2026); the CIDR 2023 paper pending |
| onager (DuckDB extension on Graphina) | github CogitatorTech/onager | web search Q10 | rejected for a card: early development, no numbers, no determinism or memory statement (README read 2026-11-30); landscape row |
| graph-bench (GrafeoDB) | github GrafeoDB/graph-bench | earlier review, web search Q8 | accepted (grafeo-2026-graph-bench, README); results files pending |
| Grafeo engine | github GrafeoDB/grafeo | earlier review | accepted (grafeo-2026) |
| Memgraph (storage, memory limits) | vendor docs | ArcadeDB harness; query subagent | accepted (memgraph-2026-storage, docs); MAGE algorithms pending |
| FalkorDB (GraphBLAS inside) | vendor | ArcadeDB harness | pending: landscape row only |
| ArangoDB, HugeGraph/Vermeer | vendor | ArcadeDB harness | rejected: distributed or Pregel jobs; behind in the vendor table |
| Raphtory | github Pometry/Raphtory | earlier review | owned: r9 (temporal) |
| Kaskade, Graphsurge | papers | earlier review | owned: r9 / r11 (view materialization) |
| pggraph design (PostgreSQL extension) | pgxn | web search Q7 | pending: design read (derived-state contract) |
| Adaptive update handling for graph HTAP | 10.1007/s10619-023-07428-y | web search Q7 | owned: r9 |
| CSR++ | paper | web search Q7 | owned: r9 |
| rustworkx | github Qiskit/rustworkx | lab F2 | pending: landscape row (lab measured it) |
| petgraph | crates.io | own knowledge of the Rust ecosystem | pending: landscape row |
| arrow-graph crate | crates.io | web search Q3 | rejected: re-checked 2026-11-30: last push 2025-06-24, 8 stars, README still lists PageRank and Leiden as "coming soon" |
| Tempest | github teapot-co/tempest | web search Q9 | rejected: re-checked 2026-11-30: last push 2017-06-21 (unmaintained) |
| Graphyti / FlashGraph | arXiv:1907.03335 | web search Q9 | owned: r1 |
| Planar, MiniGraph, ACGraph | PVLDB 18, PVLDB 16, arXiv:2511.07886 | web search Q11 | owned: r1 |
| GraphRTX (SIGMOD 2026) | 10.1145/3802070 | web search Q11 | rejected: GPU ray-tracing cores |
| cuGraph, Gunrock | github | AREAS seed | owned: r2 (ideas only); subagent gave no read |
| GAP, GBBS, Ligra, Galois, Gemini | various | citegraph seeds | owned: r2 |
| Gephi, Gephi Lite, Graphia, Cytoscape, Tulip, Cosmograph, cosmos.gl, MSAGL.js | various | web search Q13 | owned: r4; landscape rows in synthesis |
| Carina (out-of-core graph viz on SQLite) | paper | web search Q13 | owned: r4 |
| Apache GraphAr | github apache/incubator-graphar | earlier review | owned: r5 |
| Neo4j Aura Graph Analytics (serverless) | vendor | neo4j-gds card | rejected: cloud service, no public design |
| Amazon Neptune Analytics, TigerGraph | vendor | own knowledge | rejected: cloud or distributed, no single-machine product to measure |
| Apache AGE, JanusGraph, NebulaGraph | vendor | own knowledge | rejected: OLTP or distributed, no analytics overlap |
| Uncovering Systematic Blind Spots in Graph Database Testing | arXiv:2611.07754 | web search Q5 | owned: r7 (found 19 NeuG bugs) |
| GraphFrames (Dave et al. 2016) | 10.1145/2960414.2960416 | citegraph seed | pending: low; join-based graph analytics baseline |
| NetworkX (Hagberg et al. 2008) | title | citegraph seed | rejected: no decision rests on it; the dispatch docs are carded |
| Davis, Algorithm 1000 and 1037 (SuiteSparse:GraphBLAS) | 10.1145/3322125; 10.1145/3577195 | LAGraph card | missing (ACM blocks scripts) |
| LadybugDB query path | code | query subagent | accepted (ladybugdb-2026-querypath) |
| ArcadeDB GAV query operators and CCH | code | query subagent | accepted (arcadedb-2026-gavquery) |
| Neo4j store formats and GQL conformance | vendor docs | query subagent | accepted (neo4j-2026-storage, secondary) |
| Columnar Storage and List-based Processing for Graph DBMSs | arXiv:2103.02284 | query subagent | accepted (gupta-2021-columnar) |
| WebGraph: The Next Generation (Is in Rust) | 10.1145/3589335.3651581 | query subagent | accepted (fontana-2024-webgraphrs) |
| Zuckerli | arXiv:2009.01353 | query subagent | accepted (versari-2020-zuckerli) |
| Copy, Predict, Code the Rest | arXiv:2605.21510 | query subagent | accepted (dubuisson-2026-cpc) |
| Ligra+ | DCC 2015 | query subagent | accepted (shun-2015-ligraplus) |
| Stream VByte | arXiv:1709.08990 | query subagent | accepted (lemire-2018-streamvbyte) |
| Techniques for Inverted Index Compression | arXiv:1908.10598 | query subagent | accepted (pibiri-2021-invidx) |
| Fast, Parallel, and Scalable Differential Graph Compression (Cologni, Vigna) | 10.1007/978-3-032-27193-8_7 | query subagent | missing (paywalled, no arXiv copy) |
| Kaskade | arXiv:1906.05162 | query subagent | accepted (trindade-2020-kaskade) |
| Graph Pattern Matching in GQL and SQL/PGQ | arXiv:2112.06217 | query subagent | accepted (deutsch-2022-gpml) |
| GPC (Francis et al., PODS 2023) | arXiv:2210.16580 | deutsch-2022-gpml leads | pending |
| PostgreSQL 19 graph patterns (LDBC blog) | ldbcouncil.org | query subagent | accepted (eremeev-2026-pg19, secondary) |
| Google Spanner Graph | vendor docs | query subagent | rejected: closed cloud service; GQL selector list only |
| Highway Labelling | arXiv:1812.02363 | query subagent | accepted (farhan-2019-highway) |
| Query-by-Sketch | arXiv:2104.09733 | query subagent | accepted (wang-2021-qbs) |
| Pruned Landmark Labeling | arXiv:1304.4661 | query subagent | accepted (akiba-2013-pll) |
| Fully Dynamic Shortest-Path Distance Query Acceleration (Hayashi et al. CIKM 2016) | 10.1145/2983323.2983731 | farhan-2019 Table 2 | missing (ACM) |
| Scaling Up Distance Labeling on Graphs with Core-Periphery Properties (Li et al. SIGMOD 2020) | 10.1145/3318464.3389748 | query subagent | missing (ACM; open copy not searched yet) |
| Partitioned Elias-Fano Indexes (Ottaviano, Venturini, SIGIR 2014) | 10.1145/2600428.2609615 | query subagent | missing (ACM); numbers used through pibiri-2021 |
| The Price of Random Access: Measuring Block Granularity Across Four Compressed Formats (Shavidze) | arXiv:2609.16731 | downloaded by the query subagent, not reported | pending: read |
| Masked VByte | arXiv:1503.07387 | query subagent | owned: r5 |
| Aspen C-trees (Dhulipala et al. PLDI 2019) | arXiv:1904.08380 | query subagent | pending: hot/cold chunked lists (also r9) |
| Graph compression survey (Besta et al.) | arXiv:1806.01799 | query subagent | owned: r5 |
| k2-trees (Brisaboa, Ladra, Navarro) | SPIRE 2009 | query subagent | owned: r5 |
| TigerGraph: A Native MPP Graph Database | arXiv:1901.08248 | query subagent | rejected: distributed MPP design |
| Groß, ten Wolde, Boncz, factorized joins (CIDR 2025) | title | duckpgq-2026 | pending |
| citegraph run 1 candidates | citegraph/out.tsv | citegraph | pending: triage after the run ends |
