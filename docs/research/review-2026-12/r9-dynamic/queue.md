# r9-dynamic: queue

The only record of the frontier. Decisions: `accepted: card <id>` (read and carded),
`accepted: to read` (in scope, not yet carded), `rejected: <reason>`, `missing: <why>`
(searched, no legal copy; see missing.md), `pending` (not yet triaged or not yet searched).

## Scope

- **Question.** What must Everygraph's core (the `.eg` container, ids, result keys,
  provenance, invalidation) reserve now so that appends, retractions, snapshots, time
  windows and incremental results need no format break later? Which storage,
  recomputation, temporal and map-stability techniques fit a read-mostly, deterministic,
  single-machine engine that grows by batches?
- **Plan issues covered.** m7-05 (temporal windows now, segments designed), m9-04
  (temporal segments and incremental appends), m9-11 (compaction never changes a result);
  and the dynamic parts of m2-12 (artifact cache), m4-06 (hierarchy artifact), m5-02/m5-03
  (map identity after an update), m7-04 (views, zone maps), m2-01 (container § 13).
- **Terms.** dynamic graph storage, streaming graph, evolving graph, temporal graph,
  time-varying graph, link stream, contact sequence, LSM graph, multi-version CSR,
  snapshot, version, time travel, bitemporal, valid time, transaction time,
  out-of-order updates, incremental graph processing, dependency-driven, memoization,
  incremental view maintenance, Z-sets, differential dataflow, batch-dynamic,
  fully dynamic algorithms, dynamic community detection, incremental Leiden/Louvain,
  community tracking, mental map, dynamic graph drawing, stable treemap, row lineage,
  deletion vectors, history independence.
- **Adjacent communities.** Temporal databases (bitemporal models), lakehouse table
  formats (Iceberg, Delta, Lance), incremental view maintenance (DBSP, differential
  dataflow), stream processing (sliding-window aggregation), physics of temporal
  networks, dynamic graph drawing and treemaps.
- **Inclusion.** Works that define or measure: dynamic or temporal graph storage on one
  machine; snapshot and version mechanisms; incremental or multi-snapshot evaluation of
  analytic kernels; temporal semantics (windows, paths, deletions, intervals); stable
  layouts and identities after updates; formats whose versioning rules transfer to a
  single append-only file.
- **Exclusion.** GPU, FPGA, persistent-memory and other hardware-specific designs;
  distributed-only systems (ideas kept by override when they transfer); machine learning
  on dynamic graphs; continuous subgraph matching and pattern mining; random-walk
  engines; dynamic versions of algorithms outside the planned catalog.
- **Scale.** Full survey: 50 or more works read in full where the literature exists.
- **Stopping rule.** PROTOCOL.md "When an area is covered": two search passes with
  different query families and a snowball from the five most relevant works find no new
  technique that matters for a decision; anti-echo-chamber checks done; no pending row,
  or the unexpanded frontier listed as such.

## Seeds and carded works

