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
- **Status at checkpoint 3 (2026-11-30).** Saturated for decisions, not for the whole
  literature: see search-log.md, "Saturation". The frontier left is the `pending` rows.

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
| GraphAlg / AvantGraph | arXiv:2601.06705 | web search Q1 | accepted (degraaf-2026-graphalg, full read 2026-11-30) |
| Robust Recursive Query Parallelism in GDBMSs (Kùzu) | arXiv:2508.19379 | web search Q4 | accepted (chakraborty-2025-recursive, full read 2026-11-30; one safe claim corrected) |
| KÙZU Graph Database Management System (CIDR 2023) | title | web search Q4 | accepted (feng-2023-kuzu, full) |
| igraph paper (Antonov et al. 2023) | arXiv:2311.10260 | web search Q9 | accepted (in igraph-2026, full) |
| Revisiting Graph Analytics Benchmark (Meng et al. 2025) | 10.1145/3725345; arXiv:2506.21811 | web search Q12 | accepted (meng-2025-revisiting, partial) |
| SoK: The Faults in our Graph Benchmarks | arXiv:2404.00766 | web search Q12 | owned: r7 (measurement); already cited by m8-03 |
| LDBC Graphalytics (Iosup et al. VLDB 2016) and spec | 10.14778/3007263.3007270; arXiv:2011.15028 | citegraph seed | pending: re-read for the run rules (m1-20 read the spec) |
| DuckPGQ (current, DuckDB 2.0) | github cwida/duckpgq-extension | earlier review | accepted (duckpgq-2026); the CIDR 2023 paper accepted (tenwolde-2023-duckpgq, full) |
| onager (DuckDB extension on Graphina) | github CogitatorTech/onager | web search Q10 | rejected for a card: early development, no numbers, no determinism or memory statement (README read 2026-11-30); landscape row |
| graph-bench (GrafeoDB) | github GrafeoDB/graph-bench | earlier review, web search Q8 | accepted (grafeo-2026-graph-bench, README); results files pending |
| Grafeo engine | github GrafeoDB/grafeo | earlier review | accepted (grafeo-2026) |
| Memgraph (storage, memory limits) | vendor docs | ArcadeDB harness; query subagent | accepted (memgraph-2026-storage, docs); MAGE accepted (memgraph-2026-mage, code) |
| FalkorDB (GraphBLAS inside) | github FalkorDB/FalkorDB | ArcadeDB harness | accepted (falkordb-2026, code) |
| ArangoDB, HugeGraph/Vermeer | vendor | ArcadeDB harness | rejected: distributed or Pregel jobs; behind in the vendor table |
| Raphtory | github Pometry/Raphtory | earlier review | owned: r9 (temporal) |
| Kaskade, Graphsurge | papers | earlier review | owned: r9 / r11 (view materialization) |
| pggraph design (PostgreSQL extension) | pgxn | web search Q7 | pending: design read (derived-state contract) |
| Adaptive update handling for graph HTAP | 10.1007/s10619-023-07428-y | web search Q7 | owned: r9 |
| CSR++ | paper | web search Q7 | owned: r9 |
| rustworkx | github Qiskit/rustworkx | lab F2 | landscape row only (synthesis § 2): 0.18.1 (2026-07-29), Apache-2.0; rustworkx-core has no community detection; PageRank in src/link_analysis.rs; no card: no decision rests on it |
| petgraph | crates.io; docs.rs | own knowledge of the Rust ecosystem | landscape row only: 0.8.3 (2025-09-30), MIT/Apache-2.0; algo module has page_rank, SCC, shortest paths, flows, isomorphism; no community detection, k-core or triangles; no card |
| arrow-graph crate | crates.io | web search Q3 | rejected: re-checked 2026-11-30: last push 2025-06-24, 8 stars, README still lists PageRank and Leiden as "coming soon" |
| Tempest | github teapot-co/tempest | web search Q9 | rejected: re-checked 2026-11-30: last push 2017-06-21 (unmaintained) |
| Graphyti / FlashGraph | arXiv:1907.03335 | web search Q9 | owned: r1 |
| Planar, MiniGraph, ACGraph | PVLDB 18, PVLDB 16, arXiv:2511.07886 | web search Q11 | owned: r1 |
| GraphRTX (SIGMOD 2026) | 10.1145/3802070 | web search Q11 | rejected: GPU ray-tracing cores |
| cuGraph, Gunrock | github | AREAS seed; citegraph #6, #14 | owned: r2 (ideas only, GPU). Both maintained (pushed 2026-11-27 and 2026-10-31, Apache-2.0). No card here: GPU-only systems are excluded by Scope; MAGE wraps cuGraph's Leiden (memgraph-2026-mage) |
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
| GPC (Francis et al., PODS 2023) | arXiv:2210.16580; 10.1145/3584372.3588662 | deutsch-2022-gpml leads | accepted (francis-2023-gpc, partial: the theory proofs not needed) |
| PostgreSQL 19 graph patterns (LDBC blog) | ldbcouncil.org | query subagent | accepted (eremeev-2026-pg19, secondary) |
| Google Spanner Graph | vendor docs | query subagent | rejected: closed cloud service; GQL selector list only |
| Highway Labelling | arXiv:1812.02363 | query subagent | accepted (farhan-2019-highway) |
| Query-by-Sketch | arXiv:2104.09733 | query subagent | accepted (wang-2021-qbs) |
| Pruned Landmark Labeling | arXiv:1304.4661 | query subagent | accepted (akiba-2013-pll) |
| Fully Dynamic Shortest-Path Distance Query Acceleration (Hayashi et al. CIKM 2016) | 10.1145/2983323.2983731 | farhan-2019 Table 2 | accepted; hayashi-2016-dynamicdistance, read in full (owner download, late papers f) |
| Scaling Up Distance Labeling on Graphs with Core-Periphery Properties (Li et al. SIGMOD 2020) | 10.1145/3318464.3389748 | query subagent | accepted; li-2020-coretree, read in full (owner download, late papers f) |
| Partitioned Elias-Fano Indexes (Ottaviano, Venturini, SIGIR 2014) | 10.1145/2600428.2609615 | query subagent | missing (ACM); numbers used through pibiri-2021 |
| The Price of Random Access: Measuring Block Granularity Across Four Compressed Formats (Shavidze) | arXiv:2609.16731 | downloaded by the query subagent, not reported | rejected: abstract and introduction read 2026-11-30; it measures LZ77/zstd archive blocks, not graph adjacency (no mention of graphs); no bearing on T6 |
| Masked VByte | arXiv:1503.07387 | query subagent | owned: r5 |
| Aspen C-trees (Dhulipala et al. PLDI 2019) | arXiv:1904.08380 | query subagent | owned: r9. Abstract and §1 read 2026-11-30: chunked purely-functional trees, all in RAM, 1.4× slower than Ligra+ on average; no hot/cold or partial residency, so nothing for emphasis 1 |
| Graph compression survey (Besta et al.) | arXiv:1806.01799 | query subagent | owned: r5 |
| k2-trees (Brisaboa, Ladra, Navarro) | SPIRE 2009 | query subagent | owned: r5 |
| TigerGraph: A Native MPP Graph Database | arXiv:1901.08248 | query subagent | rejected: distributed MPP design |
| Groß, ten Wolde, Boncz, factorized joins (CIDR 2025) | vldb.org/cidrdb/papers/2025/p21-gro.pdf | duckpgq-2026 | accepted (gross-2025-factorization, full) |
| citegraph run 1 candidates | citegraph/out.tsv | citegraph | superseded by the coordinator's run (section below) |
| clust-libreville-rs (deterministic parallel Leiden, Rust) | github btraven00/clust-libreville-rs | r3-communities card | accepted (clustlibreville-2026-systems, pointer card) |
| Scaling down to scale up: benchmarking single-machine graph processing frameworks in a hardware-constrained environment (Loukil, Sfaxi, Robbana, Computing 2025) | 10.1007/s00607-025-01510-2 | found.tsv (another area) | missing: closed (OpenAlex is_oa false); already in owner-downloads.tsv; added to missing.md |
| GRBench: graph-relational benchmark (Liu et al. 2026) | arXiv:2608.31027 | citegraph #302 | rejected for a card: abstract, §5 and §6 observations skimmed; compares AGE, AgensGraph, DuckPGQ, OrientDB, Kùzu on graph-relational queries; relevant only to the m9-03 bridge, which it does not change (DuckPGQ low latency on its H-series) |

