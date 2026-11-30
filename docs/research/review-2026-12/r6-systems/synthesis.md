# r6-systems: synthesis (checkpoint 3)

Status: **saturated for decisions; frontier recorded** (search-log.md, "Saturation").
The seeded systems are read in code at a recorded commit; the query side (section 10)
has a first pass plus full reads of its key papers; the coordinator's citation graph is
triaged (queue.md). Coverage stated openly: 11 papers read in full (4 at checkpoint 2,
7 in this round), 17 systems read in code, the rest partial, secondary or abstract as
each card says. Section 11 lists what this round changed. The open frontier is in
[queue.md](queue.md).

Labels: **[C]** read in code at the commit in the card; **[P]** read in a paper or vendor
page; **[S]** read by a subagent and not re-checked by me; **[R]** our own result file;
**[E]** estimate or arithmetic.

## 1. Answers to the area's questions

**Which systems compete with us, where, and on which techniques?** Three groups.
- *In-RAM analytics libraries* (NetworKit and its fork Icebug, igraph, graph-tool,
  LAGraph/GraphBLAS, Neo4j GDS, NeuG GDS, ArcadeDB's GAV): compete on kernel speed and
  catalog breadth for graphs that fit in memory.
- *Embedded graph databases with analytics* (LadybugDB, ArcadeDB, NeuG, DuckDB with
  DuckPGQ or DuckGQL, Grafeo): compete on the workflow (store, query, analyse in one
  process) and on the query language, which we do not build (ADR 0021).
- *Capacity under a budget* (graphframes-rs on DataFusion; sparx by its README): the only
  projects found that run billion-edge kernels under a hard memory limit on one machine.
  graphframes-rs took about 41 minutes for WCC on twitter_mpi on two cores under 10 GB
  [P, card `sinchenko-2026-graphframes-rs`].

No system found combines a hard budget with exact refusal, out-of-core execution of the
main kernels, thread-count-independent results, and a map. Each of those exists alone
somewhere (section 3). Thread-count-independent Leiden in particular now exists outside
Everygraph: clust-libreville-rs claims identical labels at any thread count and across
x86_64 and aarch64, in RAM and without a budget (card `clustlibreville-2026-systems`,
r3's code read). What stays ours is identity across memory budgets and storage tiers, out
of core, inside one workflow.

**Where are they ahead?**
- *Catalog breadth:* Neo4j GDS (about 60 production algorithms, embeddings, similarity)
  [S], NetworKit/Icebug (centralities, distances, generators, sparsification) [S],
  igraph (communities and layouts) [S], ArcadeDB (about 70 procedures, but see the
  Leiden finding) [C].
- *Query language and transactions:* LadybugDB, ArcadeDB, NeuG, Neo4j.
- *Incremental analytic views:* ArcadeDB's GAV with a delta overlay and a freshness
  certificate [C]; DuckGQL's projections with a small insert delta [P].
- *Published Graphalytics tables:* ArcadeDB (graphs up to 64 M edges, laptop) and NeuG
  (Friendster on a 32-core server) publish full tables; we publish none yet.
- *Speed in RAM on the kernels where others are best:* GAP and GBBS (r2 owns that).

**Is our lead over NetworKit still true against Icebug?** Probably yes on PageRank, WCC
and determinism; level on k-core and Leiden; unmeasured. Evidence:
- Today, against NetworKit 11.3 on orkut at 16 cores [R,
  `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`]: PageRank 0.504 s
  against 2.738 s (5.4×) and 1.03 against 6.28 GiB peak; WCC 0.020 against 0.25 s; k-core
  0.575 against 0.585 s (level); Leiden 5.25 s (lab, deterministic) against 5.58 s
  (level).
- Icebug changes the storage (u64 Arrow CSR instead of vectors of vectors) but not the
  PageRank code: a division per edge and a norm pass per iteration remain
  (icebug PageRank.cpp:259-345) [C]. Graph memory on orkut drops to about 1.9 GB
  against our 0.94 GB raw [E].
- Icebug promises no determinism; its Leiden warns about disconnected communities [C].
- Experiment E-r6-1 (section 6) settles it.

**Should Ladybug be a competitor, a component, a partner, or several?** Several, with a
narrow role each:
- *Competitor* in the workflow (an embedded store with Cypher, Icebug analytics and
  Bugscope as a viewer) for graphs that fit in RAM. Not a competitor in kernel speed:
  NeuG's table shows ladybug 0.18.0 at 2,667 s for PageRank and 991 s for WCC on
  Friendster, 180× and 1,000× slower than NeuG [P, card `neug-2026`].
- *Component* only through the query-language bridge (m9-03). The cost is now clear:
  LadybugDB accepts Arrow CSR only as UINT64 `indices` and `indptr`
  (arrow_rel_table.cpp:158-172) [C], so mounting our graph needs a uint64 copy, about
  29 GB for Friendster [E]. m6-03 plans uint32 indices, which LadybugDB refuses.
- *Partner* on the interchange format: icebug-disk is plain Parquet CSR, cheap to write
  (card `icebug-format-2026`).
- Not a component for analytics: its algorithm extension depends on Icebug, Arrow 26 and
  matching liblbug symbols, and did not run in four independent places (our lab
  0.22.3, ArcadeDB's harness 0.21.x, Bugscope's README, Grafeo's graph-bench 0.22.3)
  [C, P]. 0.23.0 pins the
  dependencies (PR #1467); we have not run it.

## 2. Matrix: competitors × algorithms × resources

Legend: Y = available; P = planned in our plan; – = absent; ? = not checked; (a) approximate only.
Memory per edge is for an unweighted graph with both directions or a symmetric
adjacency, graph storage only.

| System | PR | BFS | SSSP | WCC/SCC | k-core | TC/LCC | CDLP/LPA | Louvain/Leiden | Betweenness/closeness | Embeddings | Layout | Query language | Graph bytes per edge | Beyond RAM | Budget or refusal | Determinism across threads | Source |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Everygraph (today; plan) | Y | Y | Y | Y/Y | Y | P (m3-08) | P (m4-09) | Leiden Y (library) | P (a) (m3-09) | – | lab; P (m5-01) | – (bridge P, m9-03) | about 5.8 compressed (23.17 bits per entry × 2) [R]; 8 raw u32 | semi-external PageRank measured; streaming source unfinished (#46); OOC Leiden lab only | hard budget, plan or refuse | contract D14 | README; FINDINGS |
| ArcadeDB 26.12 | Y | Y | Y | Y/Y | Y | Y/Y | Y | Louvain; "Leiden" is Louvain plus a connectivity split | Y | FastRP, Node2Vec, GraphSAGE, HashGNN | – | SQL, OpenCypher | 8 (int[] fwd and bwd) | no | per-call heap budget, refuses | PR, WCC, CDLP yes by construction; no statement | arcadedb-2026 [C] |
| LadybugDB 0.23 + algo ext. | Y (native, no dangling term) and GDS_ (undirected only) | GDS_ | – (paths in Cypher) | Y/Y | Y | – | PLP | Louvain, Leiden (Icebug) | GDS_ | Node2Vec | – | Cypher | native bit-packed; 16 via Arrow CSR u64 | storage via buffer manager; GDS_ in RAM | fixed pool (80% of RAM) | no (CAS sums; Icebug) | ladybugdb-2026 [C] |
| Icebug 13.6 | Y | Y | Y | Y/Y | Y | Y | PLP | PLM, ParallelLeidenView | Y and (a) | Node2Vec | MaxentStress, PivotMDS | – | 16 (u64 GraphR) | no | none | no | icebug-2026 [C] |
| NetworKit 11.3 | Y | Y | Y | Y/Y | Y | Y | PLP | PLM, ParallelLeiden | Y and (a) | Node2Vec | as Icebug | – | 16 + per-node vectors | no | none | no (thread-id seeds) | networkit-2026 [S, C] |
| NeuG 0.3 GDS | Y | Y | Y | Y/– | Y | Y | Y | Y/Y | – | – | – | Cypher | 8 (u32, out and in) | mmap of its files | none | fixed seeds; no statement | neug-2026 [C, S] |
| Neo4j GDS 2026.11 | Y | Y | Y | Y/Y | Y | Y | Y | Y/Y | Y | Y | – | Cypher (Neo4j) | about 3.6 (EE, delta-varlong) [P] | no | estimate range, refuses | per algorithm, some need concurrency 1 | neo4j-gds-2026 [S, C] |
| igraph 1.0 | Y | Y | Y | Y/Y | Y | Y | Y | Y/Y | Y | – | many | – | 32 | no | none | yes (single-threaded, seeded) | igraph-2026 [S] |
| graph-tool 4.1 | Y | Y | Y | Y/Y | Y | Y | – | SBM, modularity | Y | – | sfdp, others | – | 32 | no | none | no (per-thread RNG) | graph-tool-2026 [S] |
| LAGraph / GraphBLAS 10 | Y | Y | Y | Y/Y (exp.) | Y (exp.) | Y | Y (exp.) | – | Y | – | – | – | 8-16 | no | none | no for floats (stated) | szarnyas-2021-lagraph [S] |
| GFQL / Graphistry | via igraph or cuGraph | hops | – | via plugins | via plugins | – | via plugins | via plugins | via plugins | – | server (closed) | GFQL, Cypher | ≥ 32 with its index | no | GPU preflight | no statement | pygraphistry-2026 [S] |
| graphframes-rs | Y | – | MSSP | Y/– | – | – | – | – | – | – | – | DataFrame | Parquet on disk | yes, spills | DataFusion pool | not stated | sinchenko-2026-graphframes-rs [P] |
| DuckGQL | Y | Y | Y | Y/Y | – | Y | – | Louvain | closeness | – | – | GQL subset | CSR pages in DuckDB | pages evictable | DuckDB's | weighted SSSP ties vary | iyer-2026-duckgql [P] |
| sparx | Y | Y | Y | Y/Y | Y | Y | Y | Y/Y | Y and (a) | – | – | – | mmap | spills under a policy | memory policy | claims for some | sparx-2026 [P] |
| FalkorDB (Rust runtime, 2026-11) | Y (LAGraph, fixed 0.85 / 1e-4 / 100) | Y | Y (Dijkstra) | Y/– | – | – | Y | – | Y / harmonic | – | – | OpenCypher | GraphBLAS matrices; adjacency copy per call | no | query memory cap, aborts | not stated (GraphBLAS floats) | falkordb-2026 [C] |
| Memgraph MAGE (in memgraph repo) | Y | ? | ? | ? | ? | ? | ? | Louvain (Grappolo), Leiden | Y / Katz | node2vec | – | Cypher | objects about 150-250 B (storage card) | no | per-query limit, aborts | no (random_device seeds; per-thread blocks) | memgraph-2026-mage [C], memgraph-2026-storage [P] |
| clust-libreville-rs 0.1.1 | – | – | – | – | – | – | – | Leiden only | – | – | – | – | in RAM (kNN graphs) | no | none | yes, claimed and tested (1-16 threads, x86_64 and aarch64) | clustlibreville-2026-systems (r3 [C]) |
| GraphAlg / AvantGraph | Y | Y | Y | Y/– | – | (LCC expressible) | Y | – | – | – | – | Cypher + GraphAlg DSL | relational tables | engine's | none stated | not stated | degraaf-2026-graphalg [P] |
| rustworkx 0.18 | Y | Y | Y | Y/? | Y | Y (transitivity) | – | – | Y | – | ? | – | Rust petgraph graph | no | none | – | queue row (GitHub tree) |
| petgraph 0.8.3 | Y | Y | Y | Y/Y | – | – | – | – | – | – | – | – | generic Rust containers | no | none | – | queue row (docs.rs) |

Not in the matrix (cards hold the detail): DuckPGQ on DuckDB 2.0 and Grafeo (query engines,
section 10), onager and JGraphT (rows in queue.md), and the visual tools (r4 owns their techniques:
Gephi, Gephi Lite, Graphia, Cytoscape, Cosmograph, cosmos.gl, MSAGL.js).

## 3. The workflow, stage by stage: the Ladybug ecosystem against ours

| Stage | Ladybug ecosystem | Everygraph | Who is ahead |
|---|---|---|---|
| Storage | LadybugDB native (CSR node groups, bit-packed, buffer pool at 80% of RAM); or icebug-disk Parquet; or icebug-memory Arrow | `.eg`: compressed adjacency and columns, mmap, budgeted reads | Ladybug on mutability and transactions; us on bytes per edge and budgeted access |
| Import | COPY with spill; icebug-format converters (pyarrow, DuckDB, DataFusion) | ingest under a budget (text, Parquet planned) | level in kind; not measured head to head |
| Query | Cypher, factorized joins, recursive joins | traversal API, point queries; GQL by bridge later | Ladybug |
| Analysis | GDS_* rows over a u64 CSR copy (`PROJECT_GRAPH`) in RAM, or slow native kernels | kernels on the store, in RAM or semi-external, deterministic | us on scale and determinism; Ladybug on catalog breadth through Icebug |
| Communities | Icebug Louvain and Leiden (non-deterministic; may disconnect) | deterministic Leiden, out-of-core in the lab | us, if #60 lands; thread-independent Leiden in RAM also exists in clust-libreville-rs |
| Visualization | Bugscope: 10,000-edge prefix, live force layout, treemap and sunburst of Leiden on the sample | whole-graph map with exact numbers per level (lab only today) | Bugscope ships; ours is not built. On honesty, ours by design |

Each Ladybug stage hands the next a copy or a cap: the u64 CSR for GDS_, the 10,000-edge
prefix for the viewer. Our design keeps one store under one budget from import to map.
That is the differentiator to protect; it holds only if the map ships.

## 4. Techniques worth taking

| Technique | System and code | Where it would go | Conditions | Cost, risk | Cheapest test |
|---|---|---|---|---|---|
| Freshness certificate for derived files (source identity + exact derivation parameters in the header; refuse on mismatch) | ArcadeDB GraphAnalyticalViewCSRPersistence.java:18-60 | `.egmap`, derived views, any cached decode tier | a derived file outlives a session | small | touch the source, reopen; the derived file must be refused |
| One budget that counts a reclaimable cache; take pages back in large steps when a working set needs them | ArcadeDB AbstractAlgoProcedure.java:545-600 | r1/r11 memory arbitration | a warm block cache and a following kernel | medium; must stay exact | PageRank then Leiden under one budget: cache bytes given back, bytes re-read |
| Estimate as a required part of an algorithm's definition (from the declared state schema) | Neo4j GDS PageRankMemoryEstimateDefinition.java; pregel/ | r11 operation registry | every new kernel | small | registering a kernel without an estimate fails |
| Registry of algorithm shapes (one row per algorithm; shared input/output shapes) | LadybugDB extensions algo/src/function/gds_registry.cpp:1-80, 281-298 | r11/r2 operation registry | many algorithms with few result shapes | small | count lines to add one kernel |
| uint64 Arrow CSR export beside uint32 | LadybugDB arrow_rel_table.cpp:158-172; Icebug GraphR.hpp | m6-03 | mounting in LadybugDB or Icebug | small code; 8 B per entry copy, budgeted | mount orkut in LadybugDB 0.23.1; uint32 must be refused |
| icebug-disk export (Parquet CSR + schema.cypher) | icebug-format README | m6-05 | interop with LadybugDB, Polars | about one day [E] | 1-hop answers equal after mounting |
| Validation in an untimed step after a timed summary call | ArcadeDB harness, multivendor doc line 127 | m3-26 (already partly done by PR #250) | reference tools | small | a wrong reference output becomes `invalid` |
| Deterministic sampling keyed by sample index | NetworKit KadabraBetweenness.hpp:113-115 [S] | m3-09 | approximate betweenness | medium | same result at 1 and 16 threads |

| Plain offsets and degrees beside compressed lists | Ligra+ § 3 "Graph Storage" (full read) | m7-08 / ADR 0004 (T6) | point queries dominated by list location | 12-16 B per node | the T6 three-arm test |
| Chunk offsets inside long lists (every T = 1,000 entries) for parallel decode | Ligra+ § 3 "Parallel Decoding" | `.eg` adjacency, r5 | skewed degrees; one list larger than a thread's share | at most \|E\|/T offsets | decode time of the top-degree lists at 16 threads |
| Sketch during a pass that runs anyway, then choose the strategy before the next pass | Groß et al. CIDR 2025 § 3 (AMS + HLL from join-build hashes, 0.35% overhead) | r1/r11 planner (emphasis 1) | a choice between residency or algorithm variants | small | r11 design; not testable here |
| Size MS-BFS lanes from the budget; refuse or split the batch | Chakraborty and Salihoğlu § 4.2, § 5.6 (536 B per node per 64-lane morsel with paths; OOM on Graph500-28); DuckPGQ CIDR 2023 Listing 2 | #49, #91 | batch path queries | none | budget arithmetic in the batch API |

Rejected: `int[][]` adjacency per algorithm (ArcadeDB); CAS-accumulated float sums
(LadybugDB); thread-id seeding (NetworKit, graph-tool); a transactional delta overlay
before r9 shows a need (ArcadeDB's view package is 19,536 lines).

## 5. The owner's two emphases

**Use of the resources the user gives.**
- *Fixed pools:* LadybugDB (80% of RAM at open), NeuG (a memory level at open), the JVM
  heap for ArcadeDB and Neo4j GDS.
- *Estimate, then run or refuse:* Neo4j GDS (a min-max range), ArcadeDB (a per-call
  reservation), GFQL (a GPU preflight). None of them chooses a different strategy when
  the estimate does not fit; they refuse.
- *Adaptive inside a pool:* ArcadeDB's budget grows from a floor to half of (free heap +
  page cache) and reclaims the cache in quarter steps. DuckGQL's CSR pages live under
  DuckDB's buffer manager and are evicted under pressure: a derived CSR that degrades by
  paging, not by refusing. graphframes-rs degrades gradually through DataFusion spill
  pools, at a large constant cost.
- *Smooth partial residency* (hot lists in RAM, the rest streamed, the fraction chosen
  by a cost model): not found in any product-class competitor. Corrected by the
  coherence pass: research systems do size a resident set from the budget (GraphMP,
  NXgraph, G-Store, ChunkGraph, TurboGraph++; r1-ooc § 2.2). What nobody has is the
  fraction chosen by a cost model, in the ledger. r1 and r11 own the design. Aspen (r9) chunks lists but keeps all
  in RAM; it does not change this.
- *Choose at run time from cheap statistics:* DuckDB picks binary join or WCOJ from
  sketches built during the hash-join build (card `gross-2025-factorization`); Kùzu's
  recursive joins should pick the number of concurrent sources from the average degree
  (card `chakraborty-2025-recursive`, Fig. 13). Both are the shape the owner asks for:
  statistics gathered in a pass that runs anyway, used to choose the next step.

**Architecture quality.**
- Best extension points seen: the shape registry of the LadybugDB algo extension, Neo4j
  GDS's per-algorithm package with a required memory estimate and the Pregel framework,
  LAGraph's one file per algorithm over a small graph object with cached properties,
  Icebug's static variant over storage kinds (ReferenceGraph.hpp).
- Costs seen: ArcadeDB's 2,082-line kernel class and 2,418-line procedure base; NeuG's
  duplicated predicate variant of every kernel; LadybugDB's algorithm extension spread
  over three native libraries.

## 6. Benchmark candidates for the experiments step

Nothing was built or run. Every row needs the coordinator's approval. Costs are
estimates. Graphs already on this machine: orkut, Friendster (SNAP), lj.

| Id | What | Decides | Machine cost [E] | Setup cost [E] |
|---|---|---|---|---|
| E-r6-1 | Icebug 13.6 (PyPI wheel) on orkut and Friendster through `Graph.fromCSR` on a u64 export of our raw CSR: PageRank 20 iterations f64, WCC, k-core, ParallelLeidenView; 1 and 16 threads; interleaved with ours; `MemoryMax` 24 GiB (orkut) and 48 GiB (Friendster); outputs validated by `run.py validate` | "our lead over NetworKit holds against Icebug" | orkut about 15 min; Friendster about 45 min (u64 CSR about 29 GB plus arrays) | pip install in a venv under scratch; a runner function in `bench/runners/run.py` (about 1 hour) |
| E-r6-2 | LadybugDB 0.23.1: the F2 query bar again on lj (pinned), plus GDS_PAGE_RANK and GDS_LEIDEN after `PROJECT_GRAPH`; mount our uint64 Arrow CSR of lj and orkut | m7-06 re-run; m9-03 spike A preview; whether the extension loads | about 30 min | install, Arrow 26 dependency; about 2 hours; risk: the extension still fails to load (that is a result) |
| E-r6-3 | Graphalytics datagen-7_5-fb and graph500-22, our kernels (PR, WCC, BFS, SSSP where defined), validated by `everygraph-oracle ldbc`; compare by ratio with ArcadeDB's and NeuG's tables only | m8-11 readiness; external reference rows | about 20 min | dataset download about 1.2 GB; m1-20 already reads the format |
| E-r6-4 | Capacity: Friendster WCC and PageRank at 4, 8 and 16 GiB, ours against graphframes-rs at 2 and 16 cores | the "same budget" comparison for m8-03 | ours under 10 min; graphframes-rs 40+ min per run | a release build of graphframes-rs (DataFusion): heavy, about 15 min of 16 cores; needs approval |
| E-r6-5 | NeuG GDS on Friendster at 16 threads on this machine, with memory measured, against ours | an external Friendster row on the same hardware | load unknown, likely 10-20 min and > 30 GB | a wheel, if one exists; otherwise a C++ build (heavy) |
| E-r6-6 | ArcadeDB embedded (Python wheel) GAV on orkut: PageRank, WCC, CDLP | an in-heap JVM reference row | about 20 min, heap 16 GB | wheel about 70 MB |
| E-r6-7 | Point queries, three arms interleaved: EF offsets (today), plain decoded offsets, raw lists; neighbours and common neighbours on orkut at 1 and 16 threads (T6) | ADR 0004's point-query trigger; m7-08 | about 10 min | a lab prototype of the offsets tier, about half a day |
| E-r6-8 | 20-landmark labelling (HL-style) on orkut in RAM, then Friendster distance queries cold under `MemoryMax` 8 GiB, blocks read against bidirectional BFS (T10) | m7-07's design | build about 10 min on Friendster [E]; queries minutes | a lab prototype, about two days |

Priority: E-r6-1, then E-r6-7 (cheap, decides an open ADR trigger), then E-r6-3, then
E-r6-2. E-r6-4 to E-r6-6 only if m8-03 needs them.
All rows follow m3-26: pinned versions, validated outputs, the same precision, threads
pinned, idle machine for any number that is published.

## 7. QUESTIONS.md, where this area applies

- *Competitive with the best specialized implementation?* For in-RAM kernels, r2 owns
  the answer. From the systems side: ahead of NetworKit on PageRank and WCC on orkut,
  level on k-core and Leiden [R]; untested against Icebug, NeuG and ArcadeDB on the same
  machine.
- *Running directly on external representations (Arrow CSR, Icebug, GraphAr, LadybugDB,
  DuckDB):* the consumers we found want uint64 indices (LadybugDB, Icebug). Zero-copy
  from our default storage to them is impossible; from raw u32 arrays too. A budgeted
  u64 materialization is the honest path. Reading their formats (icebug-disk Parquet)
  into our ingest is straightforward.
- *Catalog against NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, LAGraph:* section
  2. The gaps users meet first are LCC/triangles and CDLP (both planned, and needed for
  Graphalytics), betweenness and closeness (planned after 0.1, approximate), and
  embeddings (not planned). r2 owns the order.
- *Extensibility and fallbacks:* section 5. No competitor falls back silently across a
  budget; they refuse or they run out of memory.
- *Graphalytics as a goal beside 0.1:* vendors use Graphalytics as marketing (ArcadeDB,
  NeuG); no audited Graphalytics results exist (Q1). Beside 0.1 stays right. Our full
  suite needs CDLP and LCC, which are not built.
- *What would still be missing if the plan were finished:* from the systems side,
  incremental views over updates (ArcadeDB, DuckGQL), embeddings, a query language in the
  product, and a published Graphalytics table.

## 8. Takeaways that would change a decision

| # | Takeaway | Primary source | Read status | Proposed change | Second reader |
|---|---|---|---|---|---|
| T1 | LadybugDB and Icebug accept only uint64 Arrow CSR | arrow_rel_table.cpp:158-172; GraphR.hpp | checked in code | m6-03: uint64 export option, budgeted; m9-03: count the copy | pending |
| T2 | LadybugDB's algorithm extension depends on Icebug + Arrow 26 and did not run in four places before 0.23.0 | eng_ladybug.py:52-54; ArcadeDB multivendor doc line 136; Bugscope README; graph-bench README; extensions algo CMakeLists.txt; ci-workflow.yml:386-412 | checked in code and READMEs; graph-bench results files not read | m7-06 re-run pins the version and records whether it loads | pending |
| T3 | Bugscope's analytics run on a 10,000-edge prefix | bugscope backend.rs:91, 533-580 | checked in code | r4/r10: label local views as local | pending |
| T4 | ArcadeDB's "Leiden" is Louvain plus a connectivity split | AlgoLeiden.java | checked in code | do not list ArcadeDB as a Leiden competitor | pending |
| T5 | No product-class competitor offers smooth partial residency; research systems size a resident set from the budget but not by a cost model (r1-ooc § 2.2) | sections 2 and 5 | survey of 17 systems in code, absence claim | r1/r11: open ground | pending |
| T12 | Deterministic parallel Leiden is no longer ours alone (clust-libreville-rs, in RAM); MAGE's Leiden is seeded from `random_device` | r3 card (code); leiden.cpp l. 65, 268 | r3 checked in code; MAGE checked in code (two files) | README/DESIGN claims: "identical across budgets and tiers, out of core" instead of "deterministic Leiden" | pending (r3) |

## 9. Open doubts and the frontier

- Icebug and NeuG numbers on our hardware are not measured (E-r6-1, E-r6-5).
- Cards marked [S] rest on subagent reading; NetworKit's seeding and PLP race, NeuG's
  PageRank and the Neo4j concurrency cap were re-checked by me.
- The citation graph is triaged (queue.md); it added no card.
- The query side (section 10) rests on one subagent pass plus my full reads of
  Chakraborty 2025, Farhan 2019 and Ligra+, and partial reads of QbS and GPC. One claim
  was corrected (the buffer-manager cost). The rest stays [S] where marked.

## 10. The query side: point queries, views, the query-language bridge

Plan issues: m7-01 to m7-11 and m9-03; ADRs 0004, 0010 and 0021. Shortest-path
algorithms stay with r2. Sources: the cards named in each line; [S] unless marked.

**Who answers graph queries on one machine, and how.**
- LadybugDB 0.23: CSR per node group behind a buffer pool; recursive joins as frontier
  iterations per source; a single-thread bidirectional single-pair search capped at
  2^16 edges, then a parallel fallback; an O(n) visibility walk per recursive query
  without an input mask (card `ladybugdb-2026-querypath`). Kùzu's design reads every
  adjacency list through a 4 KB-page buffer manager (card `feng-2023-kuzu`, § 2). Its
  cost against Ligra's direct lists on LiveJournal path lengths is 1.4× at 1 thread and
  2.1× at 32 threads from one source, 1.2× from 64 sources; on Spotify and Graph500-28
  Ligra was not faster at 1 thread (card `chakraborty-2025-recursive`, Table 3, full
  read; corrected from "about 2×"). DuckDB's in-memory IFE, CSR build excluded, was 2-4×
  faster than Kùzu.
- DuckPGQ: an int64 CSR built per query (16 B per entry with edge ids); unbounded
  shortest paths allocate 512 parent slots per node per call (shortest_path.cpp:80-85,
  checked), about 39.7 GB on lj [E]; ANY SHORTEST ties not stable across runs (card
  `duckpgq-2026`).
- ArcadeDB: fused multi-hop operators over the CSR that materialize only returned
  variables; has_edge by binary search; CCH for weighted paths, refused for social graphs
  (card `arcadedb-2026-gavquery`).
- Grafeo: ten required `GraphStore` methods; an allocation per neighbour call unless the
  adapter overrides it; a per-search budget of at most 256 MiB (card `grafeo-2026`).
- Neo4j: 128 B node blocks (Enterprise); Memgraph: objects of about 150-250 B and a
  per-query memory limit that aborts (cards `neo4j-2026-storage`, `memgraph-2026-storage`).
- None serves queries from compressed adjacency beyond RAM under a budget.

**Point queries on compressed adjacency (ADR 0004's open trigger, m7-08).**
- Our lists are Stream VByte with SIMD decoding (docs/spec/eg-adjacency.md § 2, checked).
  One neighbour access locates the list through up to four Elias-Fano selects (byte
  offsets of v and v + 1, entry offsets of v and v + 1), with a select sample every 64th
  one (crates/everygraph-format/src/adjacency/ef.rs:5-12, checked). Bulk decoding is near
  memcpy (card `lemire-2018-streamvbyte`); for short lists the fixed cost per call
  dominates. The likely cause of the exploratory 2.1-2.5× neighbour gap is locating the
  list, not decoding it. This is an inference; it is not measured.
- By the literature's standard the gap is small: random list access costs 10-20× raw for
  Zuckerli and WebGraph (card `versari-2020-zuckerli`, Table 9). Denser coders buy bits
  with large latency (cards `dubuisson-2026-cpc`, `fontana-2024-webgraphrs`).
- Whole-graph kernels hide decoding when bandwidth-bound (card `shun-2015-ligraplus`,
  Table 2), which matches our 3-hop at 1.0-1.2×.

**Views and filters (m7-04).** graph-tool's masks visit every entry and report unfiltered
counts (card `graph-tool-2026`); LadybugDB's semi-masks are Roaring bitmaps; Roaring
decodes fastest among posting-list codecs (card `pibiri-2021-invidx`); Kaskade chooses
views by a knapsack under a space budget with sizes from degree percentiles (card
`trindade-2020-kaskade`). No source found measures a node mask that skips whole lists.

**Standards (m9-03).** GQL defines ANY SHORTEST, ANY, ANY k and SHORTEST k as
nondeterministic; ALL SHORTEST and SHORTEST k GROUP as deterministic (card
`deutsch-2022-gpml`, Fig. 8). Neo4j's Cypher covers the read-only GQL core. PostgreSQL
19.0 shipped without GRAPH_TABLE; its beta rewrite timed out on cyclic LSQB queries
(card `eremeev-2026-pg19`). The formal core of the standard (GPC) has only restrictors;
its `shortest` returns all shortest matches and every query has a finite answer; the ANY
selectors are outside it (card `francis-2023-gpc`, partial). Cyclic patterns need WCO
joins or factorization: Kùzu has both (card `feng-2023-kuzu`), DuckDB has the hash table
for them and chooses WCOJ at run time in a research build (card
`gross-2025-factorization`), DuckPGQ 2023 had neither (card `tenwolde-2023-duckpgq`).

**Distance indexes (m7-07).** In RAM on Friendster: Highway Labelling 1.1 ms per distance
query with 20 landmarks and 2.5-5.2 GB (card `farhan-2019-highway`); Query-by-Sketch
12 ms for all shortest paths with 1.22 GB (card `wang-2021-qbs`); full PLL does not
finish at that scale (card `akiba-2013-pll`); ArcadeDB refuses CCH on social graphs.
None was measured out of core. The full read of Highway Labelling adds two facts: its
labelling is deterministic and independent of landmark order (Lemma 3.11), so a
parallel build fits D14; and uncovered queries run a bounded bidirectional BFS on the
graph minus the landmarks (Algorithm 2), so out of core each such query reads adjacency
blocks. QbS returns the all-shortest-paths subgraph, the GQL ALL SHORTEST answer.
Late papers f (owner downloads, both read in full): Hayashi et al. 2016 answer Friendster
distance queries in 0.82 ms in RAM with a 9.8 GB index (one-thread build 3,067 s; card
`hayashi-2016-dynamicdistance`): the same landmark-plus-search shape as HL, with a larger
index. Li et al. 2020 prove that 2-hop labels need about n × treewidth and index only an
MDE core plus tree labels; on a 0.94 B-edge web graph that is still 29 GB at bandwidth 100
(card `li-2020-coretree`). So m7-07's "PLL on the k-core" arm is mis-specified (the core
is an MDE core, not a k-core) and does not fit 16 GiB at billion-edge scale. Our lab
bidirectional BFS already has Hayashi's level-synchronous, smaller-side expansion.

**Takeaways for the query side.**

| # | Takeaway | Primary source | Proposed change | Cheapest test | Second reader |
|---|---|---|---|---|---|
| T6 | Test a decoded-offset tier before a raw hot tier: expand the two EF sequences into plain arrays (12-16 B per node: about 49 MB on orkut, about 1.05 GB on Friendster [E]), budgeted. Ligra+ already pays plain offsets and degrees beside compressed lists (full read) | eg-adjacency.md § 2; ef.rs:5-12 (checked); shun-2015-ligraplus § 3 | m7-08 / ADR 0004 test: three arms (EF, plain offsets, raw) | `pq_bench` neighbours on orkut, 1 and 16 threads, interleaved A/B | pending |
| T7 | Read both ends of a list with one select plus a scan to the next one bit | ef.rs | m7-08 | an EF `get_pair` microbench | pending |
| T8 | m7-06's DuckPGQ re-run must test the bounded functions; unbounded paths will run out of memory by construction | shortest_path.cpp:80-85 (checked) | m7-06 scope line | the re-run itself | pending |
| T9 | m9-03 spike B: override `degree` and `neighbors`, synthesize EdgeIds; the bridge must not build objects per hop | grafeo traits.rs:228-230, 638-655; ArcadeDB GAVFusedChainOperator.java:53-80 | m9-03 scope | count allocations per 2-hop | pending |
| T10 | m7-07: start from 20-landmark labelling (HL or QbS); drop CH/CCH and full PLL for social graphs. **Late papers f:** also drop the k-core PLL arm (li-2020-coretree: 29 GB at d = 100 on UK05; the core is an MDE core); Hayashi's bit-parallel trees only if 20 plain landmarks prune too little (hayashi-2016-dynamicdistance, full). HL's labels are order-invariant, so a parallel build meets D14 | farhan-2019 Tables 2-3, Lemma 3.11 (full read); wang-2021 Table 2 (partial); ArcadeDB GlobalConfiguration.java:3838-3848 | m7-07 design | 20 BFS on orkut; Friendster queries under a cgroup, blocks touched against bidirectional BFS | pending |
| T11 | A GQL subset under D14 offers ALL SHORTEST and ANY SHORTEST only with our tie rule | deutsch-2022 Fig. 8 (partial: § 5.1-5.2); francis-2023-gpc (partial: § 1-3, Theorem 10) | m9-03 "what the language does not promise" | – | pending |

Read status of T6-T11: T6, T7 and T8 rest on our code and DuckPGQ's code, checked; the
literature in T6 is context (Ligra+ full; Zuckerli, Stream VByte and Pibiri-Venturini
partial). T9 rests on code read by a subagent [S]. T10 rests on HL (full) and QbS
(partial, Table 2 by a subagent). T11 rests on two partial reads; the claim is narrow
(which selectors are deterministic) and both sources agree on it.

New query-side takeaway from this round:

| # | Takeaway | Primary source | Read status | Proposed change | Cheapest test | Second reader |
|---|---|---|---|---|---|---|
| T13 | Batch path queries must size their lane state from the budget: 64-lane MS-BFS needs 88 B per node for lengths and 536 B per node for paths, up front; Kùzu ran out of 512 GB on Graph500-28 with 128 sources | chakraborty-2025 § 4.2, § 5.6 | full | #49, #91: lanes per batch = f(budget); refuse or split | budget arithmetic on Friendster (65.6 M nodes: 5.8 GB lengths, 35 GB paths per 64 lanes [E]) | pending |

## 11. What this round changed (2026-11-30, continuation)

- **Corrected.** The buffer-manager cost in Kùzu is 1.2-2.1× against Ligra on
  LiveJournal, depending on sources and threads, not "about 2×"; on two of four graphs
  Ligra was not faster at one thread (section 10).
- **Narrowed.** "Deterministic parallel Leiden" is not unique to Everygraph
  (clust-libreville-rs, T12). The differentiator is identity across budgets and tiers,
  out of core, in one workflow.
- **Confirmed.** T6 has a precedent (Ligra+ keeps offsets and degrees uncompressed); T10
  gains a D14 argument (HL is order-invariant); T11 gains a formal source (GPC).
- **Added.** T13 (lane memory from the budget); the run-time sketch pattern for
  emphasis 1 (DuckDB); matrix rows for FalkorDB, MAGE, clust-libreville-rs, GraphAlg,
  rustworkx and petgraph. GraphAlg shows algorithms run as relational plans are not a
  kernel competitor at class S (degraaf-2026-graphalg, full read).
- **Unchanged.** T1-T5, T7-T9 and the experiment list in section 6.