| Title | Id | Found via | Decision |
|---|---|---|---|
| Parallel Batch-Dynamic Graph Connectivity (2019) | 10.1145/3323165.3323196 | seed list, earlier review, citation graph or pass 2 | accepted: card acar-2019-batchconnectivity (partial) |
| CommonGraph: Graph Analytics on Evolving Data (2023) | 10.1145/3575693.3575713 | seed list, earlier review, citation graph or pass 2 | accepted: card afarin-2023-commongraph (partial) |
| Analysis of Stable Vertex Values: Fast Query Evaluation Over An Evolving Graph (2025) | arXiv:2502.10579 | seed list, earlier review, citation graph or pass 2 | accepted: card afarin-2025-stablevalues (partial) |
| GraphTango: A Hybrid Representation Format for Efficient Streaming Graph Updates and Analysis (2022) | arXiv:2212.11935 | seed list, earlier review, citation graph or pass 2 | accepted: card ahmed-2022-graphtango (partial) |
| On the Application of Experimental Results in Dynamic Graph Drawing (2014) | CEUR-WS Vol-1244 (no DOI found in Crossref search) | seed list, earlier review, citation graph or pass 2 | accepted: card archambault-2014-dynamicgd (full) |
| Fast Incremental and Personalized PageRank (2010) | 10.14778/1929861.1929864 | seed list, earlier review, citation graph or pass 2 | accepted: card bahmani-2010-incrementalpagerank (partial) |
| The State of the Art in Visualizing Dynamic Graphs (2014) | EuroVis 2014 STAR (Eurographics digital library | seed list, earlier review, citation graph or pass 2 | accepted: card beck-2014-dynamicstar (partial) |
| Anti-Persistence on Persistent Storage: History-Independent Sparse Tables and Dictionaries (2016) | 10.1145/2902251.2902276 | seed list, earlier review, citation graph or pass 2 | accepted: card bender-2016-antipersistence (partial) |
| Practice of Streaming Processing of Dynamic Graphs: Concepts, Models, and Systems (2023) | 10.1109/TPDS.2021.3131677 | seed list, earlier review, citation graph or pass 2 | accepted: card besta-2023-streamingsurvey (partial) |
| LD-Leiden: Local Parallel Community Detection in Large Dynamic Networks (2025) | arXiv:2502.18497 | seed list, earlier review, citation graph or pass 2 | accepted: card bokov-2025-ldleiden (partial) |
| DBSP: Automatic Incremental View Maintenance for Rich Query Languages (2023) | 10.14778/3587136.3587137 | seed list, earlier review, citation graph or pass 2 | accepted: card budiu-2023-dbsp (partial) |
| Time-Varying Graphs and Dynamic Networks (2012) | 10.1080/17445760.2012.668546 | seed list, earlier review, citation graph or pass 2 | accepted: card casteigts-2012-tvg (partial) |
| Enabling Window-Based Monotonic Graph Analytics with Reusable Transitional Results for Pattern-Consistent Queries (MergeGraph) (2024) | 10.14778/3681954.3681979 | seed list, earlier review, citation graph or pass 2 | accepted: card chen-2024-mergegraph (partial) |
| Teseo and the Analysis of Structural Dynamic Graphs (2021) | 10.14778/3447689.3447708 | seed list, earlier review, citation graph or pass 2 | accepted: card deleo-2021-teseo (partial) |
| Delta Transaction Log Protocol (2026) | github:delta-io/delta@6a62fd86d58eea07a57720a80320b29f1130924e (PROTOCOL.md, 2026-09-30) | seed list, earlier review, citation graph or pass 2 | accepted: card delta-2026-protocol (partial) |
| Low-latency graph streaming using compressed purely-functional trees (2019) | 10.1145/3314221.3314598 | seed list, earlier review, citation graph or pass 2 | accepted: card dhulipala-2019-aspen (partial) |
| PaC-trees: supporting parallel and compressed purely-functional collections (2022) | 10.1145/3519939.3523733 | seed list, earlier review, citation graph or pass 2 | accepted: card dhulipala-2022-pactrees (partial) |
| RisGraph: A Real-Time Streaming System for Evolving Graphs to Support Sub-millisecond Per-update Analysis at Millions Ops/s (2021) | 10.1145/3448016.3457263 | seed list, earlier review, citation graph or pass 2 | accepted: card feng-2021-risgraph (partial) |
| Sortledton: a Universal, Transactional Graph Data Structure (2022) | 10.14778/3514061.3514065 | seed list, earlier review, citation graph or pass 2 | accepted: card fuchs-2022-sortledton (partial) |
| Automating Incremental Graph Processing with Flexible Memoization (Ingress) (2021) | 10.14778/3461535.3461550 | seed list, earlier review, citation graph or pass 2 | accepted: card gong-2021-ingress (partial) |
| Visualization of Varying Hierarchies by Stable Layout of Voronoi Treemaps (2014) | 10.5220/0004686200500058 | seed list, earlier review, citation graph or pass 2 | accepted: card hahn-2014-stablevoronoi (partial) |
| Chronos: A Graph Engine for Temporal Graph Analysis (2014) | 10.1145/2592798.2592799 | seed list, earlier review, citation graph or pass 2 | accepted: card han-2014-chronos (partial) |
| Recent Advances in Fully Dynamic Graph Algorithms – A Quick Reference Guide (2022) | 10.1145/3555806 | seed list, earlier review, citation graph or pass 2 | accepted: card hanauer-2022-dynamicsurvey (partial) |
| RapidStore: An Efficient Dynamic Graph Storage System for Concurrent Queries (2025) | arXiv:2507.00839 | seed list, earlier review, citation graph or pass 2 | accepted: card hao-2025-rapidstore (partial) |
| Temporal Networks (2012) | 10.1016/j.physrep.2012.03.001 | seed list, earlier review, citation graph or pass 2 | accepted: card holme-2012-temporal (partial) |
| AeonG: An Efficient Built-in Temporal Support in Graph Databases (2024) | 10.14778/3648160.3648187 | seed list, earlier review, citation graph or pass 2 | accepted: card hou-2024-aeong (partial) |
| Embedding, Clustering and Coloring for Dynamic Maps (2014) | 10.7155/jgaa.00315 | seed list, earlier review, citation graph or pass 2 | accepted: card hu-2014-dynamicmaps (partial) |
| BACH: Bridging Adjacency List and CSR Format using LSM-Trees for HGTAP Workloads (2025) | 10.14778/3718057.3718076 | seed list, earlier review, citation graph or pass 2 | accepted: card huang-2025-bach (partial) |
| Apache Iceberg Table Spec (format versions 1–4) (2026) | github:apache/iceberg@0ff724da9d835b11de2a472e80ddc45245c4010d (format/spec.md, 2026-11-21) | seed list, earlier review, citation graph or pass 2 | accepted: card iceberg-2026-spec (partial) |
| Tegra: Efficient Ad-Hoc Analytics on Evolving Graphs (2021) | usenix:nsdi21/presentation/iyer (no DOI) | seed list, earlier review, citation graph or pass 2 | accepted: card iyer-2021-tegra (partial) |
| Dynamic Graph Databases with Out-of-order Updates (2024) | 10.14778/3704965.3704984 | seed list, earlier review, citation graph or pass 2 | accepted: card khan-2024-oooupdates (partial) |
| Efficient Snapshot Retrieval over Historical Graph Data (2013) | 10.1109/ICDE.2013.6544892 | seed list, earlier review, citation graph or pass 2 | accepted: card khurana-2013-deltagraph (partial) |
| Storing and Analyzing Historical Graph Data at Scale (2016) | arXiv:1509.08960 | seed list, earlier review, citation graph or pass 2 | accepted: card khurana-2016-hgs (partial) |
| GraphOne: A Data Store for Real-time Analytics on Evolving Graphs (2019) | 10.1145/3364180 | seed list, earlier review, citation graph or pass 2 | accepted: card kumar-2019-graphone (partial) |
| Stream Graphs and Link Streams for the Modeling of Interactions over Time (2018) | 10.1007/s13278-018-0537-7 | seed list, earlier review, citation graph or pass 2 | accepted: card latapy-2018-streamgraphs (partial) |
| TVA: A Version-aware Temporal Graph Storage System for Real-time Analytics (2026) | arXiv:2607.00406 | seed list, earlier review, citation graph or pass 2 | accepted: card li-2026-tva (partial) |
| Maintaining Leiden Communities in Large Dynamic Graphs (2026) | arXiv:2601.08554 | seed list, earlier review, citation graph or pass 2 | accepted: card lin-2026-hitleiden (partial) |
| Parallel Batch-Dynamic Algorithms for k-Core Decomposition and Related Graph Problems (2022) | 10.1145/3490148.3538569 | seed list, earlier review, citation graph or pass 2 | accepted: card liu-2022-batchkcore (partial) |
| LLAMA: Efficient graph analytics using Large Multiversioned Arrays (2015) | 10.1109/ICDE.2015.7113298 | seed list, earlier review, citation graph or pass 2 | accepted: card macko-2015-llama, read in full (owner download, 2026-11-30) plus code |
| GraphBolt: Dependency-Driven Synchronous Processing of Streaming Graphs (2019) | 10.1145/3302424.3303974 | seed list, earlier review, citation graph or pass 2 | accepted: card mariappan-2019-graphbolt (full) |
| DZiG: Sparsity-Aware Incremental Processing of Streaming Graphs (2021) | 10.1145/3447786.3456230 | seed list, earlier review, citation graph or pass 2 | accepted: card mariappan-2021-dzig (partial) |
| Visualizing Dynamic Data with Maps (2011) | 10.1109/PACIFICVIS.2011.5742385 | seed list, earlier review, citation graph or pass 2 | accepted: card mashima-2011-dynamicmaps (partial) |
| Differential dataflow (2013) | cidrdb:cidr2013/Papers/CIDR13_Paper111 (no DOI | seed list, earlier review, citation graph or pass 2 | accepted: card mcsherry-2013-differential (partial) |
| Anti-persistence: History Independent Data Structures (2001) | 10.1145/380752.380844 | seed list, earlier review, citation graph or pass 2 | accepted: card naor-2001-antipersistence (partial) |
| Terrace: A Hierarchical Graph Container for Skewed Dynamic Graphs (2021) | 10.1145/3448016.3457313 | seed list, earlier review, citation graph or pass 2 | accepted: card pandey-2021-terrace (partial) |
| LSGraph: A Locality-centric High-performance Streaming Graph Engine (2024) | 10.1145/3627703.3650076 | seed list, earlier review, citation graph or pass 2 | accepted: card qi-2024-lsgraph (partial) |
| Bitemporal Property Graphs to Organize Evolving Systems (2021) | arXiv:2111.13499 | seed list, earlier review, citation graph or pass 2 | accepted: card rost-2021-bitemporal (partial) |
| Graphsurge: Graph Analytics on View Collections Using Differential Computation (2021) | 10.1145/3448016.3452837 | seed list, earlier review, citation graph or pass 2 | accepted: card sahu-2021-graphsurge (partial) |
| A Starting Point for Dynamic Community Detection with Leiden Algorithm (2024) | arXiv:2405.11658 | seed list, earlier review, citation graph or pass 2 | accepted: card sahu-2024-dfleiden (partial) |
| An Incrementally Expanding Approach for Updating PageRank on Dynamic Graphs (2024) | arXiv:2401.03256 | seed list, earlier review, citation graph or pass 2 | accepted: card sahu-2024-dfpagerank (partial) |
| Heuristic-based Dynamic Leiden Algorithm for Efficient Tracking of Communities on Evolving Graphs (2024) | arXiv:2410.15451 | seed list, earlier review, citation graph or pass 2 | accepted: card sahu-2024-heuristicleiden (partial) |
| Streaming Algorithms for k-core Decomposition (2013) | 10.14778/2536336.2536344 | seed list, earlier review, citation graph or pass 2 | accepted: card sariyuce-2013-streamingkcore (partial) |
| Constructing and Analyzing the LSM Compaction Design Space (2021) | 10.14778/3476249.3476274 | seed list, earlier review, citation graph or pass 2 | accepted: card sarkar-2021-lsmcompaction (partial) |
| Stable Treemaps via Local Moves (2018) | 10.1109/TVCG.2017.2745140 | seed list, earlier review, citation graph or pass 2 | accepted: card sondag-2018-stabletreemaps (partial) |
| Raphtory: The temporal graph engine for Rust and Python (2024) | 10.21105/joss.05940 | seed list, earlier review, citation graph or pass 2 | accepted: card steer-2023-raphtory (full (short paper) + code) |
| Revisiting the Design of In-Memory Dynamic Graph Storage (2025) | 10.1145/3709720 | seed list, earlier review, citation graph or pass 2 | accepted: card su-2025-revisiting (partial) |
| GraphZeppelin: Storage-Friendly Sketching for Connected Components on Dynamic Graph Streams (2022) | 10.1145/3514221.3526146 | seed list, earlier review, citation graph or pass 2 | accepted: card tench-2022-graphzeppelin (partial) |
| Automatic Algorithm Transformation for Efficient Multi-Snapshot Analytics on Temporal Graphs (2017) | 10.14778/3090163.3090166 | seed list, earlier review, citation graph or pass 2 | accepted: card then-2017-sams (partial) |
| Kairos: Efficient Temporal Graph Analytics on a Single Machine (2024) | arXiv:2401.02563 | seed list, earlier review, citation graph or pass 2 | accepted: card trindade-2024-kairos (partial) |
| Controlling Memory Footprint of Stateful Streaming Graph Processing (2021) | usenix:atc21/presentation/vaziri (no DOI | seed list, earlier review, citation graph or pass 2 | accepted: card vaziri-2021-memoryfootprint (partial) |
| Quantitative Comparison of Time-Dependent Treemaps (2020) | 10.1111/cgf.13989 | seed list, earlier review, citation graph or pass 2 | accepted: card vernier-2020-timetreemaps (partial) |
| KickStarter: Fast and Accurate Computations on Streaming Graphs via Trimmed Approximations (2017) | 10.1145/3037697.3037748 | seed list, earlier review, citation graph or pass 2 | accepted: card vora-2017-kickstarter (partial) |
| CPMA: An Efficient Batch-Parallel Compressed Set Without Pointers (2024) | 10.1145/3627535.3638492 | seed list, earlier review, citation graph or pass 2 | accepted: card wheatman-2023-cpma (partial) |
| BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers (2024) | 10.14778/3665844.3665859 | seed list, earlier review, citation graph or pass 2 | accepted: card wheatman-2024-byo (partial) |
| Path Problems in Temporal Graphs (2014) | 10.14778/2732939.2732945 | seed list, earlier review, citation graph or pass 2 | accepted: card wu-2014-temporalpaths (partial) |
| RadixGraph: A Fast, Space-Optimized Data Structure for Dynamic Graph Storage (2026) | arXiv:2601.01444 | seed list, earlier review, citation graph or pass 2 | accepted: card xie-2026-radixgraph (partial) |
| Exploring the Limits of Complexity: A Survey of Empirical Studies on Graph Visualisation (2018) | arXiv:1809.00270 | seed list, earlier review, citation graph or pass 2 | accepted: card yoghourdjian-2018-limits (partial) |
| Layph: Making Change Propagation Constraint in Incremental Graph Processing by Layering Graph (2023) | 10.1109/ICDE55515.2023.00212 | seed list, earlier review, citation graph or pass 2 | accepted: card yu-2023-layph (partial) |
| LSMGraph: A High-Performance Dynamic Graph Storage System with Multi-Level CSR (2024) | 10.1145/3698818 | seed list, earlier review, citation graph or pass 2 | accepted: card yu-2024-lsmgraph (partial) |
| Delta-Screening: A Fast and Efficient Technique to Update Communities in Dynamic Graphs (2021) | 10.1109/TNSE.2021.3067665 | seed list, earlier review, citation graph or pass 2 | accepted: card zarayeneh-2021-deltascreening (partial) |
| Incremental Sliding Window Connectivity over Streaming Graphs (2024) | arXiv:2406.06754 | seed list, earlier review, citation graph or pass 2 | accepted: card zhang-2024-slidingcc (partial) |
| LiveGraph: A Transactional Graph Storage System with Purely Sequential Adjacency List Scans (2020) | 10.14778/3384345.3384351 | seed list, earlier review, citation graph or pass 2 | accepted: card zhu-2020-livegraph (partial) |
| DynaMo: Dynamic Community Detection by Incrementally Maximizing Modularity (2019) | 10.1109/tkde.2019.2951419 | seed list, earlier review, citation graph or pass 2 | accepted: card zhuang-2019-dynamo (partial) |

| Incremental Graph Computations: Doable and Undoable (2017) | 10.1145/3035918.3035944 | missing.md → owner download (found.tsv) | accepted: card fan-2017-doable (full; TODS 2022 extension 10.1145/3500930 read 2026-11-30, owner download) |
| Position Paper: Bitemporal Dynamic Graph Analytics (2021) | 10.1145/3461837.3464514 | missing.md → owner download (found.tsv) | accepted: card halawa-2021-bitemporal (full) |

## Citation graph, pass 1 (Semantic Scholar, 2 hops; see search-log.md row 3)

First triage by rule on the title, then by hand for every row an override names. Rows still `pending` are the unexpanded frontier (synthesis § 11).

| Title | Id | Found via | Decision |
|---|---|---|---|
| A Comprehensive Survey on Dynamic Graph Processing: Storage and Analytics (2026) | 10.1109/TKDE.2026.3667713 | s2 2-hop, score 43.0, 20 links | accepted: card zhang-2026-dynsurvey (full; owner download 2026-11-30); coverage check done, no new decision-relevant system |
| GraphOne (2020) | 10.1145/3364180 | s2 2-hop, score 42.62, 19 links | accepted: card kumar-2019-graphone |
| The Current Landscape of Scalable Dynamic Graph Processing (2025) | 10.1109/ACCESS.2025.3596871 | s2 2-hop, score 35.94, 17 links | accepted: card dossantos-2025-landscape, read in full (owner download, 2026-11-30); coverage check |
| LLTGraph (predicting initial values for incremental PageRank on Giraph), cited as [59] in dos Santos et al. 2025 | – | backward from dossantos-2025-landscape | rejected: speeds up a float iteration from history; history-keyed results only (§ 5), and the method changes bits |
| LSGraph: A Locality-centric High-performance Streaming Graph Engine (2024) | 10.1145/3627703.3650076 | s2 2-hop, score 34.88, 16 links | accepted: card qi-2024-lsgraph |
| Bubble: Towards Scalable Evolving Graph Processing via Mini-Batch Sorting (2025) | 10.1145/3712285.3759897 | s2 2-hop, score 31.94, 15 links | accepted: card deng-2025-bubble (full; owner download 2026-11-30; venue is SC 2025, not ICS) |
| RadixGraph: A Fast, Space-Optimized Data Structure for Dynamic Graph Storage (2026) | 10.1145/3786686 | s2 2-hop, score 31.0, 13 links | accepted: card xie-2026-radixgraph |
| DCSR: A Fast Data Structure with Leaf-Oriented Locks for Streaming Graph Processing (2026) | 10.48786/edbt.2026.29 | s2 2-hop, score 30.0, 14 links | rejected: fine-grained lock-based in-memory container (same class as Sortledton/Teseo, covered by su-2025-revisiting) |
| Spruce: a Fast yet Space-saving Structure for Dynamic Graph Storage (2024) | 10.1145/3639282 | s2 2-hop, score 29.88, 13 links | accepted: card shi-2024-spruce (partial; owner download 2026-11-30); rejected as a technique |
| Tripoline: generalized incremental graph processing via graph triangle inequality (2021) | 10.1145/3447786.3456226 | s2 2-hop, score 27.69, 12 links | found (owner, /home/tux/graphlab/papers/found/10_1145_3447786_3456226.pdf); rejected for a full read: incremental point-to-point queries without per-query state; Everygraph's catalog has no standing point-to-point queries; abstract and found copy listed, not carded (2026-11-30) |
| WSGraph: A Framework for Tackling Redundant and Irregular Data Access in Streaming Graph Processing (2026) | 10.1145/3803023 | s2 2-hop, score 26.0, 12 links | rejected: cache/access optimisation for streaming processing; hardware-level, not a storage or semantics decision |
| PIE: Enabling Fast and Scalable Incremental Evolving Graph Analytics on Persistent Memory (2025) | 10.1145/3721145.3730419 | s2 2-hop, score 25.94, 11 links | rejected: persistent-memory incremental analytics; hardware-specific |
| GTX: A Write-Optimized Latch-free Graph Data System with Transactional Support (2024) | 10.48550/arxiv.2405.01418 | s2 2-hop, score 25.88, 12 links | rejected: transactional latch-free store; same class as Teseo/Sortledton, covered by su-2025-revisiting |
| TARIS: Scalable Incremental Processing of Time-Respecting Algorithms on Streaming Graphs (2024) | 10.1109/TPDS.2024.3471574 | s2 2-hop, score 25.88, 10 links | pending: time-respecting incremental algorithms (TPDS 2024); not yet searched for an open copy |
| JetStream: Graph Analytics on Streaming Data with Event-Driven Hardware Accelerator (2021) | 10.1145/3466752.3480126 | s2 2-hop, score 25.69, 12 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| SVSIG: Incremental Streaming Graph Processing with Source Vertex Suppression (2026) | 10.1145/3797905.3807850 | s2 2-hop, score 25.0, 11 links | rejected: incremental processing optimisation (source suppression) of the GraphBolt family; covered by mariappan-2019-graphbolt |
| {SNAP Datasets}: {Stanford} Large Network Dataset Collection (2014) | s2:404ae4a2b31d5c2184861cf702f953e47db40cab | s2 2-hop, score 24.25, 12 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| Ligra: a lightweight graph processing framework for shared memory (2013) | 10.1145/2442516.2442530 | s2 2-hop, score 24.19, 12 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| Aion: Efficient Temporal Graph Data Management (2024) | 10.48786/edbt.2024.43 | s2 2-hop, score 23.88, 11 links | found (owner, /home/tux/graphlab/papers/found/10_48786_edbt_2024_43.pdf); rejected for a full read: Neo4j-based temporal store with per-entity histories, same class as carded AeonG; no format or identity consequence (2026-11-30) |
| GraphFly: Efficient Asynchronous Streaming Graphs Processing via Dependency-Flow (2022) | 10.1109/SC41404.2022.00050 | s2 2-hop, score 23.75, 10 links | rejected: asynchronous dependency-flow streaming processing; the async family conflicts with determinism, covered by graphbolt/kickstarter cards |
| MEGA Evolving Graph Accelerator (2023) | 10.1145/3613424.3614260 | s2 2-hop, score 22.81, 9 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| TDGraph: a topology-driven accelerator for high-performance streaming graph processing (2022) | 10.1145/3470496.3527409 | s2 2-hop, score 22.75, 9 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Improving Streaming Graph Processing Performance using Input Knowledge (2021) | 10.1145/3466752.3480096 | s2 2-hop, score 22.69, 10 links | pending |
| GraSU: A Fast Graph Update Library for FPGA-based Dynamic Graph Processing (2021) | 10.1145/3431920.3439288 | s2 2-hop, score 22.69, 10 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| This Paper Is Included in the Proceedings of the 12th Usenix Symposium on Operating Systems Design and Implementation (osdi '16). Gemini: a Computation-centric Distributed Graph Processing System Gemini: a Computation-centric Distributed Graph Processing System (None) | s2:3231d62bec8e8cc1d837e85893889855767c3b13 | s2 2-hop, score 22.0, 11 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| UVVs: Identifying Unchanged Vertex Values in Evolving Graphs via Intersection-Union Analysis (2026) | 10.1109/IPDPS65963.2026.00021 | s2 2-hop, score 22.0, 9 links | missing: IPDPS 2026, no open copy; the arXiv 2025 version is local (stable vertex values, card afarin-2025-stablevalues) |
| CuckooGraph: A Scalable and Space-Time Efficient Data Structure for Large-Scale Dynamic Graphs (2024) | 10.1109/ICDE65448.2025.00099 | s2 2-hop, score 21.88, 10 links | rejected: hash-based in-memory dynamic container; covered by su-2025-revisiting class |
| Teseo and the Analysis of Structural Dynamic Graphs (2021) | 10.14778/3447689.3447708 | s2 2-hop, score 21.69, 10 links | accepted: card deleo-2021-teseo |
| SAGA-Bench: Software and Hardware Characterization of Streaming Graph Analytics Workloads (2020) | 10.1109/ISPASS48437.2020.00012 | s2 2-hop, score 21.62, 9 links | pending: streaming graph analytics benchmark; may matter for experiment design |
| LiveGraph (2019) | 10.14778/3384345.3384351 | s2 2-hop, score 21.56, 10 links | accepted: card zhu-2020-livegraph |
| IncBoost: Scaling Incremental Graph Processing for Edge Deletions and Weight Updates (2024) | 10.1145/3698038.3698524 | s2 2-hop, score 20.88, 9 links | rejected: incremental processing for deletions and weight updates in the distributed setting; deletions are not built |
| Packed Compressed Sparse Row: A Dynamic Graph Representation (2018) | 10.1109/HPEC.2018.8547566 | s2 2-hop, score 20.5, 9 links | pending: HPEC 2018 PCSR; author copy not found at the tried URL |
| Batch-Parallel Compressed Sparse Row: A Locality-Optimized Dynamic-Graph Representation (2024) | 10.1109/HPEC62836.2024.10938461 | s2 2-hop, score 19.88, 9 links | pending: HPEC 2024 BP-CSR (Wheatman family; CPMA and BYO carded) |
| GastCoCo: Graph Storage and Coroutine-Based Prefetch Co-Design for Dynamic Graph Processing (2023) | 10.14778/3704965.3704986 | s2 2-hop, score 19.81, 8 links | rejected: coroutine prefetch for dynamic graph storage; hardware-level |
| Meerkat: A Framework for Dynamic Graph Algorithms on GPUs (2023) | 10.1007/s10766-024-00774-z | s2 2-hop, score 19.81, 9 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| G-Bench: Fair Benchmarking to Support Innovations in Streaming Graph Systems (2023) | 10.1109/IPDPSW59300.2023.00040 | s2 2-hop, score 19.81, 9 links | pending: fair benchmarking of streaming graph systems |
| Achieving Sub-second Pairwise Query over Evolving Graphs (2023) | 10.1145/3575693.3576173 | s2 2-hop, score 19.81, 9 links | rejected: pairwise queries over evolving graphs with accelerators |
| Practice of Streaming and Dynamic Graphs: Concepts, Models, Systems, and Parallelism (2019) | 10.48550/arXiv.1912.12740 | s2 2-hop, score 19.56, 9 links | accepted: card besta-2023-streamingsurvey |
| Synergistic Analysis of Evolving Graphs (2016) | 10.1145/2992784 | s2 2-hop, score 19.38, 9 links | pending: multi-snapshot analysis (TACO 2016); open copy not searched |
| LHGstore: An In-Memory Learned Graph Storage for Fast Updates and Analytics (2026) | 10.1145/3770743.3804389 | s2 2-hop, score 19.0, 8 links | pending |
| FenixWalk: Adaptive Sampling for Large-Scale Dynamic Graphs on Heterogeneous Architectures (2026) | arXiv:2611.04683 | s2 2-hop, score 19.0, 8 links | rejected: random-walk engines; not in the planned catalog |
| SAGA: State-Aware Graph Analytics for Combinatorial Optimization on Dynamic Graphs (2026) | 10.1145/3806645.3807595 | s2 2-hop, score 19.0, 8 links | pending |
| Bingo: Radix-based Bias Factorization for Random Walk on Dynamic Graphs (2025) | 10.1145/3689031.3717456 | s2 2-hop, score 18.94, 8 links | rejected: random-walk engines; not in the planned catalog |
| A Parallel Packed Memory Array to Store Dynamic Graphs (2021) | 10.1137/1.9781611976472.3 | s2 2-hop, score 18.69, 8 links | pending: ALENEX 2021 PPMA (Wheatman family; CPMA and BYO carded) |
| Provably Efficient and Scalable Shared-Memory Graph Algorithms (2019) | s2:9bcf28c51114c3a81e348ebb89416bd3bf6527c6 | s2 2-hop, score 18.56, 9 links | rejected: Dhulipala's thesis; covered by aspen and batch-dynamic cards |
| Automatic Algorithm Transformation for Efficient Multi-Snapshot Analytics on Temporal Graphs (2017) | 10.14778/3090163.3090166 | s2 2-hop, score 18.44, 8 links | accepted: card then-2017-sams |
| A lightweight infrastructure for graph analytics (2013) | 10.1145/2517349.2522739 | s2 2-hop, score 18.19, 9 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| Kineograph: taking the pulse of a fast-changing and connected world (2012) | 10.1145/2168836.2168846 | s2 2-hop, score 18.12, 9 links | pending: EuroSys 2012 snapshot-based dynamic analytics; open copy not searched |
| Pregel: a system for large-scale graph processing (2010) | 10.1145/1807167.1807184 | s2 2-hop, score 18.0, 9 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| Survey on Key Technologies of Graph Processing Systems Based on Multi-core CPU and GPU Platforms (None) | s2:9d5f91b8e93e4e0194330447b0b8108fd5b08380 | s2 2-hop, score 18.0, 9 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| The essence of online data processing (2022) | 10.1145/3563320 | s2 2-hop, score 17.75, 8 links | pending: POPL 2022 theory of online processing; adjacent community |
| Optimizing the interval-centric distributed computing model for temporal graph algorithms (2022) | 10.1145/3492321.3519588 | s2 2-hop, score 17.75, 8 links | rejected: distributed interval-centric temporal processing |
| Controlling Memory Footprint of Stateful Streaming Graph Processing (2021) | s2:55543f62f1b68faa8a2de4665f1b6c2577735d76 | s2 2-hop, score 17.69, 8 links | accepted: card vaziri-2021-memoryfootprint |
| Position paper: bitemporal dynamic graph analytics (2021) | 10.1145/3461837.3464514 | s2 2-hop, score 17.69, 8 links | missing: GRADES-NDA 2021, ACM PDF blocks scripts (missing.md) |
| RisGraph: A Real-Time Streaming System for Evolving Graphs (2020) | 10.48550/arXiv.2004.00803 | s2 2-hop, score 17.62, 8 links | accepted: card feng-2021-risgraph |
| GraphIn: An Online High Performance Incremental Graph Processing Framework (2016) | 10.1007/978-3-319-43659-3_24 | s2 2-hop, score 17.38, 8 links | pending: Euro-Par 2016 incremental framework; open copy not searched |
| Bw-Graph: An Efficient Graph Storage System Harmonizing Topology-Aware Tree with Paged CSR (2026) | 10.1145/3802025 | s2 2-hop, score 17.0, 7 links | accepted: card wang-2026-bwgraph (partial; owner download 2026-11-30) |
| CISGraph: A Contribution-Driven Accelerator for Pairwise Streaming Graph Analytics (2025) | 10.23919/DATE64628.2025.10993039 | s2 2-hop, score 16.94, 7 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Leveraging On-demand Processing to Co-optimize Scalability and Efficiency for Fully-external Graph Computation (2024) | 10.1145/3701037 | s2 2-hop, score 16.88, 8 links | rejected: fully external static processing; r1/r8 scope |
| Towards Sufficient GPU-accelerated Dynamic Graph Management: Survey and Experiment (2024) | 10.14778/3712221.3712228 | s2 2-hop, score 16.88, 7 links | rejected: GPU |
| AFaVS: Accurate Yet Fast Version Switching for Graph Processing Systems (2023) | 10.1109/ICDE55515.2023.00012 | s2 2-hop, score 16.81, 7 links | pending (priority): exact version switching instead of an approximating snapshot; relevant to as-of exactness |
| TeGraph: A Novel General-Purpose Temporal Graph Computing Engine (2022) | 10.1109/icde53745.2022.00048 | s2 2-hop, score 16.75, 7 links | pending: temporal path engine (ICDE 2022). The first rejection ("GPU/distributed") was wrong: corrected on re-inspection of near-misses (search-log row 11); relevant to m7-05's temporal path semantics |
| iTurboGraph: Scaling and Automating Incremental Graph Analytics (2021) | 10.1145/3448016.3457243 | s2 2-hop, score 16.69, 7 links | missing: SIGMOD 2021, ACM; incremental analytics on disk-based TurboGraph (missing.md) |
| Tornado: A System For Real-Time Iterative Analysis Over Evolving Data (2016) | 10.1145/2882903.2882950 | s2 2-hop, score 16.38, 8 links | pending: SIGMOD 2016 real-time iterative analysis; open copy not searched |
| Iit-Tree: an Efficient Index to Support Interval-Based Query on Large Temporal Graphs (2026) | 10.1109/ICDE65706.2026.00086 | s2 2-hop, score 16.0, 7 links | pending: interval index for temporal graphs (ICDE 2026) |
| TripleGraph: A High-Throughput Data Structure for Dynamic Graph Supporting Diverse Workloads (2025) | 10.1109/HPCC67675.2025.00088 | s2 2-hop, score 15.94, 6 links | rejected: in-memory dynamic container |
| Generating Dynamic Graph Algorithms for Multiple Backends for a Graph DSL (2025) | 10.48550/arXiv.2507.11094 | s2 2-hop, score 15.94, 7 links | rejected: DSL code generation for dynamic algorithms; GPU/distributed backends |
| TempGraph: An Efficient Chain-driven Temporal Graph Computing Framework on the GPU (2025) | 10.1145/3676642.3736116 | s2 2-hop, score 15.94, 7 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| DAUSK: A Transactional Graph Structure for Skewed Dynamic Graph Storage (2024) | 10.1109/ISPA63168.2024.00163 | s2 2-hop, score 15.88, 6 links | rejected: transactional container |
| BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers (2024) | 10.14778/3665844.3665859 | s2 2-hop, score 15.88, 7 links | accepted: card wheatman-2024-byo |
| TeGraph+: Scalable Temporal Graph Processing Enabling Flexible Edge Modifications (2024) | 10.1109/TPDS.2024.3393914 | s2 2-hop, score 15.88, 6 links | pending: journal follow-up of TeGraph (edge modifications) |
| ACGraph: Accelerating Streaming Graph Processing via Dependence Hierarchy (2023) | 10.1109/DAC56929.2023.10247904 | s2 2-hop, score 15.81, 7 links | rejected: dependence-hierarchy streaming processing; asynchronous family |
| A survey on dynamic graph processing on GPUs: concepts, terminologies and systems (2023) | 10.1007/s11704-023-2656-1 | s2 2-hop, score 15.81, 7 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| A Fast Data Structure for Dynamic Graphs Based on Hash-Indexed Adjacency Blocks (2022) | 10.4230/LIPIcs.SEA.2022.11 | s2 2-hop, score 15.75, 7 links | rejected: in-memory container |
| DISTINGER: A distributed graph data structure for massive dynamic graph processing (2015) | 10.1109/BigData.2015.7363954 | s2 2-hop, score 15.31, 7 links | rejected: distributed STINGER |
| RIPPLE++: An Incremental Framework for Efficient GNN Inference on Evolving Graphs (2026) | 10.48550/arXiv.2601.12347 | s2 2-hop, score 15.0, 5 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| LSM-Community: A Graph Storage System Exploiting Community Structure in Social Networks (2025) | 10.1109/ICDE65448.2025.00267 | s2 2-hop, score 14.94, 5 links | pending: LSM graph storage exploiting communities (ICDE 2025) |
| Cheetah: Accelerating Dynamic Graph Mining with Grouping Updates (2025) | 10.1145/3736173 | s2 2-hop, score 14.94, 6 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Exploring the Landscape of Distributed Graph Sketching (2024) | 10.48550/arXiv.2410.07518 | s2 2-hop, score 14.88, 6 links | rejected: distributed sketching |
| Real-Time PageRank on Dynamic Graphs (2023) | 10.1145/3588195.3593004 | s2 2-hop, score 14.81, 6 links | accepted: card sallinen-2023-realtimepagerank (full; owner download 2026-11-30). Correction: the paper is by Sallinen, Luo and Ripeanu, not Sahu; it is not the DF PageRank paper |
| EGraph: Efficient Concurrent GPU-Based Dynamic Graph Processing (2023) | 10.1109/TKDE.2022.3171588 | s2 2-hop, score 14.81, 6 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| CPMA: An Efficient Batch-Parallel Compressed Set Without Pointers (2023) | 10.1145/3627535.3638492 | s2 2-hop, score 14.81, 7 links | accepted: card wheatman-2023-cpma |
| GeaFlow: A Graph Extended and Accelerated Dataflow System (2023) | 10.1145/3589771 | s2 2-hop, score 14.81, 6 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| VCSR: Mutable CSR Graph Format Using Vertex-Centric Packed Memory Array (2022) | 10.1109/ccgrid54584.2022.00016 | s2 2-hop, score 14.75, 6 links | pending: PMA-based mutable CSR (CLUSTER 2022) |
| ChronoGraph: Enabling Temporal Graph Traversals for Efficient Information Diffusion Analysis over Time (2020) | 10.1109/TKDE.2019.2891565 | s2 2-hop, score 14.62, 6 links | pending: temporal traversals for diffusion (TKDE 2020) |
| Grace: Alleviating Reconstruction Cost in Dynamic Graph Processing Systems (2026) | 10.1109/ICDE65706.2026.00075 | s2 2-hop, score 14.0, 6 links | pending: reconstruction cost in dynamic graph processing (ICDE 2026) |
| What is Twitter, a social network or a news media? (2010) | 10.1145/1772690.1772751 | s2 2-hop, score 14.0, 7 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| This paper is included in the Proceedings of the 18th USENIX Symposium on Networked Systems Design and Implementation. (None) | s2:18b58e8a5f86191dc5e20e911224b7a2ac6097a4 | s2 2-hop, score 14.0, 7 links | pending |
| Scalable and High-Performance Large-Scale Dynamic Graph Storage and Processing System (2025) | 10.1145/3715332 | s2 2-hop, score 13.94, 5 links | pending: TOS 2025 (likely LSMGraph journal version) |
| TgStore: An Efficient Storage System for Large Time-Evolving Graphs (2024) | 10.1109/TBDATA.2024.3366087 | s2 2-hop, score 13.88, 5 links | pending: time-evolving graph storage (IEEE TBD 2024) |
| Kairos: Enabling Prompt Monitoring of Information Diffusion Over Temporal Networks (2024) | 10.1109/TKDE.2023.3347621 | s2 2-hop, score 13.88, 5 links | rejected: information-diffusion monitoring (Kairos TKDE), not the single-machine Kairos |
| Layph: Making Change Propagation Constraint in Incremental Graph Processing by Layering Graph (2023) | 10.1109/ICDE55515.2023.00212 | s2 2-hop, score 13.81, 6 links | accepted: card yu-2023-layph |
| Dynamic Sparse Tensor Algebra Compilation (2021) | 10.48550/arXiv.2112.01394 | s2 2-hop, score 13.69, 6 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| GraphTinker: A High Performance Data Structure for Dynamic Graph Processing (2019) | 10.1109/IPDPS.2019.00110 | s2 2-hop, score 13.56, 5 links | pending: in-memory dynamic structure (IPDPS 2019) |
| GraPU: Accelerate Streaming Graph Analysis through Preprocessing Buffered Updates (2018) | 10.1145/3267809.3267811 | s2 2-hop, score 13.5, 5 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Storing and Analyzing Historical Graph Data at Scale (2015) | 10.5441/002/edbt.2016.09 | s2 2-hop, score 13.31, 5 links | accepted: card khurana-2016-hgs |
| SMDG: Enhancing In-Memory Dynamic Graph Processing With Storage-Class Memory (2026) | 10.1109/TKDE.2026.3676514 | s2 2-hop, score 13.0, 5 links | rejected: storage-class memory |
| A Flexible and High-Performance Framework for Distributed Dynamic Graph Processing (2026) | arXiv:2611.31645 | s2 2-hop, score 13.0, 5 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Gopher: Efficient Dynamic Graph Pattern Mining via DAG-Driven Execution (2026) | 10.1145/3767295.3769365 | s2 2-hop, score 13.0, 5 links | rejected: dynamic pattern mining |
| A Comparative Study of Streaming Graph Processing Systems (None) | s2:a23942063b632548cae4eedda62239405872b531 | s2 2-hop, score 13.0, 6 links | pending: comparative study; may give negative results |
| Storing and Querying Evolving Graphs in NoSQL Storage Models (2025) | 10.48550/arXiv.2504.17438 | s2 2-hop, score 12.94, 4 links | rejected: NoSQL storage models for evolving graphs; DB-level |
| Efficient Graph Data Access for Out-of-Memory GPU Streaming Graph Processing (2025) | 10.14778/3749646.3749659 | s2 2-hop, score 12.94, 5 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| PDG: A Prefetcher for Dynamic Graph Updating (2024) | 10.1109/TCAD.2023.3335880 | s2 2-hop, score 12.88, 5 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| The Graph Database Interface: Scaling Online Transactional and Analytical Graph Workloads to Hundreds of Thousands of Cores (2023) | 10.1145/3581784.3607068 | s2 2-hop, score 12.81, 6 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| GraphScope Flex: LEGO-like Graph Computing Stack (2023) | 10.1145/3626246.3653383 | s2 2-hop, score 12.81, 6 links | rejected: distributed system (r6) |
| GraphZeppelin: Storage-Friendly Sketching for Connected Components on Dynamic Graph Streams (2022) | 10.1145/3514221.3526146 | s2 2-hop, score 12.75, 5 links | accepted: card tench-2022-graphzeppelin |
| Space-Efficient Random Walks on Streaming Graphs (2022) | 10.48550/arXiv.2209.06063 | s2 2-hop, score 12.75, 5 links | rejected: random walks |
| Streaming Sparse Graphs using Efficient Dynamic Sets (2021) | 10.1109/BigData52589.2021.9671836 | s2 2-hop, score 12.69, 5 links | pending: dynamic sets for streaming sparse graphs (BigData 2021) |
| Interactive Graph Stream Analytics in Arkouda (2021) | 10.3390/a14080221 | s2 2-hop, score 12.69, 6 links | rejected: distributed (Arkouda) |
| A Deeper Dive into Pattern-Aware Subgraph Exploration with PEREGRINE (2021) | 10.1145/3469379.3469381 | s2 2-hop, score 12.69, 6 links | rejected: continuous pattern matching or mining; outside the product's operations |
| Pensieve: Skewness-Aware Version Switching for Efficient Graph Processing (2020) | 10.1145/3318464.3380590 | s2 2-hop, score 12.62, 5 links | pending: version switching (SIGMOD 2020) |
| An Interval-centric Model for Distributed Computing over Temporal Graphs (2020) | 10.1109/ICDE48307.2020.00102 | s2 2-hop, score 12.62, 5 links | rejected: distributed temporal model |
| PowerLyra: Differentiated Graph Computation and Partitioning on Skewed Graphs (2019) | 10.1145/3298989 | s2 2-hop, score 12.56, 6 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| Hornet: An Efficient Data Structure for Dynamic Sparse Graphs and Matrices on GPUs (2018) | 10.1109/HPEC.2018.8547541 | s2 2-hop, score 12.5, 6 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Accelerating Dynamic Graph Analytics on GPUs (2017) | 10.14778/3151113.3151122 | s2 2-hop, score 12.44, 5 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Historical Graphs: Models, Storage, Processing (2017) | 10.1007/978-3-319-96655-7_4 | s2 2-hop, score 12.44, 6 links | pending: eBISS 2017 tutorial chapter; Springer |
| The Network Data Repository with Interactive Graph Analytics and Visualization (2015) | 10.1609/aaai.v29i1.9277 | s2 2-hop, score 12.31, 6 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| The GAP Benchmark Suite (2015) | 10.48550/arXiv.1508.03619 | s2 2-hop, score 12.31, 6 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+ (2015) | 10.1109/DCC.2015.8 | s2 2-hop, score 12.31, 6 links | pending: LSM-structures for a graph database (SIGMOD 2025) |
| Weaver: A High-Performance, Transactional Graph Database Based on Refinable Timestamps (2015) | 10.14778/2983200.2983202 | s2 2-hop, score 12.31, 5 links | rejected: distributed transactional graph DB |
| Naiad: a timely dataflow system (2013) | 10.1145/2517349.2522738 | s2 2-hop, score 12.19, 6 links | missing: SOSP 2013; Microsoft Research and CMU copies did not resolve to a PDF in this pass (missing.md); differential dataflow (CIDR 2013) carded instead |
| GraphChi: Large-Scale Graph Computation on Just a PC (2012) | s2:b6d3df4881f8c211ac5a6449b1fd9bb26f93f76b | s2 2-hop, score 12.12, 6 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| This paper is included in the Proceedings of the 2023 USENIX Annual Technical Conference. (None) | s2:febbe50d95e27e99c46a0d431dffd371203e57a4 | s2 2-hop, score 12.0, 6 links | pending |
| Enabling Efficient Update on Rule-Based Compressed Graph (2026) | 10.1145/3786646 | s2 2-hop, score 12.0, 5 links | missing: SIGMOD 2026 (PACMMOD), ACM PDF; updates on CompressGraph-style compressed graphs; shared with r5 (missing.md) |
| The webgraph framework I: compression techniques (2004) | 10.1145/988672.988752 | s2 2-hop, score 12.0, 6 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| LearnGraph: A Learning-Based Architecture for Dynamic Graph Processing (2025) | 10.1109/DAC63849.2025.11133339 | s2 2-hop, score 11.94, 5 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Simple yet Effective Node Property Prediction on Edge Streams under Distribution Shifts (2025) | 10.1109/ICDE65448.2025.00190 | s2 2-hop, score 11.94, 5 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Dynamic Graph Databases with Out-of-order Updates (2024) | 10.14778/3704965.3704984 | s2 2-hop, score 11.88, 5 links | accepted: card khan-2024-oooupdates |
| Enabling Window-Based Monotonic Graph Analytics with Reusable Transitional Results for Pattern-Consistent Queries (2024) | 10.14778/3681954.3681979 | s2 2-hop, score 11.88, 5 links | accepted: card chen-2024-mergegraph |
| PMGraph: Accelerating Concurrent Graph Queries over Streaming Graphs (2024) | 10.1145/3689337 | s2 2-hop, score 11.88, 5 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| GNNFlow: A Distributed Framework for Continuous Temporal GNN Learning on Dynamic Graphs (2023) | 10.48550/arXiv.2311.17410 | s2 2-hop, score 11.81, 4 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Sortledton: a Universal Graph Data Structure (2023) | 10.1145/3604437.3604442 | s2 2-hop, score 11.81, 5 links | rejected: SIGMOD Record short version of the carded Sortledton |
| An efficient SSSP algorithm on time-evolving graphs with prediction of computation results (2023) | 10.1016/j.jpdc.2023.104830 | s2 2-hop, score 11.81, 5 links | rejected: one algorithm on time-evolving graphs, prediction-based |
| CommonGraph: Graph Analytics on Evolving Data (Abstract) (2023) | 10.1145/3597635.3598022 | s2 2-hop, score 11.81, 4 links | rejected: abstract of the carded CommonGraph |
| InkStream: Real-time GNN Inference on Streaming Graphs via Incremental Update (2023) | 10.48550/arXiv.2309.11071 | s2 2-hop, score 11.81, 4 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Bitemporal Property Graphs to Organize Evolving Systems (2021) | 10.48550/arXiv.2111.13499 | s2 2-hop, score 11.69, 5 links | accepted: card rost-2021-bitemporal |
| Exploiting Buffered Updates for Fast Streaming Graph Analysis (2021) | 10.1109/TC.2020.2987571 | s2 2-hop, score 11.69, 4 links | pending: buffered updates for streaming analysis (IEEE TC 2021) |
| Automating Incremental Graph Processing with Flexible Memoization (2021) | 10.14778/3461535.3461550 | s2 2-hop, score 11.69, 5 links | accepted: card gong-2021-ingress |
| Demystifying Graph Databases: Analysis and Taxonomy of Data Organization, System Designs, and Graph Queries (2019) | 10.1145/3604932 | s2 2-hop, score 11.56, 5 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| Efficient large-scale graph processing: optimisations for storage, performance and evolving graphs (2019) | 10.5075/EPFL-THESIS-9921 | s2 2-hop, score 11.56, 5 links | rejected: thesis; no specific new technique identified from the abstract |
| Real-time Constrained Cycle Detection in Large Dynamic Graphs (2018) | 10.14778/3229863.3229874 | s2 2-hop, score 11.5, 5 links | rejected: cycle detection |
| Incremental Graph Computations: Doable and Undoable (2017) | 10.1145/3035918.3035944 | s2 2-hop, score 11.44, 5 links | accepted: card fan-2017-doable (full; found by the owner, found.tsv) |
| cuSTINGER: Supporting dynamic graph algorithms for GPUs (2016) | 10.1109/HPEC.2016.7761622 | s2 2-hop, score 11.38, 5 links | pending: HPEC 2012; open copy not searched in this pass (frontier) |
| ImmortalGraph: A System for Storage and Analysis of Temporal Graphs (2015) | 10.1145/2700302 | s2 2-hop, score 11.31, 5 links | missing: ACM TOS 2015, the journal version of Chronos (missing.md); Chronos is carded |
| TVA: A Version-aware Temporal Graph Storage System for Real-time Analytics (2026) | 10.48550/arXiv.2607.00406 | s2 2-hop, score 11.0, 4 links | accepted: card li-2026-tva |
| DMG: A Scalable and Efficient Memory-Disaggregated Graph Processing System (2026) | 10.48550/arXiv.2607.20881 | s2 2-hop, score 11.0, 5 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| One Structure Is Enough: Record-Native Tiles for Evolving Sparse Matrices on GPUs (2026) | arXiv:2611.30159 | s2 2-hop, score 11.0, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| B-Graphless: Batch-based serverless graph processing for embodied AI backends (2026) | 10.1016/j.future.2026.108575 | s2 2-hop, score 11.0, 5 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| An eﬃcient SSSP algorithm on time-evolving graphs with prediction of computation results (None) | s2:1676a5744254e2412c9a220a751066007fd628aa | s2 2-hop, score 11.0, 5 links | pending |
| GraphDelta: A distributed incremental framework for efficient dynamic graph computing in edge intelligence (2026) | 10.1016/j.sysarc.2026.103834 | s2 2-hop, score 11.0, 4 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Gem: Scalable Monotonic Graph Processing Beyond Billion-Scale on a Single Machine (2025) | 10.1145/3769795 | s2 2-hop, score 10.94, 5 links | rejected: static out-of-core monotonic processing; r1 scope |
| High-Performance Graph Storage and Mutation for Graph Processing and Streaming (2025) | 10.32985/ijeces.16.1.3 | s2 2-hop, score 10.94, 4 links | pending |
| BACH: Bridging Adjacency List and CSR Format using LSM-Trees for HGTAP Workloads (2025) | 10.14778/3718057.3718076 | s2 2-hop, score 10.94, 4 links | accepted: card huang-2025-bach |
| Large-Scale Dynamic Graph Processing with Graphic Processing Unit-Accelerated Priority-Driven Differential Scheduling and Operation Reduction (2025) | 10.3390/app15063172 | s2 2-hop, score 10.94, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| CGCGraph: Efficient CPU-GPU Co-execution for Concurrent Dynamic Graph Processing (2025) | 10.1145/3744904 | s2 2-hop, score 10.94, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| PANNS: Enhancing Graph-based Approximate Nearest Neighbor Search through Recency-aware Construction and Parameterized Search (2025) | 10.1145/3710848.3710867 | s2 2-hop, score 10.94, 5 links | pending |
| GraphZeppelin: How to Find Connected Components (Even When Graphs Are Dense, Dynamic, and Massive) (2024) | 10.1145/3643846 | s2 2-hop, score 10.88, 4 links | rejected: journal version of the carded GraphZeppelin |
| A Sorted and Dynamic Graph Storage System of the Hybrid Memory Architecture (2024) | 10.1109/ISPA63168.2024.00162 | s2 2-hop, score 10.88, 4 links | pending |
| Research on Event Driven Dynamic Graph Processing System (2024) | 10.1109/ICAICE63571.2024.10863918 | s2 2-hop, score 10.88, 4 links | pending |
| MBFGraph: An SSD-Based Analytics System for Evolving Graphs (2023) | 10.1145/3581784.3607070 | s2 2-hop, score 10.81, 4 links | accepted: card liu-2023-mbfgraph (partial; owner download 2026-11-30); rejected as a technique |
| Management and Processing of Temporal Networks (2023) | s2:c5f907ac79e12939b020a67b55fda56bcbb1f623 | s2 2-hop, score 10.81, 5 links | accepted: card holme-2012-temporal |
| DGAP: Efficient Dynamic Graph Analysis on Persistent Memory (2023) | 10.1145/3581784.3607106 | s2 2-hop, score 10.81, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Maximum Flow on Highly Dynamic Graphs (2023) | 10.1109/BigData59044.2023.10386845 | s2 2-hop, score 10.81, 4 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| RACE: An Efficient Redundancy-aware Accelerator for Dynamic Graph Neural Network (2023) | 10.1145/3617685 | s2 2-hop, score 10.81, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Graph Stream Sketch: Summarizing Graph Streams With High Speed and Accuracy (2023) | 10.1109/TKDE.2022.3174570 | s2 2-hop, score 10.81, 4 links | pending |
| Compilation of dynamic sparse tensor algebra (2022) | 10.1145/3563338 | s2 2-hop, score 10.75, 5 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| Interactive Graph Analytics at Scale in Arkouda (2022) | 10.1201/9781003033707-26 | s2 2-hop, score 10.75, 5 links | rejected: distributed (Arkouda) |
| XPGraph: XPline-Friendly Persistent Memory Graph Stores for Large-Scale Evolving Graphs (2022) | 10.1109/MICRO56248.2022.00091 | s2 2-hop, score 10.75, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| An analysis of the graph processing landscape (2021) | 10.1186/s40537-021-00443-9 | s2 2-hop, score 10.69, 5 links | pending |
| Incrementalizing Graph Algorithms (2021) | 10.1145/3448016.3452796 | s2 2-hop, score 10.69, 4 links | found (owner, /home/tux/graphlab/papers/found/10_1145_3448016_3452796.pdf); accepted: to read (frontier): deduces incremental algorithms with correctness guarantees; Ingress (carded, full) is its system follow-up from the same group and already covers the capability-sheet question; read deferred (2026-11-30) |
| Distributed temporal graph analytics with GRADOOP (2021) | 10.1007/s00778-021-00667-4 | s2 2-hop, score 10.69, 4 links | rejected: distributed (Gradoop), the TPGM model is covered by rost-2021-bitemporal |
| Peregrine: a pattern-aware graph mining system (2020) | 10.1145/3342195.3387548 | s2 2-hop, score 10.62, 5 links | rejected: continuous pattern matching or mining; outside the product's operations |
| NVGraph: Enforcing Crash Consistency of Evolving Network Analytics in NVMM Systems (2020) | 10.1109/TPDS.2020.2965452 | s2 2-hop, score 10.62, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| CSR++: A Fast, Scalable, Update-Friendly Graph Data Structure (2020) | 10.4230/LIPIcs.OPODIS.2020.17 | s2 2-hop, score 10.62, 5 links | pending: update-friendly CSR (OPODIS 2020); open copy likely (LIPIcs) |
| Graphsurge: Graph Analytics on View Collections Using Differential Computation (2020) | 10.1145/3448016.3452837 | s2 2-hop, score 10.62, 4 links | accepted: card sahu-2021-graphsurge |
| Scalable Systems for Large Scale Dynamic Connected Data Processing (2019) | s2:20d4db661a4370d278e69abdedc98d17a1fb1b5a | s2 2-hop, score 10.56, 5 links | pending |
| Parallel Personalized Pagerank on Dynamic Graphs (2017) | 10.14778/3151113.3151121 | s2 2-hop, score 10.44, 4 links | pending: PPR on dynamic graphs (PVLDB 2017) |
| Big Graph Analytics Platforms (2017) | 10.1561/1900000056 | s2 2-hop, score 10.44, 5 links | pending |
| Exploiting Asynchrony for Performance and Fault Tolerance in Distributed Graph Processing (2017) | s2:44a808e4ea16542951db9d024a27be71558caa2b | s2 2-hop, score 10.44, 5 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Mosaic: Processing a Trillion-Edge Graph on a Single Machine (2017) | 10.1145/3064176.3064191 | s2 2-hop, score 10.44, 5 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| One Trillion Edges: Graph Processing at Facebook-Scale (2015) | 10.14778/2824032.2824077 | s2 2-hop, score 10.31, 5 links | rejected: static system, dataset or survey of static processing; covered by r1/r2/r5/r6 |
| Differential Dataflow (2013) | s2:f5df61effe8047eb9ea1702cfcc268dbba678567 | s2 2-hop, score 10.19, 5 links | accepted: card mcsherry-2013-differential |
| PowerGraph: Distributed Graph-Parallel Computation on Natural Graphs (2012) | s2:0ad8e89091eed09217e66adc98136126addc2619 | s2 2-hop, score 10.12, 5 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| GraphLab: A New Framework For Parallel Machine Learning (2010) | 10.48550/arXiv.1408.2041 | s2 2-hop, score 10.0, 5 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| How the Dirty Set Moves: Characterizing Schedule Reuse in Incremental Sparse Matrix Multiplication (2026) | arXiv:2610.19489 | s2 2-hop, score 10.0, 4 links | pending |
| Catching up with Disorder: Dynamic Graphs with Out-of-Order Updates (2025) | 10.1145/3722212.3725085 | s2 2-hop, score 9.94, 4 links | rejected: demo of the carded out-of-order work |
| Aster: Enhancing LSM-structures for Scalable Graph Database (2025) | 10.1145/3709662 | s2 2-hop, score 9.94, 3 links | pending: LSM-structures for a graph database (SIGMOD 2025) |
| Scalable Analytics on Multi-Streams Dynamic Graphs. (Interrogation efficace de graphes dynamiques provenant de sources mul- tiples) (2025) | 10.70675/145344a4z47b5z401fz9ba1zcda5752488d3 | s2 2-hop, score 9.94, 4 links | pending |
| PETGraphDB: A Property Evolution Temporal Graph Data Management System (2025) | 10.48550/arXiv.2512.05417 | s2 2-hop, score 9.94, 4 links | pending: property-evolution temporal graph DB (arXiv 2025) |
| ChronoConnect: Tracking Pathways Along Highly Dynamic Vertices in Temporal Graphs (2025) | 10.1109/ICDMW69685.2025.00288 | s2 2-hop, score 9.94, 3 links | pending |
| Ripple: Scalable Incremental GNN Inferencing on Large Streaming Graphs (2025) | 10.1109/ICDCS63083.2025.00088 | s2 2-hop, score 9.94, 3 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| DyG-DPCD: A Distributed Parallel Community Detection Algorithm for Large-Scale Dynamic Graphs (2024) | 10.1007/s10766-024-00780-1 | s2 2-hop, score 9.88, 4 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| A Configurable Framework for High-Performance Graph Storage and Mutation (2024) | 10.14569/ijacsa.2024.01508128 | s2 2-hop, score 9.88, 4 links | pending |
| FTGraph: A Flexible Tree-Based Graph Store on Persistent Memory for Large-Scale Dynamic Graphs (2024) | 10.1109/CLUSTER59578.2024.00011 | s2 2-hop, score 9.88, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| GraphSER: Distance-Aware Stream-Based Edge Repartition for Many-Core Systems (2024) | 10.1145/3661998 | s2 2-hop, score 9.88, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Kairos: Efficient Temporal Graph Analytics on a Single Machine (2024) | 10.48550/arXiv.2401.02563 | s2 2-hop, score 9.88, 4 links | accepted: card trindade-2024-kairos |
| Ingress: an automated incremental graph processing system (2024) | 10.1007/s00778-024-00838-z | s2 2-hop, score 9.88, 4 links | accepted: card gong-2021-ingress (journal version) |
| TCSG: Triangle Counting of Streaming Graph (2024) | 10.1145/3690931.3690999 | s2 2-hop, score 9.88, 4 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| AeonG: An Efficient Built-in Temporal Support in Graph Databases (2023) | 10.14778/3648160.3648187 | s2 2-hop, score 9.81, 4 links | accepted: card hou-2024-aeong |
| SciDG: Benchmarking Scientific Dynamic Graph Queries (2023) | 10.1145/3603719.3603724 | s2 2-hop, score 9.81, 4 links | rejected: benchmark or evaluation of other systems; r7 scope (SoK of graph benchmark faults passed to r7) |
| Accelerating Incremental Graph Processing by Layering Graph (2023) | 10.1145/3603165.3607457 | s2 2-hop, score 9.81, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Going with the Flow: Real-Time Max-Flow on Asynchronous Dynamic Graphs (2023) | 10.1145/3594778.3594882 | s2 2-hop, score 9.81, 3 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| The LDBC Social Network Benchmark: Business Intelligence Workload (2022) | 10.14778/3574245.3574270 | s2 2-hop, score 9.75, 4 links | rejected: benchmark; r7 scope |
| Enabling Time-Centric Computation for Efficient Temporal Graph Traversals From Multiple Sources (2022) | 10.1109/tkde.2020.3005672 | s2 2-hop, score 9.75, 4 links | pending |
| EIGA: Elastic and Scalable Dynamic Graph Analysis (2021) | 10.1145/3458817.3480857 | s2 2-hop, score 9.69, 4 links | pending |
| Incremental execution of temporal graph queries over runtime models with history and its applications (2021) | 10.1007/s10270-021-00950-6 | s2 2-hop, score 9.69, 3 links | pending |
| Tesseract: distributed, general graph pattern mining on evolving graphs (2021) | 10.1145/3447786.3456253 | s2 2-hop, score 9.69, 3 links | rejected: distributed pattern mining |
| An Efficient Snapshot Strategy for Dynamic Graph Storage Systems to Support Historical Queries (2020) | 10.1109/ACCESS.2020.2994242 | s2 2-hop, score 9.62, 3 links | pending: snapshot strategy for historical queries (IEEE Access 2020) |
| GraphSSD: Graph Semantics Aware SSD (2019) | 10.1145/3307650.3322275 | s2 2-hop, score 9.56, 4 links | pending |
| Tegra: Efficient Ad-Hoc Analytics on Time-Evolving Graphs (2019) | s2:da747b1210afb634467f17780875a91bca15c3c3 | s2 2-hop, score 9.56, 4 links | accepted: card iyer-2021-tegra |
| faimGraph: High Performance Management of Fully-Dynamic Graphs Under Tight Memory Constraints on the GPU (2018) | 10.1109/SC.2018.00063 | s2 2-hop, score 9.5, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Scaling Betweenness Centrality in Dynamic Graphs (2018) | 10.1109/HPEC.2018.8547518 | s2 2-hop, score 9.5, 4 links | rejected: betweenness on dynamic graphs (algorithm not planned for incremental maintenance) |
| Autonomous, independent management of dynamic graphs on GPUs (2017) | 10.1109/HPEC.2017.8091058 | s2 2-hop, score 9.44, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| EvoGraph: On-the-Fly Efficient Mining of Evolving Graphs on GPU (2017) | 10.1007/978-3-319-58667-0_6 | s2 2-hop, score 9.44, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| DynaMo: Dynamic Community Detection by Incrementally Maximizing Modularity (2017) | 10.1109/TKDE.2019.2951419 | s2 2-hop, score 9.44, 3 links | accepted: card zhuang-2019-dynamo |
| Time-evolving graph processing at scale (2016) | 10.1145/2960414.2960419 | s2 2-hop, score 9.38, 4 links | pending |
| Techniques and Systems for Large Dynamic Graphs (2016) | 10.1145/2926693.2929897 | s2 2-hop, score 9.38, 4 links | pending |
| Towards a Distributed Large-Scale Dynamic Graph Data Store (2016) | 10.1109/IPDPSW.2016.189 | s2 2-hop, score 9.38, 4 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Real-Time Twitter Recommendation: Online Motif Detection in Large Dynamic Graphs (2014) | 10.14778/2733004.2733010 | s2 2-hop, score 9.25, 4 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| I/O-Efficient Graph Analytics on SSD via Activity-Aware Preprocessing (2026) | 10.1109/TPDS.2026.3732293 | s2 2-hop, score 9.0, 3 links | pending |
| GraphRTX: Lighting the Way to Scalable Graph Analytics (2026) | 10.1145/3802070 | s2 2-hop, score 9.0, 4 links | pending |
| Evaluating Hash Tables for Complex Graph Algorithms: A Parallel Dynamic Community Detection Case Study (2026) | 10.5753/sscad.2026.34993 | s2 2-hop, score 9.0, 3 links | pending |
| GoGraph: Accelerating Graph Processing Through Incremental Reordering (2026) | 10.1109/TKDE.2025.3623928 | s2 2-hop, score 9.0, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Incremental GNN Embedding Computation on Streaming Graphs (2026) | 10.1109/ICDE65706.2026.00176 | s2 2-hop, score 9.0, 3 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| CEGraph: Cache-Efficient Management for Streaming Graph Processing (2026) | 10.1109/TCAD.2025.3575362 | s2 2-hop, score 9.0, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| New Approximations for Temporal Vertex Cover on Always Star Temporal Graphs (2026) | 10.48550/arXiv.2604.10801 | s2 2-hop, score 9.0, 3 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| SSSP-Del: Fully Dynamic Distributed Algorithm for Single-Source Shortest Path (2025) | 10.48550/arXiv.2508.14319 | s2 2-hop, score 8.94, 4 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| On-chip Acceleration for Log-Structured GDBMS (2025) | 10.1109/ICDEW67478.2025.00017 | s2 2-hop, score 8.94, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| RANGE-BLOCKS: A Synchronization Facility for Domain-Specific Architectures (2025) | 10.1145/3669940.3707225 | s2 2-hop, score 8.94, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| ContraMST: A unified framework for dynamic MST maintenance (2025) | 10.1016/j.future.2025.108097 | s2 2-hop, score 8.94, 4 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| Inkstream: Instantaneous GNN Inference on Dynamic Graphs via Incremental Update (2025) | 10.1109/IPDPS64566.2025.00115 | s2 2-hop, score 8.94, 3 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| I-DGNN: A Graph Dissimilarity-based Framework for Designing Scalable and Efficient DGNN Accelerators (2025) | 10.1109/HPCA61900.2025.00081 | s2 2-hop, score 8.94, 2 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| A Survey on Spatio-Temporal Knowledge Graph Models (2025) | 10.48550/arXiv.2512.16487 | s2 2-hop, score 8.94, 4 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Batch Updates of Distributed Streaming Graphs using Linear Algebra (2024) | 10.1109/SCW63240.2024.00089 | s2 2-hop, score 8.88, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Incremental Sliding Window Connectivity over Streaming Graphs (2024) | 10.48550/arXiv.2406.06754 | s2 2-hop, score 8.88, 3 links | accepted: card zhang-2024-slidingcc |
| Core Graph: Exploiting Edge Centrality to Speedup the Evaluation of Iterative Graph Queries (2024) | 10.1145/3627703.3629571 | s2 2-hop, score 8.88, 4 links | pending |
| TEA+: A Novel Temporal Graph Random Walk Engine with Hybrid Storage Architecture (2024) | 10.1145/3652604 | s2 2-hop, score 8.88, 3 links | rejected: random-walk engines; not in the planned catalog |
| Temporal queries for dynamic temporal forests (2024) | 10.48550/arXiv.2409.18750 | s2 2-hop, score 8.88, 3 links | pending |
| Taming Misaligned Graph Traversals in Concurrent Graph Processing (Abstract) (2023) | 10.1145/3597635.3598028 | s2 2-hop, score 8.81, 4 links | pending |
| High-Performance Graph Databases That Are Portable, Programmable, and Scale to Hundreds of Thousands of Cores (2023) | 10.48550/arXiv.2305.11162 | s2 2-hop, score 8.81, 4 links | pending |
| SaGraph: A Similarity-aware Hardware Accelerator for Temporal Graph Processing (2023) | 10.1109/DAC56929.2023.10247966 | s2 2-hop, score 8.81, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Fast Continuous Subgraph Matching over Streaming Graphs via Backtracking Reduction (2023) | 10.1145/3588695 | s2 2-hop, score 8.81, 3 links | rejected: continuous pattern matching or mining; outside the product's operations |
| A Scalable Data Structure for Efficient Graph Analytics and In-Place Mutations (2023) | 10.20944/preprints202309.1910.v1 | s2 2-hop, score 8.81, 4 links | pending |
| Accelerating Graph Mining Systems with Subgraph Morphing (2023) | 10.1145/3552326.3567489 | s2 2-hop, score 8.81, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| TEA: A General-Purpose Temporal Graph Random Walk Engine (2023) | 10.1145/3552326.3567491 | s2 2-hop, score 8.81, 3 links | rejected: random-walk engines; not in the planned catalog |
| Glign: Taming Misaligned Graph Traversals in Concurrent Graph Processing (2022) | 10.1145/3567955.3567963 | s2 2-hop, score 8.75, 4 links | pending |
| MAGMA: Proposing a Massive Historical Graph Management System (2022) | 10.1007/978-3-031-33437-5_3 | s2 2-hop, score 8.75, 4 links | pending |
| Software Systems Implementation and Domain-Specific Architectures towards Graph Analytics (2022) | 10.34133/2022/9806758 | s2 2-hop, score 8.75, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| G-Tran: A High Performance Distributed Graph Database with a Decentralized Architecture (2022) | s2:75a8faa6861b7fdd49b36615df1835f1c4bbcb65 | s2 2-hop, score 8.75, 4 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Shared-Memory Scalable k-Core Maintenance on Dynamic Graphs and Hypergraphs (2021) | 10.1109/IPDPSW52791.2021.00158 | s2 2-hop, score 8.69, 3 links | pending: parallel k-core maintenance (IPDPS 2021) |
| Brief Announcement: Non-Blocking Dynamic Unbounded Graphs with Worst-Case Amortized Bounds (2021) | s2:b0b1a396130b72cb7ca368bfb3aecf4d7fc14734 | s2 2-hop, score 8.69, 4 links | pending |
| Distributed and incremental travelling salesman algorithm on time-evolving graphs (2021) | 10.1007/s11227-021-03716-5 | s2 2-hop, score 8.69, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Grafs: declarative graph analytics (2021) | 10.1145/3473588 | s2 2-hop, score 8.69, 4 links | pending |
| Dorylus: Affordable, Scalable, and Accurate GNN Training with Distributed CPU Servers and Serverless Threads (2021) | 10.48550/arXiv.2105.11118 | s2 2-hop, score 8.69, 4 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| A Deep Dive Into Understanding The Random Walk-Based Temporal Graph Learning (2021) | 10.5281/ZENODO.5555384 | s2 2-hop, score 8.69, 3 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Delta-Screening: A Fast and Efficient Technique to Update Communities in Dynamic Graphs (2021) | 10.1109/TNSE.2021.3067665 | s2 2-hop, score 8.69, 3 links | accepted: card zarayeneh-2021-deltascreening |
| Pattern Morphing for Efficient Graph Mining (2020) | 10.48550/arXiv.2012.04553 | s2 2-hop, score 8.62, 4 links | rejected: continuous pattern matching or mining; outside the product's operations |
| Addressing Variability in Reuse Prediction for Last-Level Caches (2020) | 10.48550/arXiv.2006.08487 | s2 2-hop, score 8.62, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Domain-Specialized Cache Management for Graph Analytics (2020) | 10.1109/HPCA47549.2020.00028 | s2 2-hop, score 8.62, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| GDBAlive: A Temporal Graph Database Built on Top of a Columnar Data Store (2020) | 10.12720/jait.12.3.169-178 | s2 2-hop, score 8.62, 3 links | pending |
| Historical Graph Management in Dynamic Environments (2020) | 10.3390/electronics9060895 | s2 2-hop, score 8.62, 3 links | pending |
| Optimizing ordered graph algorithms with GraphIt (2019) | 10.1145/3368826.3377909 | s2 2-hop, score 8.56, 4 links | rejected: static kernels; r2 scope |
| GraphBLAST: A High-Performance Linear Algebra-based Graph Framework on the GPU (2019) | 10.1145/3466795 | s2 2-hop, score 8.56, 4 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Enforcing Crash Consistency of Evolving Network Analytics in Non-Volatile Main Memory Systems (2019) | 10.1109/PACT.2019.00018 | s2 2-hop, score 8.56, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Incremental Graph Processing for On-line Analytics (2019) | 10.1109/IPDPS.2019.00108 | s2 2-hop, score 8.56, 3 links | pending |
| Time-Dependent Graphs: Definitions, Applications, and Algorithms (2019) | 10.1007/s41019-019-00105-0 | s2 2-hop, score 8.56, 3 links | pending: definitions survey |
| LUMOS: Dependency-Driven Disk-based Graph Processing (2019) | s2:ccd688b7d659c1773d29c6c4d3c651e62f4f6c37 | s2 2-hop, score 8.56, 4 links | rejected: static out-of-core dependency-driven processing; r1 scope |
| Parallel Batch-Dynamic Graph Connectivity (2019) | 10.1145/3323165.3323196 | s2 2-hop, score 8.56, 3 links | accepted: card acar-2019-batchconnectivity |
| Theoretically Efficient Parallel Graph Algorithms Can Be Fast and Scalable (2018) | 10.1145/3210377.3210414 | s2 2-hop, score 8.5, 4 links | rejected: static kernels (GBBS); r2 scope |
| Lazygraph: lazy data coherency for replicas in distributed graph-parallel computation (2018) | 10.1145/3178487.3178508 | s2 2-hop, score 8.5, 4 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Incremental parallel computing for continuous queries in dynamic graphs using a transactional model (2018) | 10.1002/cpe.4500 | s2 2-hop, score 8.5, 3 links | rejected: transactional or MVCC concern; not in the product |
| RStream: Marrying Relational Algebra with Streaming for Efficient Graph Mining on A Single Machine (2018) | s2:07c0e9226c5156cc347ffe89b606635d25a436f9 | s2 2-hop, score 8.5, 4 links | rejected: continuous pattern matching or mining; outside the product's operations |
| ZipG: A Memory-efficient Graph Store for Interactive Queries (2017) | 10.1145/3035918.3064012 | s2 2-hop, score 8.44, 4 links | rejected: compressed static graph store for queries; r5 scope |
| PAM: parallel augmented maps (2016) | 10.1145/3178487.3178509 | s2 2-hop, score 8.38, 4 links | rejected: predecessor of PaC-trees (carded) |
| G-Store: High-Performance Graph Store for Trillion-Edge Processing (2016) | 10.1109/SC.2016.70 | s2 2-hop, score 8.38, 4 links | rejected: static trillion-edge store; r8 scope |
| Graph-based Analysis of Dynamic Systems (2016) | s2:f4675aeb73aebaf395ff3faddd142a07f4839c8e | s2 2-hop, score 8.38, 4 links | pending |
| Version Traveler: Fast and Memory-Efficient Version Switching in Graph Processing Systems (2016) | s2:7b44ab10de53f89890580f0f68717e92ff3225cf | s2 2-hop, score 8.38, 4 links | pending |
| Graph Colouring as a Challenge Problem for Dynamic Graph Processing on Distributed Systems (2016) | 10.1109/SC.2016.29 | s2 2-hop, score 8.38, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| GraphJet: Real-Time Content Recommendations at Twitter (2016) | 10.14778/3007263.3007267 | s2 2-hop, score 8.38, 4 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| The LDBC Social Network Benchmark: Interactive Workload (2015) | 10.1145/2723372.2742786 | s2 2-hop, score 8.31, 4 links | rejected: benchmark; r7 scope |
| LLAMA: A Persistent, Mutable Representation for Graphs (2015) | s2:992935cf57976198b0116fd07ea4289872720398 | s2 2-hop, score 8.31, 4 links | accepted: same work as macko-2015-llama (the Macko thesis title); the ICDE paper is read |
| GridGraph: Large-Scale Graph Processing on a Single Machine Using 2-Level Hierarchical Partitioning (2015) | s2:96f927ca20b614b3387b1187258e9a6877dbee53 | s2 2-hop, score 8.31, 4 links | rejected: static out-of-core system; r1 scope |
| X-Stream: edge-centric graph processing using streaming partitions (2013) | 10.1145/2517349.2522740 | s2 2-hop, score 8.19, 4 links | rejected: static out-of-core system; r1 scope |
| The adaptive radix tree: ARTful indexing for main-memory databases (2013) | 10.1109/ICDE.2013.6544812 | s2 2-hop, score 8.19, 4 links | rejected: general index structure; RadixGraph carded |
| Trinity: a distributed graph engine on a memory cloud (2013) | 10.1145/2463676.2467799 | s2 2-hop, score 8.19, 4 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| KONECT: the Koblenz network collection (2013) | 10.1145/2487788.2488173 | s2 2-hop, score 8.19, 4 links | rejected: dataset collection; r7 scope |
| Managing Large Graphs on Multi-Cores with Graph Awareness (2012) | s2:9207a7356d90343b5107e3e445fa7de86f3078eb | s2 2-hop, score 8.12, 4 links | pending |
| An interactive spatio-temporal task computing framework with incremental graph reconstruction for remote sensing cloud platforms (2026) | 10.1080/17538947.2026.2761201 | s2 2-hop, score 8.0, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Group formation in large social networks: membership, growth, and evolution (2006) | 10.1145/1150402.1150412 | s2 2-hop, score 8.0, 4 links | pending |
| EDTC: Exact Triangle Counting for Dynamic Graphs on GPU (2026) | 10.1109/TPDS.2025.3627974 | s2 2-hop, score 8.0, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Distributed-memory Algorithms for Sparse Matrix Permutation, Extraction, and Assignment (2025) | 10.48550/arXiv.2509.20776 | s2 2-hop, score 7.94, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| HourglassSketch: An Efficient and Scalable Framework for Graph Stream Summarization (2025) | 10.1109/ICDE65448.2025.00016 | s2 2-hop, score 7.94, 3 links | pending |
| DiTile-DGNN: An Efficient Accelerator for Distributed Dynamic Graph Neural Network Inference (2025) | 10.1145/3695053.3731017 | s2 2-hop, score 7.94, 2 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| A High-Performance and Flexible Accelerator for Dynamic Graph Convolutional Networks (2025) | 10.23919/DATE64628.2025.10992726 | s2 2-hop, score 7.94, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| OHMiner: An Overlap-centric System for Efficient Hypergraph Pattern Mining (2025) | 10.1145/3689031.3717474 | s2 2-hop, score 7.94, 3 links | rejected: continuous pattern matching or mining; outside the product's operations |
| BG3: A Cost Effective and I/O Efficient Graph Database in Bytedance (2024) | 10.1145/3626246.3653373 | s2 2-hop, score 7.88, 3 links | pending |
| Towards Scalable and Practical Batch-Dynamic Connectivity (2024) | 10.14778/3712221.3712250 | s2 2-hop, score 7.88, 3 links | pending: PVLDB 2024 practical batch-dynamic connectivity |
| AMC: Access to Miss Correlation Prefetcher for Evolving Graph Analytics (2024) | 10.48550/arXiv.2406.14008 | s2 2-hop, score 7.88, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| DF Louvain: Fast Incrementally Expanding Approach for Community Detection on Dynamic Graphs (2024) | 10.48550/arXiv.2404.19634 | s2 2-hop, score 7.88, 2 links | rejected: same author and method family as sahu-2024-dfleiden (carded) |
| Efficient Exact and Approximate Betweenness Centrality Computation for Temporal Graphs (2024) | 10.1145/3589334.3645438 | s2 2-hop, score 7.88, 3 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| Clock-G: Temporal Graph Management System (2023) | 10.1007/978-3-662-68014-8_1 | s2 2-hop, score 7.81, 3 links | pending: temporal graph management with space-efficient snapshots (ICDE 2022) |
| On Querying Connected Components in Large Temporal Graphs (2023) | 10.1145/3589315 | s2 2-hop, score 7.81, 3 links | pending |
| Enhancing Interval-centric Distributed Computing to Support Incremental Graphs (2023) | 10.1109/CCGridW59191.2023.00072 | s2 2-hop, score 7.81, 2 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| On Computing Optimal Temporal Branchings (2023) | 10.1007/978-3-031-43587-4_8 | s2 2-hop, score 7.81, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Clock-G: A temporal graph management system with space-efficient storage technique (2022) | 10.1109/icde53745.2022.00215 | s2 2-hop, score 7.75, 3 links | pending: temporal graph management with space-efficient snapshots (ICDE 2022) |
| VeilGraph: incremental graph stream processing (2022) | 10.1186/s40537-022-00565-8 | s2 2-hop, score 7.75, 3 links; also dossantos-2025-landscape | rejected: approximate computation on a subset of vertices; outside the exactness contract |
| Optimizing Vertex Pressure Dynamic Graph Partitioning in Many-Core Systems (2021) | 10.1109/TC.2021.3059386 | s2 2-hop, score 7.69, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Evaluating Complex Queries on Streaming Graphs (2021) | 10.48550/arXiv.2101.12305 | s2 2-hop, score 7.69, 3 links | rejected: continuous query processing over streams; outside the product's operations |
| Chianina: an evolving graph system for flow- and context-sensitive analyses of million lines of C code (2021) | 10.1145/3453483.3454085 | s2 2-hop, score 7.69, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| A model and query language for temporal graph databases (2021) | 10.1007/s00778-021-00675-4 | s2 2-hop, score 7.69, 3 links | pending: T-GQL model (VLDB J 2021) |
| Things to Consider to Enable Dynamic Graphs in Processing-in-Memory (2020) | 10.1145/3422575.3422801 | s2 2-hop, score 7.62, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Parallel Batch-Dynamic k-Clique Counting (2020) | 10.48550/arXiv.2003.13585 | s2 2-hop, score 7.62, 3 links | rejected: continuous pattern matching or mining; outside the product's operations |
| Exploring accelerator and parallel graph algorithmic choices for temporal graphs (2020) | 10.1145/3380536.3380540 | s2 2-hop, score 7.62, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Finding Top-k Nodes for Temporal Closeness in Large Temporal Graphs (2020) | 10.3390/a13090211 | s2 2-hop, score 7.62, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Finding temporal patterns using algebraic fingerprints (2020) | 10.48550/arXiv.2001.07158 | s2 2-hop, score 7.62, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Finding Path Motifs in Large Temporal Graphs Using Algebraic Fingerprints (2020) | 10.1089/big.2020.0078 | s2 2-hop, score 7.62, 3 links | rejected: continuous pattern matching or mining; outside the product's operations |
| Pattern detection in large temporal graphs using algebraic fingerprints (2020) | 10.1137/1.9781611976236.5 | s2 2-hop, score 7.62, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| A Foundation of Lazy Streaming Graphs (2019) | 10.48550/arXiv.1911.10982 | s2 2-hop, score 7.56, 3 links | pending |
| Auxo: a temporal graph management system (2019) | 10.26599/bdma.2018.9020030 | s2 2-hop, score 7.56, 3 links | pending |
| Analyzing Temporal Graphs with Gradoop (2019) | 10.1007/s13222-019-00325-8 | s2 2-hop, score 7.56, 3 links | rejected: distributed |
| Approximating the Temporal Neighbourhood Function of Large Temporal Graphs (2019) | 10.3390/a12100211 | s2 2-hop, score 7.56, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Enabling lock-free concurrent workers over temporal graphs composed of multiple time-series (2018) | 10.1145/3167132.3167255 | s2 2-hop, score 7.5, 3 links | pending |
| Enhancing the Scalability and Performance of Iterative Graph Algorithms on Apache Storm (2018) | 10.1109/BigData.2018.8622147 | s2 2-hop, score 7.5, 3 links | rejected: hardware, domain application or stream-engine integration |
| A low-latency computing framework for time-evolving graphs (2018) | 10.1007/s11227-018-2725-7 | s2 2-hop, score 7.5, 3 links | pending |
| ATMoN: Adapting the "Temporality" in Large-Scale Dynamic Networks (2018) | 10.1109/ICDCS.2018.00047 | s2 2-hop, score 7.5, 3 links | pending |
| Tink: A Temporal Graph Analytics Library for Apache Flink (2018) | 10.1145/3184558.3186934 | s2 2-hop, score 7.5, 3 links | rejected: temporal analytics library on Apache Flink (distributed); Raphtory and Kairos carded |
| Using Compressed Suffix-Arrays for a compact representation of temporal-graphs (2018) | 10.1016/j.ins.2018.07.023 | s2 2-hop, score 7.5, 3 links | pending: compact temporal graph representations (Brisaboa et al.), adjacent community |
| Fully dynamic maximal independent set with sublinear update time (2018) | 10.1145/3188745.3188922 | s2 2-hop, score 7.5, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Analyzing Complex Data in Motion at Scale with Temporal Graphs (2017) | 10.18293/SEKE2017-048 | s2 2-hop, score 7.44, 3 links | pending |
| Tegra Time-evolving Graph Processing on Commodity Clusters (2017) | s2:87331196fe8b9743620f16ba02ddf21f251bfdb0 | s2 2-hop, score 7.44, 3 links | accepted: card iyer-2021-tegra |
| Exact and Parallel Triangle Counting in Dynamic Graphs (2017) | 10.1109/HiPC.2017.00011 | s2 2-hop, score 7.44, 3 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| Incremental, iterative data processing with timely dataflow (2016) | 10.1145/2983551 | s2 2-hop, score 7.38, 3 links | pending: CACM 2016 summary of Naiad/differential; may substitute for the missing Naiad paper |
| Comprehensive Survey on Dynamic Graph Models (2016) | 10.14569/IJACSA.2016.070273 | s2 2-hop, score 7.38, 3 links | pending |
| LEOPARD: Lightweight Edge-Oriented Partitioning and Replication for Dynamic Graphs (2016) | 10.14778/2904483.2904486 | s2 2-hop, score 7.38, 3 links | rejected: dynamic graph partitioning for distribution |
| An Introduction to Temporal Graphs: An Algorithmic Perspective* (2015) | 10.1080/15427951.2016.1177801 | s2 2-hop, score 7.31, 3 links | pending: Michail 2016 survey of temporal graph algorithms; vocabulary check |
| Behavior Query Discovery in System-Generated Temporal Graphs (2015) | 10.14778/2856318.2856320 | s2 2-hop, score 7.31, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| On querying historical evolving graph sequences (2011) | 10.14778/3402707.3402713 | s2 2-hop, score 7.06, 3 links | pending: PVLDB 2011 historical sequences (FVF) |
| DyGMIS: Fast and Scalable Fully Dynamic MIS Maintenance on Large Evolving Graphs (2026) | 10.1145/3832810.3832923 | s2 2-hop, score 7.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Future-Proof Data Systems (2026) | 10.14778/3827998.3838711 | s2 2-hop, score 7.0, 3 links | pending: PVLDB 2026 vision paper; title suggests format evolution |
| GECKO: Graph-Evolving aware ChecKpOinter for Intermittent Systems (2026) | 10.1145/3816440.3818584 | s2 2-hop, score 7.0, 2 links | rejected: hardware, domain application or stream-engine integration |
| Querying Cohesive Subgraphs in Temporal Graphs (2026) | 10.1145/3802103 | s2 2-hop, score 7.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| T-Control: An Efficient Dynamic Tensor Rematerialization System for DNN Training (2026) | 10.1145/3779212.3790230 | s2 2-hop, score 7.0, 3 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| ComNetX: Local Hierarchical Adaptation for Dynamic Community Detection (2026) | 10.48550/arXiv.2608.16906 | s2 2-hop, score 7.0, 2 links | pending |
| Parallel Algorithms for Higher-Order Temporal H-Index Computation (2026) | arXiv:2611.09649 | s2 2-hop, score 7.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| TGMS: An Agent-Native Bi-Temporal Graph Management System (2026) | 10.48550/arXiv.2607.10265 | s2 2-hop, score 7.0, 2 links | pending |
| Querying Historical $k$-Dense Subgraphs on Temporal Graphs (2026) | 10.1109/ICDE65706.2026.00008 | s2 2-hop, score 7.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Partially Dynamic Algorithms for Single-Source Temporal Paths (2026) | arXiv:2611.06387 | s2 2-hop, score 7.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Temporal robustness hierarchies distinguish structural and quantum-feasible traversals in living networks (2026) | 10.21203/rs.3.rs-11044056/v1 | s2 2-hop, score 7.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Efficient Multi-Query Optimization for Continuous Subgraph Matching Over Streaming Graphs (2026) | 10.1109/TKDE.2026.3721816 | s2 2-hop, score 7.0, 1 links | rejected: continuous pattern matching or mining; outside the product's operations |
| New Algorithms for Incremental Minimum Spanning Trees and Temporal Graph Applications (2025) | 10.48550/arXiv.2504.04619 | s2 2-hop, score 6.94, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| ParaCOSM: A Parallel Framework for Continuous Subgraph Matching (2025) | 10.1145/3754598.3754603 | s2 2-hop, score 6.94, 3 links | rejected: continuous pattern matching or mining; outside the product's operations |
| gSubCSR: Dynamic Graph Algorithms for Out-of-GPU-Memory Computation (2025) | 10.1109/HiPCW66559.2025.00112 | s2 2-hop, score 6.94, 2 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| LD-Leiden: Local Parallel Community Detection in Large Dynamic Networks (2025) | arXiv:2502.18497 | s2 2-hop, score 6.94, 2 links | accepted: card bokov-2025-ldleiden |
| Bursting Flow Query on Large Temporal Flow Networks (2025) | 10.1145/3709737 | s2 2-hop, score 6.94, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Terminus: A Programmable Accelerator for Read and Update Operations on Sparse Data Structures (2024) | 10.1109/MICRO61859.2024.00092 | s2 2-hop, score 6.88, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Teaching Parallel Algorithms Using the Binary-Forking Model (2024) | 10.1109/IPDPSW63119.2024.00080 | s2 2-hop, score 6.88, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Discrete Algorithms on Modern and Emerging Compute Infrastructure (Dagstuhl Seminar 24201) (2024) | 10.4230/DagRep.14.5.12 | s2 2-hop, score 6.88, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Fast Iterative Graph Computing with Updated Neighbor States (2024) | 10.1109/ICDE60146.2024.00193 | s2 2-hop, score 6.88, 3 links | pending |
| SoK: The Faults in our Graph Benchmarks (2024) | 10.48550/arXiv.2404.00766 | s2 2-hop, score 6.88, 3 links | rejected: benchmark or evaluation of other systems; r7 scope (SoK of graph benchmark faults passed to r7) |
| A Streaming Graph Partitioning Method to Achieve High Cohesion and Equilibrium via Multiplayer Repeated Game (2024) | 10.1109/TCSS.2022.3226230 | s2 2-hop, score 6.88, 2 links | rejected: dynamic graph partitioning for distribution |
| Streaming Matching and Edge Cover in Practice (2024) | 10.4230/LIPIcs.SEA.2024.12 | s2 2-hop, score 6.88, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Observations and Opportunities in Solving Large-Scale Graph Data Processing Challenges at ByteDance by Using Heterogeneous Hardware (2024) | 10.1109/ICDE60146.2024.00470 | s2 2-hop, score 6.88, 2 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Towards High-Performance Graph Processing: From a Hardware/Software Co-Design Perspective (2024) | 10.1007/s11390-024-4150-0 | s2 2-hop, score 6.88, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| On computing optimal temporal branchings and spanning subgraphs (2024) | 10.1016/j.jcss.2024.103596 | s2 2-hop, score 6.88, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| HOT: Higher-Order Dynamic Graph Representation Learning with Efficient Transformers (2023) | 10.48550/arXiv.2311.18526 | s2 2-hop, score 6.81, 2 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Parallel Techniques for Compressing and Querying Massive Social Networks (2023) | 10.1109/IPDPSW59300.2023.00140 | s2 2-hop, score 6.81, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| High-Performance and Flexible Parallel Algorithms for Semisort and Related Problems (2023) | 10.1145/3558481.3591071 | s2 2-hop, score 6.81, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| BP-tree: Overcoming the Point-Range Operation Tradeoff for In-Memory B-trees (2023) | 10.14778/3611479.3611502 | s2 2-hop, score 6.81, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Mammoths Are Slow: The Overlooked Transactions of Graph Data (2023) | 10.14778/3636218.3636241 | s2 2-hop, score 6.81, 3 links | rejected: transactional or MVCC concern; not in the product |
| Affinity Alloc: Taming Not - So Near-Data Computing (2023) | 10.1145/3613424.3623778 | s2 2-hop, score 6.81, 3 links | rejected: hardware, domain application or stream-engine integration |
| An Efficient Built-in Temporal Support in MVCC-based Graph Databases (2023) | 10.48550/arXiv.2304.12212 | s2 2-hop, score 6.81, 3 links | rejected: transactional or MVCC concern; not in the product |
| A Distributed Algorithm for Identifying Strongly Connected Components on Incremental Graphs (2023) | 10.1109/SBAC-PAD59825.2023.00020 | s2 2-hop, score 6.81, 2 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| PSMiner: A Pattern-Aware Accelerator for High-Performance Streaming Graph Pattern Mining (2023) | 10.1109/DAC56929.2023.10247902 | s2 2-hop, score 6.81, 2 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| ByteGraph: A High-Performance Distributed Graph Database in ByteDance (2022) | 10.14778/3554821.3554824 | s2 2-hop, score 6.75, 3 links | rejected: temporal graph computing engine on GPU/distributed (TeGraph family) |
| DynamAP: Architectural Support for Dynamic Graph Traversal on the Automata Processor (2022) | 10.1145/3556976 | s2 2-hop, score 6.75, 2 links | rejected: hardware, domain application or stream-engine integration |
| A hybrid adjacency and time-based data structure for analysis of temporal networks (2022) | 10.1007/s41109-022-00489-5 | s2 2-hop, score 6.75, 3 links | accepted: card holme-2012-temporal |
| Graph data temporal evolutions: From conceptual modelling to implementation (2022) | 10.1016/j.datak.2022.102017 | s2 2-hop, score 6.75, 3 links | pending |
| Optimizing Differentially-Maintained Recursive Queries on Dynamic Graphs (2022) | 10.14778/3551793.3551862 | s2 2-hop, score 6.75, 2 links | rejected: continuous query processing over streams; outside the product's operations |
| Towards PageRank Update in a Streaming Graph by Incremental Random Walk (2022) | 10.1109/ACCESS.2022.3149296 | s2 2-hop, score 6.75, 2 links | rejected: random-walk engines; not in the planned catalog |
| Temporal networks in biology and medicine: a survey on models, algorithms, and tools (2022) | 10.1007/s13721-022-00406-x | s2 2-hop, score 6.75, 2 links | accepted: card holme-2012-temporal |
| Postmortem Computation of Pagerank on Temporal Graphs (2022) | 10.1145/3545008.3545055 | s2 2-hop, score 6.75, 2 links | pending (priority): PageRank at many time points of a temporal event database (ICPP 2022); the closest work to m7-05's k-time-point PageRank |
| GraphScope: A Unified Engine For Big Graph Processing (2021) | 10.14778/3476311.3476369 | s2 2-hop, score 6.69, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Columnar Storage and List-based Processing for Graph Database Management Systems (2021) | 10.14778/3476249.3476297 | s2 2-hop, score 6.69, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Integrating Column-Oriented Storage and Query Processing Techniques Into Graph Database Management Systems (2021) | 10.48550/arXiv.2103.02284 | s2 2-hop, score 6.69, 3 links | accepted: card iyer-2021-tegra |
| Non-Blocking Dynamic Unbounded Graphs with Worst-Case Amortized Bounds (2021) | 10.4230/LIPIcs.OPODIS.2021.20 | s2 2-hop, score 6.69, 3 links | pending |
| Connected Components for Infinite Graph Streams: Theory and Practice (2021) | 10.48550/arXiv.2112.00098 | s2 2-hop, score 6.69, 2 links | pending |
| SpZip: Architectural Support for Effective Data Compression In Irregular Applications (2021) | 10.1109/ISCA52012.2021.00087 | s2 2-hop, score 6.69, 3 links | rejected: hardware, domain application or stream-engine integration |
| Gretch (2021) | 10.1145/3439803 | s2 2-hop, score 6.69, 3 links | pending |
| PolyGraph: Exposing the Value of Flexibility for Graph Processing Accelerators (2021) | 10.1109/ISCA52012.2021.00053 | s2 2-hop, score 6.69, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Distributed Graph Processing System and Processing-in-memory Architecture with Precise Loop-carried Dependency Guarantee (2021) | 10.1145/3453681 | s2 2-hop, score 6.69, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Toward a generalized notion of discrete time for modeling temporal networks (2021) | 10.1017/nws.2021.20 | s2 2-hop, score 6.69, 3 links | accepted: card holme-2012-temporal |
| Evaluating metrics in link streams (2021) | 10.1007/s13278-021-00759-7 | s2 2-hop, score 6.69, 3 links | pending |
| Computing Betweenness Centrality in Link Streams (2021) | 10.7155/jgaa.00620 | s2 2-hop, score 6.69, 3 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| GraphWalker: An I/O-Efficient and Resource-Friendly Graph Analytic System for Fast and Scalable Random Walks (2020) | s2:0b06ea5078c09b5b5e1f99760632a138d32ea0f7 | s2 2-hop, score 6.62, 3 links | rejected: random-walk engines; not in the planned catalog |
| ParlayLib - A Toolkit for Parallel Algorithms on Shared-Memory Multicore Machines (2020) | 10.1145/3350755.3400254 | s2 2-hop, score 6.62, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| The Graph Based Benchmark Suite (GBBS) (2020) | 10.1145/3398682.3399168 | s2 2-hop, score 6.62, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Practical parallel hypergraph algorithms (2020) | 10.1145/3332466.3374527 | s2 2-hop, score 6.62, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| ConnectIt: A Framework for Static and Incremental Parallel Graph Connectivity Algorithms (2020) | 10.48550/arXiv.2008.03909 | s2 2-hop, score 6.62, 2 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| An Efficient Approach to Finding Dense Temporal Subgraphs (2020) | 10.1109/TKDE.2019.2891604 | s2 2-hop, score 6.62, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| GraphPulse: An Event-Driven Hardware Accelerator for Asynchronous Graph Processing (2020) | 10.1109/MICRO50266.2020.00078 | s2 2-hop, score 6.62, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Subway: minimizing data transfer during out-of-GPU-memory graph processing (2020) | 10.1145/3342195.3387537 | s2 2-hop, score 6.62, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| SympleGraph: distributed graph processing with precise loop-carried dependency guarantee (2020) | 10.1145/3385412.3385961 | s2 2-hop, score 6.62, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Distributed Graph Processing: Techniques and Systems (2020) | 10.1007/978-981-16-0479-9_2 | s2 2-hop, score 6.62, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Restless reachability problems in temporal graphs (2020) | 10.1007/s10115-025-02405-6 | s2 2-hop, score 6.62, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Raphtory: Streaming analysis of distributed temporal graphs (2020) | 10.1016/j.future.2019.08.022 | s2 2-hop, score 6.62, 2 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| On Supporting Efficient Snapshot Isolation for Hybrid Workloads with Multi-Versioned Indexes (2019) | 10.14778/3364324.3364334 | s2 2-hop, score 6.56, 2 links | rejected: transactional or MVCC concern; not in the product |
| Parallel edge-based sampling for static and dynamic graphs (2019) | 10.1145/3310273.3323052 | s2 2-hop, score 6.56, 2 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Exploring Parallel Algorithmic Choices for Graph Analytics (2019) | s2:768a63aede6e2b232d2258f2ad2a7ffb0225347f | s2 2-hop, score 6.56, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| ARROW: Approximating Reachability Using Random Walks Over Web-Scale Graphs (2019) | 10.1109/ICDE.2019.00049 | s2 2-hop, score 6.56, 3 links | rejected: random-walk engines; not in the planned catalog |
| PnP: Pruning and Prediction for Point-To-Point Iterative Graph Analytics (2019) | 10.1145/3297858.3304012 | s2 2-hop, score 6.56, 3 links | pending |
| The Computational Complexity of Finding Temporal Paths under Waiting Time Constraints (2019) | 10.48550/arXiv.1909.06437 | s2 2-hop, score 6.56, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Distributed time-respecting flow graph pattern matching on temporal graphs (2019) | 10.1007/s11280-019-00674-0 | s2 2-hop, score 6.56, 2 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Log(graph): a near-optimal high-performance graph representation (2018) | 10.1145/3243176.3243198 | s2 2-hop, score 6.5, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Gaining Command on Geo-Distributed Graph Analytics (2018) | s2:8d6643b6dbf57dca21cbb1e87f609bf869766c64 | s2 2-hop, score 6.5, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| SIMD-X: Programming and Processing of Graph Algorithms on GPUs (2018) | 10.48550/arXiv.1812.04070 | s2 2-hop, score 6.5, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Tigr: Transforming Irregular Graphs for GPU-Friendly Graph Processing (2018) | 10.1145/3173162.3173180 | s2 2-hop, score 6.5, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| ShenTu: Processing Multi-Trillion Edge Graphs on Millions of Cores in Seconds (2018) | 10.1109/SC.2018.00059 | s2 2-hop, score 6.5, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Exploiting Locality in Graph Analytics through Hardware-Accelerated Traversal Scheduling (2018) | 10.1109/MICRO.2018.00010 | s2 2-hop, score 6.5, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| GraphIt: a high-performance graph DSL (2018) | 10.1145/3276491 | s2 2-hop, score 6.5, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Persistent Community Search in Temporal Networks (2018) | 10.1109/ICDE.2018.00077 | s2 2-hop, score 6.5, 3 links | accepted: card holme-2012-temporal |
| Sub-millisecond Stateful Stream Querying over Fast-evolving Linked Data (2017) | 10.1145/3132747.3132777 | s2 2-hop, score 6.44, 3 links | rejected: continuous query processing over streams; outside the product's operations |
| EmptyHeaded (2017) | 10.1145/3129246 | s2 2-hop, score 6.44, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| An Empirical Evaluation of In-Memory Multi-Version Concurrency Control (2017) | 10.14778/3067421.3067427 | s2 2-hop, score 6.44, 3 links | rejected: transactional or MVCC concern; not in the product |
| Scalable time-versioning support for property graph databases (2017) | 10.1109/BIGDATA.2017.8258092 | s2 2-hop, score 6.44, 3 links | pending |
| Graphflow: An Active Graph Database (2017) | 10.1145/3035918.3056445 | s2 2-hop, score 6.44, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Fast Computation of Dense Temporal Subgraphs (2017) | 10.1109/ICDE.2017.95 | s2 2-hop, score 6.44, 3 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Graphene: Fine-Grained IO Management for Graph Computing (2017) | s2:1cefc16d33c2edae687ebe38aef12fd2770ee8c2 | s2 2-hop, score 6.44, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Gunrock (2017) | 10.1145/3108140 | s2 2-hop, score 6.44, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Graspan: A Single-machine Disk-based Graph System for Interprocedural Static Analyses of Large-scale Systems Code (2017) | 10.1145/3037697.3037744 | s2 2-hop, score 6.44, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| To Push or To Pull: On Reducing Communication and Synchronization in Graph Computations (2017) | 10.1145/3078597.3078616 | s2 2-hop, score 6.44, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| LDBC Graphalytics: A Benchmark for Large-Scale Graph Analysis on Parallel and Distributed Platforms (2016) | 10.14778/3007263.3007270 | s2 2-hop, score 6.38, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Apache Spark (2016) | 10.1145/2934664 | s2 2-hop, score 6.38, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Understanding and Improving Graph Algorithm Performance (2016) | s2:6dbc215566937982fdbbea36acc85b96d114c8a3 | s2 2-hop, score 6.38, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| High-Level Programming Abstractions for Distributed Graph Processing (2016) | 10.1109/TKDE.2017.2762294 | s2 2-hop, score 6.38, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Modeling Sequence of Snapshots in Dynamic Graph (2016) | 10.1145/2908446.2908483 | s2 2-hop, score 6.38, 2 links | pending |
| Time Traveling in Graphs using a Graph Database (2016) | s2:0a41891974da95ec4c17c54b8a17773f7ade858e | s2 2-hop, score 6.38, 3 links | pending |
| EmptyHeaded: A Relational Engine for Graph Processing (2015) | 10.1145/2882903.2915213 | s2 2-hop, score 6.31, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Thinking Like a Vertex (2015) | 10.1145/2818185 | s2 2-hop, score 6.31, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| CellIQ : Real-Time Cellular Network Analytics at Scale (2015) | s2:d4f78f6ed1a3328dfe1ca8a3e6c78e5e60876635 | s2 2-hop, score 6.31, 3 links | rejected: hardware, domain application or stream-engine integration |
| Empowering Fast Incremental Computation over Large Scale Dynamic Graphs (2015) | 10.1109/IPDPSW.2015.136 | s2 2-hop, score 6.31, 2 links | pending |
| GraM: scaling graph computation to the trillions (2015) | 10.1145/2806777.2806849 | s2 2-hop, score 6.31, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Apache flink : Stream and batch processing in a single engine (2015) | s2:9278b8e5813948c51b288b9929784672682988da | s2 2-hop, score 6.31, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Towards large-scale graph stream processing platform (2014) | 10.1145/2567948.2580051 | s2 2-hop, score 6.25, 3 links | pending |
| A performance evaluation of open source graph databases (2014) | 10.1145/2567634.2567638 | s2 2-hop, score 6.25, 3 links | rejected: benchmark or evaluation of other systems; r7 scope (SoK of graph benchmark faults passed to r7) |
| GraphX: Graph Processing in a Distributed Dataflow Framework (2014) | 10.5555/2685048.2685096 | s2 2-hop, score 6.25, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| CuSha: vertex-centric graph processing on GPUs (2014) | 10.1145/2600212.2600227 | s2 2-hop, score 6.25, 3 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| TAO: Facebook's Distributed Data Store for the Social Graph (2013) | s2:39ac2e0fc4ec63753306f99e71e0f38133e58ead | s2 2-hop, score 6.19, 3 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| A new parallel algorithm for connected components in dynamic graphs (2013) | 10.1109/HiPC.2013.6799108 | s2 2-hop, score 6.19, 2 links | pending |
| LinkBench: a database benchmark based on the Facebook social graph (2013) | 10.1145/2463676.2465296 | s2 2-hop, score 6.19, 3 links | rejected: benchmark or evaluation of other systems; r7 scope (SoK of graph benchmark faults passed to r7) |
| Facilitating real-time graph mining (2012) | 10.1145/2390021.2390023 | s2 2-hop, score 6.12, 3 links | rejected: continuous pattern matching or mining; outside the product's operations |
| High-Performance Concurrency Control Mechanisms for Main-Memory Databases (2011) | 10.14778/2095686.2095689 | s2 2-hop, score 6.06, 3 links | rejected: transactional or MVCC concern; not in the product |
| Cassandra: a decentralized structured storage system (2010) | 10.1145/1773912.1773922 | s2 2-hop, score 6.0, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| Iterative methods for sparse linear systems (2003) | 10.1137/1.9780898718003 | s2 2-hop, score 6.0, 3 links | rejected: static or general system or algorithm library; covered by r1/r2/r5/r6 |
| An adaptive packed-memory array (2007) | 10.1145/1292609.1292616 | s2 2-hop, score 6.0, 3 links | pending |
| R-MAT: A Recursive Model for Graph Mining (2004) | 10.1137/1.9781611972740.43 | s2 2-hop, score 6.0, 3 links | rejected: continuous pattern matching or mining; outside the product's operations |
| CQELS-TrieGS Report: Snapshot-Consistent Constant-Delay Enumeration for Streaming Graph Queries (2026) | 10.48550/arXiv.2608.15927 | s2 2-hop, score 6.0, 1 links | rejected: continuous query processing over streams; outside the product's operations |
| Efficiently querying connected components in large temporal graphs via scalable and maintainable indices (2026) | 10.1007/s00778-026-00977-5 | s2 2-hop, score 6.0, 2 links | pending |
| Bal-DGCN: A Hardware Acceleration Framework for Balanced Computational Efficiency in DGCNs (2026) | 10.1109/TPDS.2026.3685513 | s2 2-hop, score 6.0, 2 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Maintaining Biconnected Components in Streaming Graphs (2026) | 10.1145/3802084 | s2 2-hop, score 6.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Static community detection algorithms for evolving networks (2010) | s2:bf400dc36c90ad0b4e25bf8bdefa8122c63b111c | s2 2-hop, score 6.0, 3 links | pending |
| Modeling and Analysis of Time-Varying Graphs (2010) | 10.48550/arXiv.1012.0260 | s2 2-hop, score 6.0, 1 links | pending |
| Exact edge cover by strict and non-strict temporal walks (2026) | arXiv:2611.28954 | s2 2-hop, score 6.0, 1 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| The Maximum τ‐Persistent Bipartition Problem: An Optimization Approach for Intrusion Detection in Heterogeneous In‐Vehicle Networks (2026) | 10.1002/net.70087 | s2 2-hop, score 6.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Computing All-Pairs Shortest Communication Time Paths for Periodically Varying Satellite Networks (2026) | arXiv:2610.17372 | s2 2-hop, score 6.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Tight bounds and output sensitive algorithms for maximal clique enumeration in link streams (2026) | arXiv:2610.11385 | s2 2-hop, score 6.0, 2 links | rejected: continuous pattern matching or mining; outside the product's operations |
| Temporal propagation centrality for influential-node identification in temporal networks (2026) | 10.1088/2632-072X/ae8210 | s2 2-hop, score 6.0, 2 links | accepted: card holme-2012-temporal |
| Conditional Entropy of Heat Diffusion on Temporal Networks (2026) | 10.48550/arXiv.2605.21514 | s2 2-hop, score 6.0, 2 links | accepted: card holme-2012-temporal |
| Temporal network analysis in systems biology: concepts, inference, and validation (2026) | 10.3389/fbinf.2026.1822526 | s2 2-hop, score 6.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Multi-parameter analysis of finding minors and induced subgraphs in edge-periodic temporal graphs (2026) | 10.1016/j.dam.2025.06.024 | s2 2-hop, score 6.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| ABFlow: Alert Bursting Flow Query in Streaming Temporal Flow Networks (2026) | 10.1145/3786619 | s2 2-hop, score 6.0, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Understanding Evolving Graph Structures for Large Discrete-Time Dynamic Graph Representation (2026) | 10.14778/3796195.3796201 | s2 2-hop, score 6.0, 1 links | pending |
| An efficient knowledge graph storage framework with adaptive query processing and online updating (2025) | 10.1007/s11280-025-01384-6 | s2 2-hop, score 5.94, 2 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Efficient Concurrent Updates to Persistent Randomized Binary Search Trees (2025) | 10.14778/3718057.3718074 | s2 2-hop, score 5.94, 2 links | pending |
| DCSR: A Dual-Layer Graph Storage Structure for Hybrid Transactional and Analytical Processing (2025) | 10.1109/ISPA67752.2025.00086 | s2 2-hop, score 5.94, 2 links | rejected: transactional or MVCC concern; not in the product |
| Shifting Transaction Isolation on Graphs: From Systems to Data (2025) | 10.14778/3749646.3749654 | s2 2-hop, score 5.94, 2 links | rejected: transactional or MVCC concern; not in the product |
| An Experimental Comparison of Tree-data Structures for Connectivity Queries on Fully-dynamic Undirected Graphs (2025) | 10.48550/arxiv.2501.02278 | s2 2-hop, score 5.94, 2 links | pending |
| TaGNN: An Efficient Topology-aware Accelerator for High-performance Dynamic Graph Neural Network (2025) | 10.1145/3712285.3759818 | s2 2-hop, score 5.94, 1 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Querying historical K-cores in large temporal graphs (2025) | 10.1007/s00778-025-00903-1 | s2 2-hop, score 5.94, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Minimum Spanning Tree Maintenance in Dynamic Graphs (2025) | 10.1145/3709704 | s2 2-hop, score 5.94, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Towards understanding news plagiarism: theoretical and experimental analysis (2025) | 10.1007/s11280-025-01387-3 | s2 2-hop, score 5.94, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| MaGNet-BN: Markov-Guided Bayesian Neural Networks for Calibrated Long-Horizon Sequence Forecasting and Community Tracking (2025) | 10.3390/math13172740 | s2 2-hop, score 5.94, 1 links | rejected: machine learning on dynamic graphs; not a storage, update or recomputation technique |
| Output-sensitive enumeration of maximal cliques in temporal graphs (2025) | 10.1016/j.dam.2025.02.025 | s2 2-hop, score 5.94, 2 links | rejected: continuous pattern matching or mining; outside the product's operations |
| Making the interval membership width of temporal graphs connected and bidirectional (2025) | 10.1016/j.jcss.2025.103684 | s2 2-hop, score 5.94, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Efficient Approximate Temporal Triangle Counting in Streaming with Predictions (2025) | 10.48550/arXiv.2506.13173 | s2 2-hop, score 5.94, 2 links | rejected: dynamic version of a specific algorithm outside the planned catalog, or a generic tensor compiler |
| Discovery of Temporal Network Motifs (2025) | 10.1109/TKDE.2025.3538514 | s2 2-hop, score 5.94, 2 links | rejected: continuous pattern matching or mining; outside the product's operations |
| Complexity Gaps Between Point and Interval Temporal Graphs for Some Reachability Problems (2025) | 10.4230/LIPIcs.SAND.2026.5 | s2 2-hop, score 5.94, 2 links | pending |
| Efficient Temporal Edge-Core Maintenance in Streaming Graphs (2025) | 10.14778/3785297.3785312 | s2 2-hop, score 5.94, 1 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Temporal Cycle Detection and Acyclic Temporization (2025) | 10.48550/arXiv.2503.02694 | s2 2-hop, score 5.94, 2 links | rejected: continuous pattern matching or mining; outside the product's operations |
| Dynamic-ACTS - A Dynamic Graph Analytics Accelerator For HBM-Enabled FPGAs (2024) | 10.1145/3662002 | s2 2-hop, score 5.88, 2 links | rejected: hardware-specific (GPU, FPGA, persistent memory, caches); outside the single-machine CPU scope (CLAUDE.md § 7) |
| Parallel k-Core Decomposition with Batched Updates and Asynchronous Reads (2024) | 10.1145/3627535.3638508 | s2 2-hop, score 5.88, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| GTX: A Transactional Graph Data System For HTAP Workloads (2024) | 10.48550/arXiv.2405.01448 | s2 2-hop, score 5.88, 1 links | rejected: same work as GTX above |
| GEAR: Graph-Evolving Aware Data Arranger to Enhance the Performance of Traversing Evolving Graphs on SCM (2024) | 10.1109/TCAD.2024.3447222 | s2 2-hop, score 5.88, 2 links | pending |
| Low-Latency Sliding Window Connectivity (2024) | 10.48550/arXiv.2410.00884 | s2 2-hop, score 5.88, 2 links | pending: follow-up of the carded sliding-window connectivity |
| Optimising Queries for Pattern Detection Over Large Scale Temporally Evolving Graphs (2024) | 10.1109/ACCESS.2024.3417352 | s2 2-hop, score 5.88, 2 links | rejected: temporal or dynamic version of a specific problem outside the planned catalog (kept: temporal paths and core numbers via carded works) |
| Shared-Memory Parallel Algorithms for Community Detection in Dynamic Graphs (2024) | 10.1109/IPDPSW63119.2024.00063 | s2 2-hop, score 5.88, 1 links | pending |
| Clustering time-evolving networks using the spatiotemporal graph Laplacian. (2024) | 10.1063/5.0228419 | s2 2-hop, score 5.88, 1 links | rejected: distributed system; single-machine scope, only transferable ideas kept by override |
| Community detection by influential nodes based on random walk distance (2024) | 10.1002/cpe.8135 | s2 2-hop, score 5.88, 2 links | rejected: random-walk engines; not in the planned catalog |
| Reproducibility Report for ACM SIGMOD 2022 Paper: “GraphZeppelin: Storage-Friendly Sketching for Connected Components on Dynamic Graph Streams” (2023) | s2:a192e7951edb55791dcebf15e0d606605b9742e4 | s2 2-hop, score 5.81, 2 links | accepted: card tench-2022-graphzeppelin |

## Search pass 2 (adjacent communities, Crossref; see search-log.md row 8)

| Title | Id | Found via | Decision |
|---|---|---|---|
| Anti-persistence: history independent data structures (2001) | 10.1145/380752.380844 | Crossref "history independent data structures" | accepted: card naor-2001-antipersistence |
| Anti-Persistence on Persistent Storage: History-Independent Sparse Tables and Dictionaries (2016) | 10.1145/2902251.2902276 | Crossref "anti-persistence history independent" | accepted: card bender-2016-antipersistence |
| Characterizing History Independent Data Structures (2005) | 10.1007/s00453-004-1140-z | Crossref "history independent data structures" | missing: Algorithmica, not open (Unpaywall); low priority, theory covered by Naor & Teague |
| History-Independent Dynamic Partitioning: Operation-Order Privacy in Ordered Data Structures (2024) | 10.1145/3651609 | Crossref "history independent data structures" | rejected: privacy of ordered structures; the vocabulary is already carded |
| Constructing and analyzing the LSM compaction design space (2021) | 10.14778/3476249.3476274 | Crossref "LSM-tree compaction design space" | accepted: card sarkar-2021-lsmcompaction |
| Compact Data Structures for Temporal Graphs (2013) | 10.1109/dcc.2013.59 | Crossref "compact data structures temporal graphs" | missing: DCC 2013, not open (Unpaywall); compressed temporal adjacency (adjacent community, r5) |
| Data structures for temporal graphs based on compact sequence representations (2015) | 10.1016/j.is.2015.02.002 | Crossref "compact data structures temporal graphs" | missing: Information Systems, not open (Unpaywall); same line as above |
| Clustering, Visualizing, and Navigating for Large Dynamic Graphs (2013) | 10.1007/978-3-642-36763-2_43 | Crossref "dynamic graph drawing large graphs stability online" | pending: GD 2012 (Sallaberry et al.), dynamic graphs at scale; not searched for an open copy |
| A Hybrid Model for Drawing Dynamic and Evolving Graphs (2006) | 10.1007/11618058_18 | same query | pending: GD 2005; small graphs, likely reject |
| Dynamic Graph Drawing (2001) | 10.1007/3-540-44969-8_9 | same query | rejected: tutorial chapter; superseded by beck-2014-dynamicstar |
| Versioned database storage using unitemporal relational database (2019) | 10.1109/informatics47936.2019.9119269 | Crossref "versioned dataset content-addressed merkle database" | rejected: relational versioning; table formats carded instead |
| Merkle DAG-based Distributed Data Model for Content-addressed Trust-less Verifiable Data (2022) | 10.1109/ubmk55850.2022.9919573 | same query | rejected: distributed content addressing; R1's chain needs no Merkle DAG |
| Reproducibility Report for ACM SIGMOD 2025 Paper 'Clementi' (2025) | 10.1145/3785021.3787982 | Crossref "reproducibility streaming graph processing evaluation" | rejected: unrelated system |

## Citation graph, pass 3 (OpenAlex, 2 hops, run by the coordinator; see search-log.md row 12)

Source: `/home/tux/graphlab/review-2026-12/citegraph/r9-dynamic-seeds.tsv` (400 ranked
candidates, seeds in `r9-dynamic-seeds.txt`). 294 of the 400 were already rows of this
queue (pass 1 through Semantic Scholar or pass 2); their decisions stand, and the
OpenAlex rank did not raise any of them above the rows already carded. The 106 new
candidates are triaged below. Most are static, distributed, GPU or hardware works that
co-cite the seeds; the decisive new rows are Rossetti & Cazabet's survey (334) and shared
arrangements (321), both kept as frontier.

| # (rank) | Score | Year | Title | Id | Found via | Decision |
|---|---|---|---|---|---|---|
| 39 | 36 | 2012 | Distributed GraphLab: a framework for machine learning and data mining in the cloud | 10.14778/2212351.2212354 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed ML framework, static graphs |
| 56 | 33 | 2015 | Chaos: scale-out graph processing from secondary storage | 10.1145/2815400.2815408 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed out-of-core static processing (r1/r8 scope) |
| 58 | 33 | 2012 | Direction-optimizing Breadth-First Search | 10.1109/sc.2012.50 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static BFS kernel (r2 scope) |
| 61 | 33 | 1990 | A Bridging Model for Parallel Computation | 10.1145/3749740.3749753 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: BSP model, background only |
| 78 | 30 | 2018 | Gluon: a communication-optimizing substrate for distributed heterogeneous graph analytics | 10.1145/3192366.3192404 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed communication substrate |
| 84 | 30 | 2016 | Load the edges you need: a generic I/O optimization for disk-based graph processing | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static out-of-core I/O (r1 scope) |
| 90 | 28 | 2026 | Efficient Learned Hierarchical Storage for Dynamic Graphs | 10.1145/3871072 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: in-memory learned index for single-edge updates (LHGstore, 2026); same class as RadixGraph/Spruce, carded; no format or result-key consequence |
| 110 | 27 | 2018 | Scalable Graph Processing Frameworks: A Taxonomy and Open Challenges | 10.1145/3199523 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: general taxonomy of distributed frameworks |
| 111 | 27 | 2017 | The ubiquity of large graphs and surprising challenges of graph processing | 10.1145/3186728.3164139 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: user survey of graph processing, covered by r10 |
| 115 | 27 | 2015 | GraphQ: graph query processing with abstraction refinement: scalable and programmable analytics over | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static query refinement |
| 116 | 27 | 2015 | GraphMat: high performance graph analytics made productive | 10.14778/2809974.2809983 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static SpMV framework (r2) |
| 117 | 27 | 2015 | NUMA-aware graph-structured analytics | 10.1145/2688500.2688507 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: NUMA static analytics (r2) |
| 118 | 27 | 2015 | NUMA-aware graph-structured analytics | 10.1145/2858788.2688507 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: duplicate of row above |
| 119 | 27 | 2015 | Scalability! but at what cost? | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static baselines argument (COST), known to the project; r2/r8 |
| 121 | 27 | 2013 | GPS: a graph processing system | 10.1145/2484838.2484843 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed Pregel clone |
| 148 | 24 | 2020 | IncGraph: An Improved Distributed Incremental Graph Computing Model and Framework based on Spark Gra | 10.1109/tkde.2020.3014150 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed incremental on Spark; techniques covered by Ingress/GraphBolt cards |
| 151 | 24 | 2019 | A Survey on Graph Processing Accelerators: Challenges and Opportunities | 10.1007/s11390-019-1914-z | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: hardware accelerators, excluded |
| 165 | 24 | 2010 | Measuring User Influence in Twitter: The Million Follower Fallacy | 10.1609/icwsm.v4i1.14033 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: dataset paper |
| 166 | 24 | 2005 | Graphs over time: densification laws, shrinking diameters and possible explanations | 10.1145/1081870.1081893 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: graph growth laws, not a technique; useful only as background for E1 shape |
| 168 | 24 | 1999 | The PageRank Citation Ranking : Bringing Order to the Web | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: PageRank origin, static |
| 172 | 22 | 2026 | Hardware-Accelerated Streaming Graph Processing with Fast Refinement | 10.1007/978-981-92-4805-6_30 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: hardware accelerator, excluded |
| 198 | 21 | 2019 | GraphQ: Scalable PIM-Based Graph Processing | 10.1145/3352460.3358256 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: PIM, excluded |
| 201 | 21 | 2018 | When is Graph Reordering an Optimization? Studying the Effect of Lightweight Graph Reordering Across | 10.1109/iiswc.2018.8573478 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static reordering (r2) |
| 202 | 21 | 2018 | Graph Processing on GPUs: A Survey | 10.1145/3128571 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU, excluded |
| 212 | 21 | 2017 | An experimental comparison of partitioning strategies in distributed graph processing | 10.14778/3055540.3055543 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed partitioning |
| 214 | 21 | 2016 | Graphicionado: A high-performance and energy-efficient accelerator for graph analytics | 10.1109/micro.2016.7783759 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: accelerator |
| 215 | 21 | 2016 | Gunrock: a high-performance graph processing library on the GPU | 10.1145/2851141.2851145 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |
| 217 | 21 | 2014 | ASPIRE: exploiting asynchronous parallelism in iterative algorithms using a relaxed consistency base | 10.1145/2660193.2660227 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed asynchrony |
| 219 | 21 | 2013 | TurboGraph: a fast parallel graph engine handling billion-scale graphs in a single PC | 10.1145/2487575.2487581 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static out-of-core (r1) |
| 220 | 21 | 2013 | Discretized streams: fault-tolerant streaming computation at scale | 10.1145/2517349.2522737 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed stream engine; DBSP/differential carded instead |
| 221 | 21 | 2013 | From "think like a vertex" to "think like a graph" | 10.14778/2732232.2732238 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed graph-centric model |
| 222 | 21 | 2012 | Green-Marl: a DSL for easy and efficient graph analysis | 10.1145/2150976.2151013 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static DSL |
| 223 | 21 | 2011 | Layered label propagation: a multiresolution coordinate-free ordering for compressing social network | 10.1145/1963405.1963488 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static compression ordering (r5) |
| 234 | 19 | 2025 | An efficient and scalable graph database with built-in temporal support | 10.1007/s00778-025-00932-w | OpenAlex 2 hops (coordinator, 2026-11-30) | accepted: noted as the journal extension of carded hou-2024-aeong; no new card (same design); closed (Springer) |
| 237 | 19 | 2024 | Dynamic Graph Databases with Out-of-order Updates (extended version) | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | accepted: same work as carded khan-2024-oooupdates (extended arXiv version); used as the full-text copy if the PVLDB one is short |
| 247 | 19 | 2023 | LSM-Subgraph: Log-Structured Merge-Subgraph for Temporal Graph Processing | 10.1007/978-3-031-25158-0_39 | OpenAlex 2 hops (coordinator, 2026-11-30) | pending: LSM-Subgraph (2023, temporal LSM); no abstract in OpenAlex, Springer closed; low priority, same class as LSMGraph |
| 248 | 19 | 2023 | Domain Specific Architectural Support to improve Security, Persistence, and Performance in General-P | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: architecture thesis |
| 259 | 18 | 2020 | Single machine graph analytics on massive datasets using Intel optane DC persistent memory | 10.14778/3389133.3389145 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: persistent memory, excluded |
| 261 | 18 | 2019 | AutoMine: harmonizing high-level abstraction and high performance for graph mining | 10.1145/3341301.3359633 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: graph mining, excluded |
| 266 | 18 | 2017 | Julienne: A Framework for Parallel Graph Algorithms using Work-efficient Bucketing | 10.1145/3087556.3087580 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static bucketing (r2) |
| 272 | 18 | 2016 | GTS: A Fast and Scalable Graph Processing Method based on Streaming Topology to GPUs | 10.1145/2882903.2915204 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |
| 273 | 18 | 2016 | Exploring the hidden dimension in graph processing | 10.5555/3026877.3026900 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static partitioning |
| 276 | 18 | 2015 | SYNC or ASYNC: time to fuse for distributed graph-parallel computation | 10.1145/2688500.2688508 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed |
| 277 | 18 | 2015 | Dynamic interaction graphs with probabilistic edge decay | 10.1109/icde.2015.7113363 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed sampling model (probabilistic edge decay); a semantics idea only, out of the planned catalog; noted as an alternative to hard windows |
| 281 | 18 | 2014 | FENNEL: streaming graph partitioning for massive scale graphs | 10.1145/2556195.2556213 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: partitioning |
| 282 | 18 | 2014 | Balanced graph edge partition | 10.1145/2623330.2623660 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: partitioning |
| 284 | 18 | 2013 | Mizan: a system for dynamic load balancing in large-scale graph processing | 10.1145/2465351.2465369 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed load balancing |
| 287 | 18 | 2010 | Massive streaming data analytics: A case study with clustering coefficients | 10.1109/ipdpsw.2010.5470687 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: early STINGER case study, superseded by carded streaming survey |
| 288 | 18 | 2008 | A large time-aware web graph | 10.1145/1480506.1480511 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: dataset |
| 292 | 16 | 2024 | Investigating storage models for various types historical graphs | 10.21203/rs.3.rs-5339175/v1 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: preprint, historical graphs in MongoDB; vertex-centric model, no technique that changes a decision |
| 299 | 16 | 2023 | An efficient hardware accelerator for monotonic graph algorithms on dynamic directed graphs | 10.1360/ssi-2022-0191 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: accelerator |
| 301 | 16 | 2022 | Temporal Regular Path Queries | 10.1109/icde53745.2022.00226 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: temporal regular path queries (pattern queries excluded by scope) |
| 305 | 16 | 2022 | Blaze: Fast Graph Processing on Fast SSDs | 10.1109/sc41404.2022.00049 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static SSD processing (r1 scope) |
| 306 | 15 | 2021 | GPU-Accelerated Graph Label Propagation for Real-Time Fraud Detection | 10.1145/3448016.3452774 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |
| 313 | 15 | 2021 | Compiling Graph Applications for GPU s with GraphIt | 10.1109/cgo51591.2021.9370321 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |
| 315 | 15 | 2021 | SISA: Set-Centric Instruction Set Architecture for Graph Mining on Processing-in-Memory Systems | 10.1145/3466752.3480133 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: PIM |
| 316 | 15 | 2021 | Random Walks on Huge Graphs at Cache Efficiency | 10.1145/3477132.3483575 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: random walks, excluded |
| 317 | 15 | 2021 | Workload Balancing via Graph Reordering on Multicore Systems | 10.1109/tpds.2021.3105323 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static reordering |
| 320 | 15 | 2020 | Distributed computing on event-sourced graphs | 10.18725/oparu-25258 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: thesis, distributed event-sourced graphs; event-sourcing idea already in R6 via DBSP and Raphtory |
| 321 | 15 | 2020 | Shared arrangements: practical inter-query sharing for streaming dataflows | 10.14778/3401960.3401974 | OpenAlex 2 hops (coordinator, 2026-11-30) | accepted: to read (abstract read): shared arrangements = one indexed state shared by many maintained queries; supports the "one time-sorted permutation as a shared derived artifact" point in § 6; not decision-changing, abstract only |
| 322 | 15 | 2020 | Dynamic Graphs on the GPU | 10.1109/ipdps47924.2020.00081 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |
| 323 | 15 | 2020 | Pangolin: an efficient and flexible graph mining system on CPU and GPU | 10.14778/3389133.3389137 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: graph mining |
| 324 | 15 | 2020 | Scaph: Scalable GPU-Accelerated Graph Processing with Value-Driven Differential Scheduling | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |
| 328 | 15 | 2019 | KnightKing: a fast distributed graph random walk engine | 10.1145/3341301.3359634 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: random walks |
| 329 | 15 | 2018 | GraFBoost: Using Accelerated Flash Storage for External Graph Analytics | 10.1109/isca.2018.00042 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: flash hardware (r1) |
| 330 | 15 | 2018 | Bridging the GAP: towards approximate graph analytics | 10.1145/3210259.3210269 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: approximation of static analytics |
| 333 | 15 | 2018 | Graphtides: a framework for evaluating stream-based graph processing platforms | 10.1145/3210259.3210262 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: benchmark for distributed stream platforms; G-Bench row already triaged |
| 334 | 15 | 2018 | Community Discovery in Dynamic Networks: A Survey | 10.1145/3172867 | OpenAlex 2 hops (coordinator, 2026-11-30) | accepted: to read (abstract read): Rossetti & Cazabet survey of dynamic community discovery; coverage check for incremental Leiden, OA; the frontier item named in synthesis § 11 |
| 335 | 15 | 2018 | Making pull-based graph processing performant | 10.1145/3178487.3178506 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static pull kernels (r2) |
| 336 | 15 | 2018 | GraphP: Reducing Communication for PIM-Based Graph Processing with Efficient Data Partition | 10.1109/hpca.2018.00053 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: PIM |
| 338 | 15 | 2017 | Squeezing out all the value of loaded data: an out-of-core graph processing system with reduced disk | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static out-of-core |
| 339 | 15 | 2017 | Graphie: Large-Scale Asynchronous Graph Traversals on Just a GPU | 10.1109/pact.2017.41 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |
| 340 | 15 | 2017 | GraphD: Distributed Vertex-Centric Graph Processing Beyond the Memory Limit | 10.1109/tpds.2017.2743708 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed out-of-core |
| 341 | 15 | 2017 | ForeGraph: Exploring Large-scale Graph Processing on Multi-FPGA Architecture | 10.1145/3020078.3021739 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: FPGA |
| 343 | 15 | 2016 | Efficient Algorithms for Temporal Path Computation | 10.1109/tkde.2016.2594065 | OpenAlex 2 hops (coordinator, 2026-11-30) | accepted: journal extension of carded wu-2014-temporalpaths; no new card (same algorithms) |
| 344 | 15 | 2016 | iGraph: an incremental data processing system for dynamic graph | 10.1007/s11704-016-5485-7 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed incremental system; class covered |
| 345 | 15 | 2016 | SNAP: A General-Purpose Network Analysis and Graph-Mining Library | 10.1145/2898361 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static library |
| 346 | 15 | 2015 | Fast Serializable Multi-Version Concurrency Control for Main-Memory Database Systems | 10.1145/2723372.2749436 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: transactional MVCC, Everygraph sells no transactions |
| 347 | 15 | 2015 | Locality Exists in Graph Processing: Workload Characterization on an Ivy Bridge Server | 10.1109/iiswc.2015.12 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static workload study |
| 348 | 15 | 2015 | SYNC or ASYNC: time to fuse for distributed graph-parallel computation | 10.1145/2858788.2688508 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: duplicate |
| 350 | 15 | 2015 | The case against specialized graph analytics engines | no DOI | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static engines argument |
| 351 | 15 | 2015 | Graph analytics using vertica relational database | 10.1109/bigdata.2015.7363873 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: relational static analytics |
| 352 | 15 | 2015 | HDRF: Stream-Based Partitioning for Power-Law Graphs | 10.1145/2806416.2806424 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: partitioning |
| 353 | 15 | 2014 | Storm@twitter | 10.1145/2588555.2595641 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed streams |
| 354 | 15 | 2014 | An experimental comparison of pregel-like graph processing systems | 10.14778/2732977.2732980 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed |
| 355 | 15 | 2014 | FlashGraph: Processing Billion-Node Graphs on an Array of Commodity SSDs | 10.48550/arxiv.1408.0500 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static SSD (r1) |
| 356 | 15 | 2014 | Fast Iterative Graph Computation: A Path Centric Approach | 10.1109/sc.2014.38 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static |
| 357 | 15 | 2013 | Maiter: An Asynchronous Graph Processing Framework for Delta-Based Accumulative Iterative Computatio | 10.1109/tpds.2013.235 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: Maiter, delta-based accumulative iteration; the delta-PageRank class is covered by Ingress and DF-PageRank cards |
| 358 | 15 | 2012 | Streaming graph partitioning for large distributed graphs | 10.1145/2339530.2339722 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: partitioning |
| 360 | 15 | 2010 | Piccolo: building fast, distributed programs with partitioned tables | 10.5555/1924943.1924964 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed |
| 361 | 15 | 2009 | User interactions in social networks and their implications | 10.1145/1519065.1519089 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: dataset study |
| 362 | 15 | 2009 | PEGASUS: A Peta-Scale Graph Mining System Implementation and Observations | 10.1109/icdm.2009.14 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: distributed static |
| 363 | 15 | 2007 | Link analysis using time series of web graphs | 10.1145/1321440.1321598 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: time series of PageRank over web snapshots; analysis use, no technique beyond Chronos/SAMS |
| 364 | 15 | 2005 | Incremental page rank computation on evolving graphs | 10.1145/1062745.1062885 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: incremental PageRank (2005), superseded by carded Bahmani 2010 and DF-PageRank; history-dependent result class already recorded |
| 366 | 15 | 1999 | On power-law relationships of the Internet topology | 10.1145/316188.316229 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: topology study |
| 367 | 15 | 1998 | The anatomy of a large-scale hypertextual Web search engine | 10.1016/s0169-7552(98)00110-x | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static |
| 370 | 13 | 2026 | GRBench: A Comprehensive Benchmark Evaluation for Graph-relational Data Management | 10.48550/arxiv.2608.31027 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: graph-relational benchmark (r12/r10) |
| 372 | 13 | 2026 | Ligra-DAT: Graph-Level Edge-Density-Based Threshold Selection for Ligra | 10.26599/tst.2026.9010089 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static kernel threshold |
| 375 | 13 | 2026 | High-Performance Graph Processing on NVMe SSDs via Chunk-Based Representation and Access | 10.1145/3829357 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: static NVMe processing; pass to r1 |
| 379 | 13 | 2026 | GCI: GPU-Centric Concurrent Incremental Analysis on Dynamic Graphs | 10.1007/978-981-92-7741-4_19 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |
| 383 | 13 | 2025 | Recent Advances in Efficient Dynamic Graph Processing | 10.3390/app15116003 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: survey of dynamic algorithms (centrality, coloring); Hanauer quick reference carded covers it with more depth |
| 385 | 13 | 2025 | TPVis: A Temporal Path Visualization System for Intuitive Understanding of Information Diffusion Ins | 10.1109/access.2025.3586044 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: temporal path visualization tool; r4 if anything |
| 390 | 13 | 2024 | Graph of Thoughts: Solving Elaborate Problems with Large Language Models | 10.1609/aaai.v38i16.29720 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: unrelated (LLM) |
| 396 | 13 | 2023 | RAGraph: A Region-Aware Framework for Geo-Distributed Graph Processing | 10.14778/3632093.3632094 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: geo-distributed |
| 397 | 13 | 2023 | Building a High-Performance Graph Storage on Top of Tree-Structured Key-Value Stores | 10.26599/bdma.2023.9020015 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: KV-store graph storage, single-edge OLTP class |
| 400 | 13 | 2023 | Incremental Connected Component Detection for Graph Streams on GPU | 10.3390/electronics12061465 | OpenAlex 2 hops (coordinator, 2026-11-30) | rejected: GPU |

## Late papers round (owner downloads, 2026-11-30): leads from the cards

| Title | Id | Found via | Decision |
|---|---|---|---|
| Wind-Bell Index (hash-and-bucket index for high-degree vertices) | survey ref [93] | backward from zhang-2026-dynsurvey | rejected: single-edge index structure; class covered by su-2025-revisiting |
| GraphTau (time-evolving graphs on a stream engine) | survey ref [137] | backward from zhang-2026-dynsurvey | rejected: snapshot windows over Spark-style streams; windows covered by § 6 cards |
| QRelevant (intersection-based evolving-graph queries) | survey ref [141] | backward from zhang-2026-dynsurvey | rejected: same idea as CommonGraph (carded) |
| Grapin; GPMA/GPMA+; LPMA (GPU dynamic graphs) | survey refs [149], [99], [4] | backward from zhang-2026-dynsurvey | rejected: GPU only |
| Sink handling in PageRank implementations (Sallinen et al., earlier work) | sallinen-2023-realtimepagerank ref [39] | backward | pending (frontier): would document the sink bug claim at its source; r7-trust may want it |
| Ohsaka et al. 2015, dynamic personalized PageRank (Gauss–Southwell) | sallinen-2023-realtimepagerank ref [32] | backward | pending (frontier) |
| Aster / Poly-LSM; BG3 (Bw-tree graph store) | wang-2026-bwgraph refs [39], [58] | backward | pending (frontier): LSM and Bw-tree graph stores, no format consequence expected |
