# r6-systems: synthesis (checkpoint 2)

Status: **not covered yet**. This checkpoint covers the seeded systems in depth (code
read at a recorded commit) and starts the landscape for the whole-product scope. The
query-engine scope that the coordinator added on 2026-11-30 (point queries, views, the
query-language bridge, GQL and SQL/PGQ; plan issues m7-01 to m7-11 and m9-03) has a first
pass in section 10. The open frontier is in [queue.md](queue.md).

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
somewhere (section 3).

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

Legend: Y = available; P = planned in our plan; – = absent; (a) approximate only.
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

Not in the matrix yet (queue): DuckPGQ on DuckDB 2.0, Grafeo, Memgraph MAGE, FalkorDB,
rustworkx, petgraph, onager, AvantGraph, and the visual tools (r4 owns their techniques:
Gephi, Gephi Lite, Graphia, Cytoscape, Cosmograph, cosmos.gl, MSAGL.js).

## 3. The workflow, stage by stage: the Ladybug ecosystem against ours

| Stage | Ladybug ecosystem | Everygraph | Who is ahead |
|---|---|---|---|
| Storage | LadybugDB native (CSR node groups, bit-packed, buffer pool at 80% of RAM); or icebug-disk Parquet; or icebug-memory Arrow | `.eg`: compressed adjacency and columns, mmap, budgeted reads | Ladybug on mutability and transactions; us on bytes per edge and budgeted access |
| Import | COPY with spill; icebug-format converters (pyarrow, DuckDB, DataFusion) | ingest under a budget (text, Parquet planned) | level in kind; not measured head to head |
| Query | Cypher, factorized joins, recursive joins | traversal API, point queries; GQL by bridge later | Ladybug |
| Analysis | GDS_* rows over a u64 CSR copy (`PROJECT_GRAPH`) in RAM, or slow native kernels | kernels on the store, in RAM or semi-external, deterministic | us on scale and determinism; Ladybug on catalog breadth through Icebug |
| Communities | Icebug Louvain and Leiden (non-deterministic; may disconnect) | deterministic Leiden, out-of-core in the lab | us, if #60 lands |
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
  by a cost model): not found in any competitor. It is open ground, not a known
  technique to copy. r1 and r11 own the design.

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

| # | Takeaway | Primary source | Proposed change | Second reader |
|---|---|---|---|---|
| T1 | LadybugDB and Icebug accept only uint64 Arrow CSR | arrow_rel_table.cpp:158-172; GraphR.hpp | m6-03: uint64 export option, budgeted; m9-03: count the copy | pending |
| T2 | LadybugDB's algorithm extension depends on Icebug + Arrow 26 and did not run in four places before 0.23.0 | eng_ladybug.py:52-54; ArcadeDB multivendor doc line 136; Bugscope README; graph-bench README; extensions algo CMakeLists.txt; ci-workflow.yml:386-412 | m7-06 re-run pins the version and records whether it loads | pending |
| T3 | Bugscope's analytics run on a 10,000-edge prefix | bugscope backend.rs:91, 533-580 | r4/r10: label local views as local | pending |
| T4 | ArcadeDB's "Leiden" is Louvain plus a connectivity split | AlgoLeiden.java | do not list ArcadeDB as a Leiden competitor | pending |
| T5 | No competitor offers smooth partial residency | sections 2 and 5 | r1/r11: open ground | pending |

## 9. Open doubts and the frontier

- Icebug and NeuG numbers on our hardware are not measured (E-r6-1, E-r6-5).
- Cards marked [S] rest on subagent reading; NetworKit's seeding and PLP race, NeuG's
  PageRank and the Neo4j concurrency cap were re-checked by me.
- The citation graph (citegraph/) was still running at this checkpoint; its candidates
  are not triaged.
- The query side (section 10) rests on one subagent pass; two of its claims were
  re-checked by me, the rest are marked [S].

## 10. The query side: point queries, views, the query-language bridge

Plan issues: m7-01 to m7-11 and m9-03; ADRs 0004, 0010 and 0021. Shortest-path
algorithms stay with r2. Sources: the cards named in each line; [S] unless marked.

**Who answers graph queries on one machine, and how.**
- LadybugDB 0.23: CSR per node group behind a buffer pool; recursive joins as frontier
  iterations per source; a single-thread bidirectional single-pair search capped at
  2^16 edges, then a parallel fallback; an O(n) visibility walk per recursive query
  without an input mask (card `ladybugdb-2026-querypath`). In Kùzu, the buffer manager
  on the read path cost about 2× against Ligra's direct lists on LiveJournal paths
  (card `chakraborty-2025-recursive`, Table 3a, § 5.2).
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
(card `eremeev-2026-pg19`).

**Distance indexes (m7-07).** In RAM on Friendster: Highway Labelling 1.1 ms per distance
query with 20 landmarks and 2.5-5.2 GB (card `farhan-2019-highway`); Query-by-Sketch
12 ms for all shortest paths with 1.22 GB (card `wang-2021-qbs`); full PLL does not
finish at that scale (card `akiba-2013-pll`); ArcadeDB refuses CCH on social graphs.
None was measured out of core.

**Takeaways for the query side.**

| # | Takeaway | Primary source | Proposed change | Cheapest test | Second reader |
|---|---|---|---|---|---|
| T6 | Test a decoded-offset tier before a raw hot tier: expand the two EF sequences into plain arrays (12-16 B per node: about 49 MB on orkut, about 1.05 GB on Friendster [E]), budgeted | eg-adjacency.md § 2; ef.rs:5-12 (checked) | m7-08 / ADR 0004 test: three arms (EF, plain offsets, raw) | `pq_bench` neighbours on orkut, 1 and 16 threads, interleaved A/B | pending |
| T7 | Read both ends of a list with one select plus a scan to the next one bit | ef.rs | m7-08 | an EF `get_pair` microbench | pending |
| T8 | m7-06's DuckPGQ re-run must test the bounded functions; unbounded paths will run out of memory by construction | shortest_path.cpp:80-85 (checked) | m7-06 scope line | the re-run itself | pending |
| T9 | m9-03 spike B: override `degree` and `neighbors`, synthesize EdgeIds; the bridge must not build objects per hop | grafeo traits.rs:228-230, 638-655; ArcadeDB GAVFusedChainOperator.java:53-80 | m9-03 scope | count allocations per 2-hop | pending |
| T10 | m7-07: start from 20-landmark labelling (HL or QbS); drop CH/CCH and full PLL for social graphs | farhan-2019 Tables 2-3; wang-2021 Table 2; ArcadeDB GlobalConfiguration.java:3838-3848 | m7-07 design | 20 BFS on orkut; Friendster queries under a cgroup, blocks touched against bidirectional BFS | pending |
| T11 | A GQL subset under D14 offers ALL SHORTEST and ANY SHORTEST only with our tie rule | deutsch-2022 Fig. 8 | m9-03 "what the language does not promise" | – | pending |