## Citation graph: coordinator run (r6-systems-seeds.tsv), triaged 2026-11-30

Source: `/home/tux/graphlab/review-2026-12/citegraph/r6-systems-seeds.tsv`, 400 candidates,
2 hops from the 23 seeds in `citegraph/seeds.txt`. The list is dominated by single-machine
and distributed processing frameworks, GPU and accelerator papers, and dynamic-graph
stores. Those belong to other areas by the Scope block. Each row below is a group, with
the candidate numbers (`#`, the row in the TSV). Found via: citegraph (coordinator run).

| Group | Candidates (#) | Decision |
|---|---|---|
| Out-of-core single-machine frameworks: X-Stream, GridGraph, GraphChi, Mosaic, FlashGraph, TurboGraph, Chaos, GraFBoost, G-Store, Graphene, Wonderland, LUMOS-type, Blaze, CAVE, Gem, LOSC, ACGraph, "Load the edges you need", "Squeezing out all the value", hybrid update strategy, MiniGraph, PRAM single machine, I/O-efficient SSD preprocessing, out-of-core survey 2026 | 1-4, 18, 25, 28, 37, 60, 73, 111, 95, 125, 132, 153, 192, 222, 248, 256, 267, 307, 308, 315, 334, 347 | owned: r1 |
| Shared-memory kernel frameworks and algorithms: Ligra, Galois-type, GBBS, GAP evaluation, GraphMat, Green-Marl, GraphIt, GPOP, propagation blocking, push/pull, Δ-stepping and SSSP, connectivity, SCC, k-core, triangle counting, BC, semisort, reordering, NUMA, caches, SIMD, PASGAL, Wasp | 7-8, 15, 20, 22, 33-34, 41, 44, 54, 57, 63, 68, 71, 79, 85-87, 91, 93, 98, 102-103, 113, 129-130, 134, 137, 141, 146, 148, 162, 167, 175, 193, 207-208, 218, 231, 236, 252, 255, 260, 268, 276, 287, 319, 323, 336, 340, 370, 387, 77, 198-199, 216, 279 | owned: r2 |
| GPU, FPGA, PIM and other accelerators (incl. Gunrock, cuGraph-adjacent, tensor cores) | 6, 14, 24, 31-32, 35, 38, 43, 46, 49-51, 55-56, 61, 64, 76, 81, 89, 94, 97, 107-108, 110, 117-118, 136, 142, 144, 163, 169, 182, 185-186, 190, 200, 206, 213, 215, 219, 226, 240, 261-263, 266, 280, 300-301, 303, 309-310, 316, 320, 325, 328, 349-350, 357, 359, 361, 386, 389-390, 394-395 | rejected: GPU or hardware; Scope excludes them (r2 takes ideas only) |
| Distributed and cloud systems: Pregel, PowerGraph, PowerLyra, GraphX, Gemini-type, Gluon, Mizan, Trinity, GPS, Blogel, Giraph at Facebook, Chaos, GraM, ShenTu, Arabesque, Naiad, GraphLab, FaaSGraph, TD-Orch, DMG, GeaFlow, RAGraph, TianheGraph, graph partitioning | 12-13, 19, 27, 29, 36, 39, 53, 62, 65-67, 69, 72, 88, 90, 100-101, 104-106, 109, 114, 139-140, 143, 145, 149-150, 157-161, 165-166, 170, 174, 184, 188-189, 217, 220, 244, 251, 274, 281-284, 286, 296, 314, 330, 333, 348, 351, 363, 371, 373, 382, 393, 399 | rejected: distributed-only (Scope) |
| Dynamic and streaming graph stores: Teseo, STINGER, Sortledton, RisGraph, LiveGraph, Aspen (#250), PaC-trees, CPMA, Terrace, PCSR, LSMGraph, Spruce, RadixGraph, GTX, LSGraph, GastCoCo, DGAP, XPGraph, CuckooGraph, RapidStore, BYO, dynamic-graph surveys, KickStarter, GraphBolt, DZiG, IncBoost, CommonGraph, Kineograph, Chronos, ImmortalGraph | 10, 21, 26, 30, 40, 45, 47, 59, 75, 78, 80, 82, 84, 119-122, 126-128, 181, 195, 202, 205, 209, 221, 224-225, 229, 234, 241, 250, 254, 264, 270, 278, 304, 306, 313, 317-318, 321, 326, 331-332, 335, 339, 341-343, 352-353, 356, 362 | owned: r9 (r5 for the compressed containers) |
| Compression and formats: WebGraph I, Ligra+ (#16, carded), layered label propagation, Log(graph), SpZip | 9, 16, 112, 238, 257 | owned: r5 (Ligra+ carded here for T6) |
| Graph mining and pattern systems: AutoMine, Fractal, Peregrine, Pangolin, Sandslash, GraphMineSuite, Tesseract, subgraph-matching survey, EmptyHeaded (#58, #96) | 52, 58, 96, 99, 124, 147, 233, 237, 239, 243, 355, 388, 400 | rejected: subgraph mining is not in our plan; EmptyHeaded's WCO-join idea is covered by feng-2023-kuzu and gross-2025-factorization |
| GraphBLAS and linear algebra: CombBLAS, GraphBLAS C API, LAGraph 2019, GraphBLAS 2.0, Julia/Python GraphBLAS, Java GraphBLAS, C++ roadmap, standards, FastSV, linear-algebra CC, masked SpGEMM, HipMCL, Graph Algorithms in the Language of Linear Algebra, Finch, EDGE, MLIR sparse | 5, 92, 138, 151-152, 164, 171, 180, 187, 194, 196, 214, 227, 242, 249, 271, 288, 324, 327, 358, 377-381, 397-398 | owned: r2 (szarnyas-2021-lagraph is the r6 card) |
| GNN and ML systems | 133, 210, 230, 354, 360, 376, 383 | rejected: embeddings and GNN training are not planned |
| Other libraries: JGraphT (Java) | 48 | landscape row only (synthesis § 2 note): in-RAM Java library, no budget; no card |
| Graph databases and query side: Demystifying Graph Databases (#23), LDBC SNB Interactive and BI (#211, #273), Gremlin (#272), Knowledge Graphs (#235), Graph Database Interface (#74), concurrent analytical queries survey (#344), columnar storage (#374, carded), GRBench (#302) | 23, 74, 211, 235, 272-273, 302, 344, 374 | #374 accepted (gupta-2021-columnar); #302 see row above; #23 pending: low, a taxonomy survey (OA), only if the REPORT needs a GDBMS taxonomy; #211 and #273 owned: r7 (measurement) and m9-03; #74 rejected (distributed); #235, #272, #344 rejected: no decision rests on them |
| Benchmarks and landscape studies: Navigating the maze (#17), Revisiting Graph Analytics Benchmark (#191, carded), Making caches work (#11), GraphBIG (#155), case against specialized engines (#156), big graphs (#131), landscape analysis 2021 (#135), Scalability! but at what cost? (#277), Graph Challenge (#197, #311), FastCode (#42), API study (#83), taxonomy (#258), Big data on Spark (#269), Mind the Gap (#183), G-Bench (#352) | 11, 17, 42, 83, 131, 135, 155-156, 183, 191, 197, 258, 269, 277, 311 | #191 accepted (meng-2025-revisiting); #277 (COST) and #17 owned: r7 measurement (the COST rule is already in m3-26 practice); #156 pending: low (relational vs graph engines, the DuckPGQ thesis; feng-2023 and tenwolde-2023 cover the claim); #83 owned: r11 (API design); the rest rejected: no single-machine system or technique that changes a decision |
| Classic graph theory and network science (PageRank, BA model, small world, Erdős–Rényi, R-MAT, Kronecker, Twitter studies, betweenness definitions, Fibonacci heaps, Dijkstra) | 70, 115, 116, 168, 172-173, 176-179, 212, 275, 285, 289, 291-295, 297-299 | rejected: background, no system |
| Other (LLM decoding, NVM evaluation, uncertain graphs, primers, semantic relaxation, random walks, geometric graphs, privacy, software floats, Read-Only Semi-External model) | 123, 154, 201, 203-204, 223, 228, 232, 245-247, 253, 259, 265, 290, 305, 312, 322, 329, 337-338, 345-346, 364-369, 372, 375, 384-385, 391-392, 396 | rejected or owned: #392, #290, #247, #246 owned: r1 (semi-external, NVM); #232 and #385 owned: r2 (random walks); #375 (CSR++) owned: r9; #312 (GraphCSR) owned: r5; the rest rejected: off-scope |
