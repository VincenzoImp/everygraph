# r6-systems: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## akiba-2013-pll

```yaml
title: "Fast Exact Shortest-Path Distance Queries on Large Networks by Pruned Landmark Labeling"
authors: Takuya Akiba, Yoichi Iwata, Yuichi Yoshida
year: 2013
venue: SIGMOD 2013
arxiv: 1304.4661
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1304.4661.pdf sha256:11aa6c43bec94cbcd41395fd3c69adc8caef8187d06b66e859f523f0d828bfe7
record: arXiv:1304.4661
read: partial
read_parts: [Tables 3-4]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** Xeon X5670, 48 GB. Hollywood (1.1 M nodes, 114 M edges): build 15,164 s, index 12 GB, 15.6 µs per query, 2,098 + 64 labels per node. Full PLL does not finish on orkut and larger in farhan-2019 Table 2.

**Takeaways.** Supports m7-07's "PLL only on a core or a quotient graph".

**Safe claims and do-not-claim.** Safe: cite Tables 3-4 with the machine.

**Citation leads.** core-periphery labelling (Li et al. 2020, missing).

**Decision proposed.** reject full PLL for large social graphs.

## arcadedb-2026-gavquery

```yaml
title: "ArcadeDB Cypher operators over a Graph Analytical View, and its CCH"
authors: Luca Garulli and contributors
year: 2026
venue: software
code: https://github.com/ArcadeData/arcadedb @ 72362d4ac622fdb336a0fad5ffafb81d069bb3a5 (Apache-2.0)
record: none
read: code
read_parts: [subagent: query/opencypher/executor/operators/GAVFusedChainOperator.java:53-150, GAVVarLengthExpand.java:27-37, GAVExpandInto.java:46-60, traversal/GAVDistinctEndpointTraverser.java:38-52, executor/steps/GAVOneHopScanStep.java:47-63, ShortestPathStep.java:61-77, function/sql/graph/SQLFunctionShortestPath.java:97-98 and 203-214, graph/olap/ShortestPathFinder.java:44-58, ContractionHierarchy.java:47-74, CCHOrdering.java:25-45, GlobalConfiguration.java:3838-3848]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**How it works.** A fused chain replaces k ExpandAll operators with one walk over int ids in the CSR; only variables used downstream become Vertex objects; rows in rounds of 16,384; below 8,192 sources it runs on the calling thread; a pushed-down filter is split per depth (GAVFusedChainOperator.java:53-80). ExpandInto is a binary search on the sorted CSR slice (GAVExpandInto.java:46-60). Distinct-endpoint variable-length expansion is a depth-bounded BFS with a bitmap, its state reused across sources. Unweighted shortestPath stays a bidirectional BFS over RID hash sets even with a CSR (SQLFunctionShortestPath.java:97-98). Weighted point-to-point: CCH if ready for the snapshot, else bidirectional Dijkstra (ShortestPathFinder.java:44-58). CCH (nested dissection with inertial-flow-like cuts) is refused above 16 supergraph arcs per edge; the configuration text names social graphs and supernodes as the cases that need far more (GlobalConfiguration.java:3838-3848).

**Takeaways.** (1) A query bridge must not build objects per hop: materialize only the variables returned (m9-03). (2) has_edge as a binary search on a sorted list (m7-01). (3) A vendor that built CCH disables it for social graphs: drop CH/CCH from m7-07 for social graphs.

**Safe claims and do-not-claim.** Safe: "ArcadeDB refuses a CCH above 16 supergraph arcs per edge and names social graphs as unsuitable (GlobalConfiguration.java)". Do not claim latency numbers: none published.

**Citation leads.** Dibbelt, Strasser, Wagner, CCH (JEA 2016).

**Decision proposed.** adopt takeaways 1-3 as inputs to m9-03, m7-01, m7-07.

## arcadedb-2026

```yaml
title: ArcadeDB graph OLAP engine (Graph Analytical Views) and its algorithm procedures
authors: Luca Garulli and the ArcadeDB contributors
year: 2026
venue: software
code: https://github.com/ArcadeData/arcadedb @ 72362d4ac622fdb336a0fad5ffafb81d069bb3a5 (2026-11-30, Apache-2.0)
fulltext: https://docs.arcadedb.com/arcadedb/how-to/data-modeling/graph-olap (fetched 2026-11-30)
read: code
read_parts: [engine/src/main/java/com/arcadedb/graph/olap/ (file list and sizes; GraphAlgorithms.java:60-160, 374-510, 585-700, 1679-1812; CSRAdjacencyIndex.java class doc and fields; CSRBuilder.java:55-110, 935-1120 (RCM); GraphAnalyticalViewCSRPersistence.java:18-120; DeltaOverlay.java:18-140; GraphAnalyticalView.java class doc), query/opencypher/procedures/algo/ (file list; AlgoLeiden.java full; AlgoPageRank.java:120-190; AbstractAlgoProcedure.java:429-680), CypherProcedureRegistry.java:337, GlobalConfiguration.java:1358-1364 and 3762-3840, the graph-olap docs page]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: []
cited_by: [arcadedb-graphalytics-2026, kim-2026-arcadedb]
```

**Problem and contract.** ArcadeDB is a Java multi-model database (documents, property
graph, vectors) with ACID transactions. A Graph Analytical View (GAV) is a named,
read-optimized copy of selected vertex types, edge types and properties, kept beside the
transactional data. Kernels and the Cypher planner use it when it is READY and covers the
types a statement needs. Precision is f64 for ranks. The resource model is the JVM heap:
everything is in RAM.

**How it works.**
- *Layout.* One CSR per edge type, forward and backward, as `int[]` offsets and `int[]`
  neighbours (CSRAdjacencyIndex.java fields). That is 4 B per entry per direction, so
  8 B per edge with both directions. A per-bucket `NodeIdMapping` maps RIDs to dense ids
  (about 8 B per vertex, docs). Property columns are typed flat arrays with a null bitmap
  and dictionary-encoded strings. Neighbours are sorted by dense id, and the dense ids are
  renumbered once at build time by BFS/Reverse Cuthill-McKee for locality
  (CSRBuilder.java:935-1050). Limit: `int[]`, so 2.1 billion entries per direction per
  type (CSRAdjacencyIndex.java class doc).
- *Build.* Two scans of the records: count degrees and columns, then fill by prefix sums
  (CSRBuilder.java:55-70). Since 26.11.1 the build peak is about the CSR size plus one
  forward slice (docs). The build evicts the pages it read from the page cache
  (`gavBuildReleasesPages`, CSRBuilder.java:173-176).
- *Persistence and reuse.* At a clean close, a READY view with no pending overlay writes
  its CSR to one file with a plain header. The header holds a freshness certificate: the
  last committed transaction id sampled before the scan, plus the exact type and property
  filter (GraphAnalyticalViewCSRPersistence.java:18-60, FORMAT_VERSION 6). On open, the
  view is READY at once and the file is read lazily on first use. Any commit since the
  certificate, to any type, forces a full asynchronous rebuild. A parse or checksum
  failure is treated as a missing file.
- *Incremental update.* Modes OFF (a commit marks the view STALE), SYNCHRONOUS and
  ASYNCHRONOUS. The last two merge each commit's delta into an immutable `DeltaOverlay`
  (added and deleted vertices and edges with multiplicity counts, property overrides),
  published by a volatile swap (DeltaOverlay.java:18-140). Past a threshold (default
  10,000 edges) a background compaction rebuilds the whole CSR. Readers pin one snapshot
  per statement. Algorithms with pending overlay changes fall back to a single-threaded
  record path (AlgoPageRank.java:124-157).
- *Kernels* (GraphAlgorithms.java):
  - PageRank: pull, f64, `contrib = rank × invDeg` precomputed, sequential dangling sum,
    tolerance as max change (374-510). Each node's sum is sequential and the dangling sum
    is serial, so the result does not depend on the thread count.
  - WCC: Afforest-style. Two sampling rounds, then the dominant root from 1,024
    deterministic samples, then the rest; hooks the larger root under the smaller, so the
    label is the minimum dense id (585-700). Deterministic labels.
  - CDLP: synchronous, sort-based mode, smallest label wins ties (1679-1812), the
    Graphalytics semantics. Deterministic.
  - BFS: direction-optimizing push/pull with α = 8, enter at n/8, exit at n/512 (93-100).
  - LCC by sorted merge; SSSP by Dijkstra with a binary heap; CCH shortest paths for road
    graphs.
- *Procedures.* About 70 `algo.*` procedures, one class each under
  `query/opencypher/procedures/algo/`, registered by `CypherProcedureRegistry`
  (CypherProcedureRegistry.java:337). Most of them build `int[][]` adjacency (one Java
  array per node) from the view or the records (AbstractAlgoProcedure.java:1312-1321).
  `algo.leiden` is Louvain local moving plus a split of each community into connected
  components. It has no Leiden refinement and no aggregation loop (AlgoLeiden.java,
  whole file).

**Memory use (owner's emphasis 1).** Three holders share the heap: the page cache
(`maxPageRAM`, a quarter of the heap by default), the GAVs, and each algorithm call's
working set. The working set has a budget (`MemoryBudget`, AbstractAlgoProcedure.java:
545-680). It starts at a fixed floor. The first reservation that needs more raises it to
half of (free heap after the last collection + page read cache). When the working set
grows past the free heap, the call takes pages back from the cache in steps of at least a
quarter of the cache. A reservation that does not fit refuses the call before anything
is allocated. The docs call it "a heuristic for a budget check, not a guarantee" (line
429). This is a working arbitration between a cache and working memory. It is adaptive,
but on estimates of JVM object sizes, not on exact accounting.

**Code structure (owner's emphasis 2).** `graph/olap` owns the view: builder,
persistence, overlay, snapshot pinning, kernels. Kernels live in one 2,082-line class.
Procedures are one class per algorithm over a 2,418-line base class that holds shared
helpers (adjacency building, degeneracy order, triangle counting, the memory budget).
Adding an algorithm means one class plus one registry line. The view code is large:
6,093 lines in `GraphAnalyticalView.java` and 19,536 lines in the package. Issue numbers
in comments pass #12,000 (for example #12507 in the persistence file), and many comments
narrate fixed bugs. This is the cost of an incremental, transactional view.

**Results, with their conditions.** Vendor numbers only:
- Docs: on 500K vertices and about 8M edges, OLTP against GAV: PageRank 20 iterations
  124,563 ms against 316 ms. Machine not stated on the docs page; the benchmark page
  names a MacBook Pro M5 Pro, 48 GB.
- GAV size 134.6 MB against about 1.2 GB for the OLTP form (docs).
- The Graphalytics numbers are in card `arcadedb-graphalytics-2026`. No run on a graph
  above 64M edges was found.

**Limits.** In-heap only: no out-of-core and no memory map of the CSR. `int[]` caps a type
at 2.1 billion entries per direction. Persistence is invalidated by any commit anywhere.
`algo.leiden` is not Leiden. Many procedures still use `int[][]` (a Java array header per
node).

**Takeaways for Everygraph.**
1. *A freshness certificate for derived views* (`.eg` views, `.egmap`, any derived
   representation): store the source identity and the exact derivation parameters in the
   header and reuse only when both match. Helps when derived files outlive a session.
   Cost: small. Licence: idea only. Alternative: content hash of the source (slower,
   exact). Test: derive, touch the source, reopen; the derived file must be refused.
2. *Cache-reclaim arbitration* (r1-ooc memory arbitration): one budget that counts the
   block cache as reclaimable and takes it back in large steps when a working set needs
   it. It helps when the cache is warm but a kernel needs room. Cost: medium; it must stay
   exact under our accounting. Test: a PageRank followed by Leiden under one budget,
   measuring cache bytes given back and the bytes re-read.
3. *Deterministic WCC and CDLP by construction* (min-root hooking, smallest-label ties):
   the same rules we use. This confirms that cheap determinism is common for these
   kernels. It is not a differentiator for us.
4. *Locality renumbering at view build* (RCM): we already reorder in `compact --order`;
   no new action.
5. Do not copy: one class per algorithm over a large base class with `int[][]`
   adjacency; a delta overlay before a measured need (r9-dynamic owns that question).

**Safe claims and do-not-claim.** Safe: "ArcadeDB keeps graph views in the JVM heap as int[] CSR, 8 B per edge with both directions (CSRAdjacencyIndex.java)"; "its PageRank, WCC and CDLP kernels give thread-count-independent results by construction (GraphAlgorithms.java)". Do not claim: that ArcadeDB has Leiden (AlgoLeiden.java is Louvain plus a connectivity split); that it runs beyond RAM; any speed at a scale above 64M edges.

**Citation leads.** ArcadeDB issue #11011 (minimum RAM) and #6583 (CSR persistence); the CCH papers it implements (Dibbelt, Strasser, Wagner, JEA 2016); RCM ordering (Cuthill-McKee 1969) as used for graph locality.

**Decision proposed.** monitor. ArcadeDB competes on Graphalytics speed for graphs that
fit in the heap. It does not compete beyond RAM. Take takeaway 1 as an `.egmap`/view
requirement and give takeaway 2 to r1-ooc as evidence.

## arcadedb-graphalytics-2026

```yaml
title: LDBC Graphalytics platform driver for ArcadeDB, and its multi-vendor benchmarks
authors: ArcadeData
year: 2026
venue: software and vendor benchmark pages
code: https://github.com/ArcadeData/ldbc_graphalytics_platforms_arcadedb @ 1ecc081fa55141709af9ce4b72b78e9c8afafe8c (2026-11-21, Apache-2.0)
fulltext: https://arcadedb.com/benchmarks (fetched 2026-11-30)
read: code
read_parts: [README.md (full), docs/benchmark-graphalytics-official.md (full), docs/benchmark-graphalytics-multivendor.md (vendor table, measurement rules, notes at lines 83-160), arcadedb.com/benchmarks page]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: [arcadedb-2026]
cited_by: []
```

**Problem and contract.** Three modes:
1. The official LDBC Graphalytics harness, ArcadeDB only, one load per algorithm,
   outputs validated.
2. A multi-vendor comparison: load once, run six algorithms, warm median of 3, outputs
   exported and validated in an untimed step.
3. LSQB pattern queries.

The headline time is the "engine-reported compute time" of each system. The definitions
differ per engine (README; multivendor doc line 127).

**How it works.** The driver uses ArcadeDB embedded with a GAV (card `arcadedb-2026`).
Every engine computes on the undirected graph, as the reference does. Kùzu and LadybugDB
add a reversed edge table. Docker systems run under 32-36 GB of Docker Desktop memory.
An unattended weekly run (`weekend.py`) isolates each vendor in a process group with time
limits.

**Results, with their conditions.** Apple M5 Pro, 48 GB, Temurin 25 with compact object
headers, 12 GB heap for every JVM system. Warm median of 3; not idle-checked as far as the
pages say. Seconds:

| Graph | System | PR | WCC | BFS | LCC | SSSP | CDLP | Peak GiB |
|---|---|---|---|---|---|---|---|---|
| datagen-7_5-fb (633K V, 34M E) | ArcadeDB embedded | 0.085 | 0.003 | 0.020 | 2.05 | 0.75 | 0.96 | 5.6 |
| same | Kùzu 0.11.3 | 0.85 | 0.181 | 0.043 | n/a | n/a | n/a | 0.8 |
| same | LadybugDB 0.21.2 | n/a | n/a | 7.45 | n/a | n/a | n/a | 0.9 |
| same | Neo4j GDS | 6.84 | 0.021 | 0.45 (wall) | 15.4 | n/a | n/a | 13.3 |
| graph500-22 (2.4M V, 64M E) | ArcadeDB embedded | 0.268 | 0.013 | 0.076 | 46.9 | – | 1.78 | 1.6 (live heap) |
| same | LadybugDB | n/a | n/a | 16.6 | n/a | – | n/a | 1.7 |

- LadybugDB ran only BFS, because "the downloaded `algo` extension (0.21.0) for macOS
  arm64 fails to load (`Library not loaded: @rpath/libnetworkit.dylib`)"
  (multivendor doc line 136). This is the same failure as our lab F2 run on Linux.
- WCC 0.003 s on 34M edges is about 11 billion edges per second. That is only plausible
  because the Afforest sampling skips the giant component (GraphAlgorithms.java:610-635).
  It is not an edge rate.
- The largest graph is 64M edges. Nothing at Friendster scale.

**Limits.** One laptop; a vendor's own harness; "engine-reported" times are not like for
like across engines (the authors say so); Docker memory pressure on some systems; no idle
check. ArcadeDB is tuned on these two graphs.

**Takeaways for Everygraph.**
1. *A per-vendor process group with time and no-output limits, and validation in an
   untimed step after a timed summary call.* Our harness already isolates runs. The
   untimed full-output validation is the rule we lack for reference tools (sota-review
   defect 9). Where: m3-12 / m8-03. Test: one reference row with a wrong output must
   become `invalid`.
2. *LadybugDB has no working PageRank or WCC in two independent harnesses* (ours on Linux
   0.22.3, ArcadeDB's on macOS 0.21.x). Before 0.23.0, any claim that "Ladybug runs
   algorithms" had no evidence.
3. *Graphalytics graph500-22 and datagen-7_5-fb are cheap shared points.* We can run them
   and compare with ArcadeDB's table by ratio only, never in absolute terms (different
   hardware).

**Safe claims and do-not-claim.** Safe: "in ArcadeDB's harness, LadybugDB ran only BFS because its algo extension failed to load (multivendor doc line 136)". Do not claim: any cross-system ratio from this harness as a fact about the engines (vendor harness, "engine-reported" times differ per engine, a laptop).

**Citation leads.** LDBC Graphalytics spec (arXiv 2011.15028); the GraphBLAS Graphalytics platform (ldbc_graphalytics_platforms_graphblas); AvantGraph/GraphAlg (arXiv 2601.06705).

**Decision proposed.** experiment. Add datagen-7_5-fb and graph500-22 to the experiment
step's small set (see synthesis § 6), validated against the LDBC references that m1-20
already reads.

## bugscope-2026

```yaml
title: Bugscope, a native graph visualizer for LadybugDB
authors: LadybugDB contributors
year: 2026
venue: software
code: https://github.com/LadybugDB/bugscope @ d4267b3d151160460469cd67cf59f0cc5cacbce4 (2026-10-29; no licence file and no SPDX licence on GitHub)
read: code
read_parts: [README.md (full), src/backend.rs:1-40, 85-95, 533-700, 1982-2010, src/cli.rs:14-66, src/ui.rs:240-360 and 530-565]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: [ladybugdb-2026, icebug-2026]
cited_by: []
```

**Problem and contract.** A desktop viewer (Rust, GPUI) that opens a LadybugDB file,
draws a live force-directed node-link view, and shows a treemap and a sunburst of Leiden
communities sized by PageRank, an insights pane, a Cypher shell and breadcrumbs for
drill-down.

**How it works, and the edge cap.**
- `EDGE_SCAN_LIMIT = 10_000` edges (backend.rs:91); `--limit <N>` overrides it
  (cli.rs:14-66). Search scans the first 50,000 nodes; a neighbourhood shows 120
  neighbours (backend.rs:92-94).
- `collect_edges_csr` asks LadybugDB for the **whole** CSR of each rel table as Arrow
  (`MATCH (a)-[r:REL]->(b) RETURN a.rowid, r.rowid, b.rowid`), then keeps the first
  `limit` entries in source-id order and stops (backend.rs:533-580). The full scan and
  CSR are paid; the sample is a prefix of low source ids, not a random or structural
  sample.
- *Global vs local.* The treemap and insights run Icebug PageRank and Leiden in-process
  on "whatever is displayed": the 10,000-edge prefix, a Cypher result, or a neighbourhood
  (README "Graph analytics"; backend.rs:1987-1998). These are local results on a biased
  sample, shown without a label that says so. Global results exist only through
  `CALL PROJECT_GRAPH` and `GDS_*` in the shell, which the views do not use by default.
- Layout: a force simulation at 30 Hz on the sample (README).

**Memory and structure.** No budget. Backend, layout model, treemap geometry and UI are
separate files (README "Project structure"). Arrow is pinned to 55 for lbug and 56 for
Icebug through an alias: three native libraries must agree (README).

**Results.** None published.

**Limits.** 10,000 edges by default; prefix sampling; local analytics presented like
global ones; no licence file (so no reuse of code is possible).

**Takeaways for Everygraph.**
1. *The honest-map argument has a live counter-example:* a viewer that computes
   communities and PageRank on a prefix of 10,000 edges and draws them as the graph's
   structure. Our map computes globally and must say so; when we show a local view, the
   view must be labelled "local" and say what it was cut from (r4-maps and r10-users).
2. *The workflow is the same as ours* (store → query → analyse → communities → view)
   but every stage between the store and the view caps or copies. Comparison in the
   synthesis § 4.
3. Treemap and sunburst of communities as alternatives to the map: r4-maps already lists
   treemaps; Bugscope is one more reference.

**Safe claims and do-not-claim.** Safe: "Bugscope loads 10,000 edges by default, as a prefix in source-id order, and runs PageRank and Leiden on that sample (backend.rs:91, 533-580)". Do not claim: anything about its rendering speed (none published).

**Citation leads.** bugscope-tauri (the web predecessor); disktree (its treemap source); GPUI.

**Decision proposed.** monitor. It is a competitor in the workflow, not in scale.

## chakraborty-2025-recursive

```yaml
title: Robust Recursive Query Parallelism in Graph Database Management Systems
authors: Anurag Chakraborty, Semih Salihoğlu
year: 2025
venue: PVLDB 18(11), 2025
doi: 10.14778/3749646.3749706
arxiv: 2508.19379
fulltext: https://arxiv.org/abs/2508.19379
record: arXiv:2508.19379
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2508.19379.pdf sha256:48f9a92e931006ca98f6008778b36f91c938da70a0a6b04342ed06ef97252d71
read: full
read_parts: [§1-7, Listings 1-4, Tables 1-6, Figs. 9-14 (full read by me, 2026-11-30; the first pass was a subagent's)]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: [ladybugdb-2026]
```

Iterative frontier extensions (IFE) in Kùzu, parallelized by morsel dispatching
policies: source morsels, frontier morsels, and a hybrid (nTkS) that runs several IFEs at
once when one frontier gets sparse; 11.5-15.5× against 5.2× for frontier-only on LDBC.
This is the framework under LadybugDB's native kernels and its batch path queries.
Relevant to our batch-of-pairs API (#91) and MS-BFS (#49).

Read by a subagent: 2× Xeon E5-2670 (16 cores, 32 threads), 512 GB, warm, mean of 3. Single
source to all destinations on LiveJournal (4.85 M nodes, 69 M edges), Table 3a, ms at 1 /
8 / 32 threads: Kùzu-nTkS 1975 / 440 / 296; Ligra 1411 / 190 / 140; DuckDB with the IFE
pipeline only 518 / 123 / 71. The authors found DuckPGQ's MS-BFS "very slow and also not
parallel" and replaced it (§ 4.3); DuckPGQ's per-query CSR build dominates its
end-to-end time (§ 5.2); Ligra beats Kùzu mainly because it reads lists directly, not
through a buffer manager (§ 5.2).

**Safe claims and do-not-claim.** Safe: "Kùzu's hybrid morsel policy keeps threads busy
when one frontier is sparse (abstract)". Corrected after the full read: "on LiveJournal path lengths from one source, Ligra (in RAM, direct lists) was 1.4× faster than Kùzu at 1 thread and 2.1× at 32 threads; from 64 sources only 1.2× at 32 threads; on Spotify and Graph500-28 Ligra was not faster at 1 thread (Table 3); the authors attribute the gap to the buffer manager (§ 5.2)". The "about 2×" figure holds only for one source at 32 threads. The in-memory DuckDB IFE pipeline (CSR build excluded) was 2-4× faster than Kùzu across Table 3.

**Citation leads.** MS-BFS (Then et al. VLDB 2015); Kùzu CIDR 2023.

**Decision proposed.** monitor.

**Full read, 2026-11-30 (additions).**
- Memory of multi-source morsels (§ 4.2, § 5.6): 64 lanes cost 24 B per node for the
  frontiers and visited sets, plus 1 B per lane for lengths (88 B per node) or 8 B per lane
  for parents (536 B per node), allocated up front. With paths, 128 sources on
  Graph500-28 (121 M nodes) ran out of 512 GB. The authors advise choosing MS-BFS by the
  return type and the number of sources. Where for us: #49 and #91 must size lanes from the
  budget, and refuse or split batches, not allocate per lane blindly. Cost: none now.
- The choice of k (concurrent sources) depends on average degree: for degree 100, 250 and
  500 on random graphs, performance falls beyond k = 16, 8 and 4 (Fig. 13), through lost
  L3 locality of the visited arrays (Tables 5-6).
- The Graph/edgeCompute interface was "very helpful" for adding recursive algorithms to a
  DBMS (footnote 2): evidence for the IFE-style kernel interface in r11's registry.
- Settings: warm buffer manager (first run dropped), mean of 3, 8% mean deviation;
  Neo4j's queries were changed to 1,024 destinations, so its numbers are not comparable.

## clustlibreville-2026-systems

```yaml
title: clust-libreville-rs as a competitor (pointer to the r3 card)
authors: Ben Carrillo
year: 2026
venue: software (crates.io 0.1.1)
doi: 10.5281/zenodo.23516379
code: https://github.com/btraven00/clust-libreville-rs @ f78346f9961398538e82b01178ed01a0f6b212fd (MIT per the r3 card; the GitHub API reports the licence as "Other")
record: GitHub API (pushed 2026-11-28); r3 card `clustlibreville-2026`
read: secondary
read_parts: [r3-communities card clustlibreville-2026 (code read by r3); GitHub API metadata]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

**Problem and contract.** A Rust Leiden that claims the same labels for the same graph,
options and seed at any thread count, and across x86_64 and aarch64 (r3 card, quoting
docs/design.md). In RAM, no budget, kNN graphs of 10^4-10^6 vertices.

**Takeaways for Everygraph.** It narrows our novelty claim in the competitor table:
"deterministic parallel Leiden" is no longer ours alone. What stays ours, until measured
otherwise: the same labels across memory budgets and storage tiers, out of core, at 10^9
edges, inside a whole workflow. The matrix in synthesis.md now lists it. A same-machine
A/B (lj and orkut, 1 and 16 threads, label identity and time) belongs to the experiments
step; r3 owns it.

**Safe claims and do-not-claim.** Safe: "an MIT Rust crate claims thread- and
architecture-independent Leiden labels (clust-libreville-rs 0.1.1)". Do not say "no other
deterministic parallel Leiden exists".

**Decision proposed.** monitor as a competitor.

## cologni-2026-differential

```yaml
title: "Fast, Parallel, and Scalable Differential Graph Compression"
authors: Cologni, Sebastiano Vigna
year: 2026
venue: WAW 2026, LNCS 16630:97-111
doi: 10.1007/978-3-032-27193-8_7
record: Crossref 10.1007/978-3-032-27193-8_7 (not fetched)
read: abstract
read_parts: [talk abstract (Fields Institute page)]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

Claims (abstract only): up to 15% better ratios than BV and random access "up to 54% faster than Zuckerli". No open copy found (arXiv by title and author, 2026-11-30). In missing.md.

**Safe claims and do-not-claim.** Do not claim either number until read.

**Citation leads.** its references.

**Decision proposed.** monitor; read when obtained.

## degraaf-2026-graphalg

```yaml
title: Algorithm Support for Graph Databases, Done Right
authors: Daan de Graaf, Robert Brijder, Soham Chakraborty, George Fletcher, Bram van de Wall, Nikolay Yakovets
year: 2026
venue: arXiv preprint
arxiv: 2601.06705
doi: 10.48550/arxiv.2601.06705
fulltext: https://arxiv.org/abs/2601.06705
local: /home/tux/graphlab/papers/r6-systems/round3/graphalg-2601.06705.pdf sha256:bdc8f0eb196fdf87e59e8cd05f4978a26b6d13be82a66720ff09c0688b90dd83
code: https://github.com/wildarch/graphalg (not cloned)
record: OpenAlex W7123777695
read: full
read_parts: [§1-7, Table 1, Table 2, Figs. 1-12]
retrieved: 2026-11-30
area: r6-systems
cites: [neo4j-gds-2026]
cited_by: []
```

**Problem and contract.** Graph query languages cannot express PageRank; libraries are
closed sets, Pregel APIs are slow, recursive CTEs are hard (Table 1, §2.1). GraphAlg is a
linear-algebra DSL (formal base: MATLANG) with bounded loops and no recursion, so every
program terminates; it compiles to an extended relational algebra inside the AvantGraph
query engine (§3-4).

**How it works.** A matrix is a relation (row, column, value); sparsity analysis keeps it
sparse; loop-invariant code motion hoists preprocessing; in-place aggregation updates one
result hash table across iterations instead of building a new table per iteration (§5).
Query-side filters (for example "no duplicate edges") are passed into the algorithm and
optimized with it (§6, Figs. 11-12).

**Results, with their conditions.** Laptop i7-11800H, 8 cores/16 threads, 32 GB, NVMe;
processing time only (load excluded); Graphalytics driver; datasets up to class S
(Table 2). PageRank on graph500-22: AvantGraph 15.37 s, DuckDB 1.4 22.53 s, Neo4j
Pregel 18.71 s. WCC on datagen-7_9-fb: 3.96 / 11.61 / 33.85 s. BFS: DuckDB ahead on the
datagen-7_7 and 7_8 graphs (3.35 against 14.84 s). CDLP: AvantGraph slowest (229 s on
datagen-7_9-fb, DuckDB 48.8 s): its hash aggregation is slow. Neo4j's Pregel ran out of
memory on 13 M-vertex graphs. LCC omitted. PostgreSQL "consistently and significantly
slower" (numbers not shown).

**Limits.** Class S only; one laptop; Neo4j measured through its Pregel API, not its GDS
library; DuckDB SQL written by the authors; no memory figures; no determinism statement.

**Takeaways for Everygraph.**
- An order-of-magnitude reference [E]: algorithms run as relational plans take about 15 s
  for 20+ PageRank iterations on graph500-22 (about 64 M edges) on 8 cores. Our PageRank on
  orkut (117 M undirected edges, 16 threads) took 0.504 s [R]. Different machines and
  graphs, so not a comparison; it says the query-engine route is not a kernel competitor.
  Where: r6 matrix, README positioning.
- The "pass the filter into the algorithm" idea (Figs. 11-12) is what our views and masks
  (m7-04) give a kernel without a query optimizer: a mask applied during the pass. No
  change.

**Safe claims and do-not-claim.** Safe: "on Graphalytics class S, GraphAlg/AvantGraph beat
DuckDB and Neo4j Pregel on PR, SSSP and WCC, and lost on CDLP (de Graaf et al. 2026,
Table 2)". Do not compare its seconds with ours as a speedup: different hardware and graphs.

**Citation leads.** MATLANG (Brijder et al.); AvantGraph (Leeuwen et al.); the Umbra
Graphalytics platform (github ldbc_graphalytics_platforms_umbra).

**Decision proposed.** monitor.

## deutsch-2022-gpml

```yaml
title: "Graph Pattern Matching in GQL and SQL/PGQ"
authors: Alin Deutsch, Nadime Francis, Alastair Green, Keith Hare, Bei Li, Leonid Libkin, and others
year: 2022
venue: SIGMOD 2022
arxiv: 2112.06217
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2112.06217.pdf sha256:7858f7f6ed28f63f872f3b9b0aa59921553b2d99d9048269ac3b3cefab8055f2
record: arXiv:2112.06217
read: partial
read_parts: [§ 5.1-5.2, Figs. 7-8]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Facts.** Every unbounded quantifier must sit under a restrictor (TRAIL, ACYCLIC, SIMPLE; applied during matching) or a selector (applied after). Fig. 8: ANY SHORTEST, ANY, ANY k and SHORTEST k are nondeterministic by definition; ALL SHORTEST and SHORTEST k GROUP are deterministic.

**Takeaways.** A read-only subset that keeps D14 needs: node and edge patterns with label and property filters, bounded quantifiers, WALK or TRAIL, ALL SHORTEST, and ANY SHORTEST only with a documented tie rule (m7-02's). Inference for m9-03.

**Safe claims and do-not-claim.** Safe: "GQL defines ANY SHORTEST as nondeterministic (Fig. 8)".

**Citation leads.** Francis et al., GPC (PODS 2023, arXiv 2210.16580); the LDBC GQL digest.

**Decision proposed.** adopt as the frame for m9-03's "what the language does not promise".

## dubuisson-2026-cpc

```yaml
title: "Copy, Predict, Code the Rest: Lossless Graph Compression with Decoder-Side Neighbor Prediction"
authors: Dubuisson
year: 2026
venue: arXiv preprint
arxiv: 2605.21510
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2605.21510.pdf sha256:0f841f6f9211b8a9c97177cc0841731ea19b4112f7c3e0fdfefbec66bcb65804
record: arXiv:2605.21510
read: partial
read_parts: [Table 11, § Query latency]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** WebGraph-Java 3.6.12 (w7/m3) random successor list on an EPYC 9655, one thread: 0.38-1.81 µs (Mouse3 7.0 µs), small SNAP and LAW graphs. The new coder: 0.8-107 ms per cold list for 7-56% smaller files, about 8,900× slower; it relies on a decoded-chunk cache.

**Takeaways.** Do not chase bits per edge for query workloads (ADR 0004).

**Safe claims and do-not-claim.** Safe: cite Table 11 with the machine. Do not claim the new coder as a format candidate.

**Citation leads.** its decoded-chunk cache.

**Decision proposed.** reject as a format; monitor.

## duckpgq-2026

```yaml
title: "DuckPGQ extension on the DuckDB 2.0 line"
authors: Daniël ten Wolde and contributors
year: 2026
venue: software
code: https://github.com/cwida/duckpgq-extension @ a0f9bf366f9c6122af2db426c03e319b7c43a05b (MIT)
record: none
read: code
read_parts: [subagent: README, docs/SQLPGQ_CONFORMANCE.md, docs/FACTORIZED_JOINS.md, compressed_sparse_row.hpp:20-50, shortest_path.cpp:76-100 and 262-310, iterativelength_bidirectional.cpp:60-90, match.cpp:777-786 and 1003; checked by me: shortest_path.cpp:80-85 and duckpgq_utils.hpp:12]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Problem and contract.** SQL/PGQ (`GRAPH_TABLE`) for DuckDB; "a research project and a work in progress" (README). The parser is now a DuckDB GrammarExtension.

**How it works.** A CSR is built per query from tables, int64 (`atomic<int64_t>* v`, `vector<int64_t> e`, edge ids): 16 B per entry with edge ids (compressed_sparse_row.hpp:25-45). Path finding is MS-BFS with 512 lanes. Unbounded ANY SHORTEST calls `shortestpath()` (match.cpp:786), which allocates, per call, `parents_v` and `parents_e` as v_size × 512 × 8 B each, plus three bitsets of 512 bits per node (shortest_path.cpp:80-85, checked; LANE_LIMIT 512 at duckpgq_utils.hpp:12, checked): about 8 KiB per node, about 39.7 GB on lj (4.85 M nodes) [E]. The bounded form uses O(n) arrays with a memory check (shortest_path.cpp:272-297). ANY SHORTEST ties: "whichever path the BFS reaches first; not stable across runs" (conformance doc). TRAIL, SIMPLE, ACYCLIC, ALL SHORTEST and SHORTEST k parse but are not implemented; label disjunction (mandatory) is missing. A factorized-join rewrite turns count(*) over n:m joins into sums of degree products (Groß, ten Wolde, Boncz, CIDR 2025).

**Results.** Our lab F2: out of memory above 6 GB on lj shortest path (1.3.2). The allocation above explains it (inference from code, not run).

**Takeaways.** m7-06's re-run must expect the same failure for unbounded paths and must test the bounded functions; record the DuckDB pin and the extension commit.

**Safe claims and do-not-claim.** Safe: "DuckPGQ's unbounded shortest path allocates 512 parent slots per node per call (shortest_path.cpp:84-85)". Do not claim it is the measured cause of our lab's OOM: inferred.

**Citation leads.** Groß, ten Wolde, Boncz, CIDR 2025 (factorized joins); DuckPGQ CIDR 2023.

**Decision proposed.** experiment (m7-06 re-run, with bounded and unbounded forms).

## eremeev-2026-pg19

```yaml
title: "PostgreSQL 19 Matched Graph Patterns without a Graph Engine"
authors: Eremeev, Khramkov, Teplov (T-Technologies)
year: 2026
venue: LDBC (Graph Data Council) blog, 2026-09-22
fulltext: https://ldbcouncil.org/post/postgres-19-graph-pattern-matching/
record: none
read: secondary
read_parts: [subagent: fetched summary of ldbcouncil.org/post/postgres-19-graph-pattern-matching/; postgresql.org/docs/release/19.0/ (no GRAPH_TABLE)]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Facts.** LSQB, 9 queries, PG19 betas 1-3, default settings, 10-minute timeout: GRAPH_TABLE rewritten into relational subqueries; the cyclic queries Q3, Q6, Q9 timed out in all 18 configurations; hand-written joins 1.25-2.90× faster except Q1; no quantifiers. PostgreSQL 19.0 (2026-11-19) release notes have no GRAPH_TABLE.

**Takeaways.** A PGQ front end over a relational planner without WCO or factorized joins fails on cyclic patterns: a reason the m9-03 bridge should target an engine with WCO joins.

**Safe claims and do-not-claim.** Safe: "PostgreSQL 19.0's release notes do not mention GRAPH_TABLE". Do not claim the revert details: blogs only.

**Citation leads.** LSQB.

**Decision proposed.** monitor.

## falkordb-2026

```yaml
title: FalkorDB (graph database on GraphBLAS; algorithm procedures)
authors: FalkorDB Ltd.
year: 2026
venue: software
code: https://github.com/FalkorDB/FalkorDB @ da6fc1691eb5a4ffd5085a6cc708286a6aa942ca (2026-11-30) (SSPL-1.0 or AGPL-3.0-only)
local: /home/tux/graphlab/scratch/competitors/falkordb (shallow clone)
record: GitHub API (repos/FalkorDB/FalkorDB: pushed 2026-11-30, about 10.6k stars, language Rust)
read: code
read_parts: [README.md, LICENSE, graph/src/runtime/functions/algo_procedures.rs l. 1-60, 759-860, 1300-1385, 2180-2195]
retrieved: 2026-11-30
area: r6-systems
cites: [szarnyas-2021-lagraph]
cited_by: []
```

**Problem and contract.** An in-memory property-graph database (a Redis/Valkey module,
now with a Rust runtime) with OpenCypher. Graph algorithms are Cypher procedures backed by
LAGraph and SuiteSparse:GraphBLAS (algo_procedures.rs l. 1-50).

**How it works.** Each call builds a boolean GraphBLAS adjacency matrix from the stored
tensors, compacts node ids to 0..n-1 when a label filter applies, caches the transpose
and out-degrees, calls LAGraph, and maps ids back (l. 1-35, 800-845). Catalog: PageRank,
WCC, betweenness, BFS, CDLP (`maxIterations`), minimum spanning forest, Dijkstra paths in
Rust, harmonic centrality, max flow (l. 759-772). PageRank is called with damping 0.85,
tolerance 1e-4 and at most 100 iterations, hard-coded (l. 846-855). Path searches poll a
query deadline and a memory cap every 1,024 steps and abort (l. 2186-2190).

**Results.** No published analytics benchmark read.

**Limits.** No Louvain or Leiden; an adjacency copy per call; in RAM only; licence
SSPL/AGPL; determinism across threads not stated (GraphBLAS float reductions are not
deterministic, see `szarnyas-2021-lagraph`).

**Takeaways for Everygraph.** A second database (after LadybugDB) that bolts a library
onto a query engine and copies the graph into the library's format per call. The pattern
we avoid. Catalog row only. The memory cap that aborts a query is the same "refuse" style
as Memgraph. No change.

**Safe claims and do-not-claim.** Safe: "FalkorDB's algorithm procedures call LAGraph on
an adjacency matrix built per call (algo_procedures.rs)". Do not claim speed: not measured.

**Citation leads.** LAGraph `LAGr_PageRank`, `LAGraph_cdlp`.

**Decision proposed.** monitor (landscape row).

## farhan-2019-highway

```yaml
title: "A Highly Scalable Labelling Approach for Exact Distance Queries in Complex Networks"
authors: Muhammad Farhan, Qing Wang, Yu Lin, Brendan McKay
year: 2019
venue: EDBT 2019
arxiv: 1812.02363
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1812.02363.pdf sha256:dcbe9228b3794035be2307a6d933258d8833d86733743cf21bea19b801396bcb
record: arXiv:1812.02363
read: full
read_parts: [§1-8, Algorithms 1-2, Lemmas 3.7-5.1, Tables 1-3, Figs. 6-9 (full read by me, 2026-11-30)]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** 64× Opteron 6376, 512 GB; queries on one thread in RAM; 20 top-degree landmarks; distance only. Friendster (66 M, 1.8 B): build 135 s with 64 threads (2,229 s on one), index 2.5 GB (8-bit) or 5.2 GB, mean label 19 entries; query 1.091 ms against 534.6 ms for bidirectional BFS; FD 1.435 ms and 11.8 GB; PLL did not finish. Twitter 1.424 ms vs 426.9; orkut 0.224 vs 21.1.

**Takeaways.** The k-landmark design at k = 20 is measured on Friendster (m7-07). Labels are deterministic for a fixed landmark set.

**Safe claims and do-not-claim.** Safe: "Highway labelling answered Friendster distance queries in about 1.1 ms in RAM (Table 3)". Do not claim out-of-core behaviour: not measured.

**Citation leads.** Hayashi et al. CIKM 2016 (missing); Li et al. SIGMOD 2020 (missing).

**Decision proposed.** experiment (m7-07): HL or QbS under a cgroup.

**Full read, 2026-11-30 (additions).**
- The labelling is deterministic and order-invariant for a fixed landmark set (Lemma 3.11),
  and minimal among highway-cover labellings (Theorem 3.12). That makes the parallel build
  (one BFS per landmark per thread) produce the same index at any thread count: it fits D14
  without extra work, unlike PLL, whose size and content depend on the landmark order
  (Example 3.10).
- A query first takes an upper bound from the labels, then runs a bidirectional BFS on the
  graph with the landmarks removed, bounded by that value (Algorithm 2). Every query that a
  landmark does not cover still reads adjacency lists. Out of core, the cost per query is
  therefore the blocks of that bounded search; the paper measures only RAM. The cheapest
  test in T10 (blocks touched against plain bidirectional BFS) is the right one.
- Pair coverage falls on Friendster with more landmarks, and query time rises beyond 20
  landmarks there (Figs. 7, 9): 20 is a measured default for social graphs, 40 for some web
  graphs.
- Landmarks are the top-degree vertices; distances fit in 8 bits.

## feng-2023-kuzu

```yaml
title: "KÙZU Graph Database Management System"
authors: Xiyang Feng, Guodong Jin, Ziyi Chen, Chang Liu, Semih Salihoğlu
year: 2023
venue: CIDR 2023
fulltext: https://www.cidrdb.org/cidr2023/papers/p48-jin.pdf
local: /home/tux/graphlab/papers/r6-systems/round3/kuzu-cidr23.pdf sha256:01dc584f203c4a183431beab17d956ee5fcefabd2b834f0b90e505a4d0c1a1b6
record: CIDR 2023 proceedings PDF (CC BY 4.0); not found in OpenAlex by title on 2026-11-30
read: full
read_parts: [§1-6, Tables 1-3, Figs. 1-6]
retrieved: 2026-11-30
area: r6-systems
cites: [gupta-2021-columnar]
cited_by: [chakraborty-2025-recursive, gross-2025-factorization]
```

**Problem and contract.** The design paper of Kùzu, the system that LadybugDB forked. A
single-node, disk-based, transactional, read-optimized property-graph DBMS with Cypher,
embedded as a library (§2). The paper centres on the query processor: m-n joins must stay
factorized, and scans must stay sequential and skip blocks that do not join (§1).

**How it works.**
- Storage (§2): columnar node properties; edges double-indexed in CSR adjacency indices
  with edge properties in "parallel" CSRs; a hash index on the primary key; a buffer
  manager with 4 KB pages and GClock eviction. One writer, many readers, WAL.
- Factorized vectors (§3.1): intermediate tuples are groups of vectors, each flat (one
  tuple) or unflat (many); the tuples are the Cartesian product of the groups.
- S-Join (§3.3): a hash join that sends a semijoin filter from the build side to the
  probe scan. ASP-Join (§3.4): three pipelines, accumulate the factorized probe side,
  build a semijoin filter from it, build the hash table scanning only the filtered
  nodes, then probe. Multiway ASP-Join (§3.5): the worst-case-optimal join for cycles,
  with the adjacency lists scanned sequentially, hashed by the bound variable, and
  intersected.
- Optimizer (§3.6): dynamic programming on the number of factorized tuples; selectivity
  by "magic constants" except primary keys. Morsel-driven parallelism.

**Results, with their conditions.** 2× E5-2670 (16 cores), 256 GB, 8 threads, 64 GB
buffer managers, best of 3; DuckDB 0.4.0 and Umbra; Neo4j community "not competitive"
and dropped (§4). LDBC SNB SF100 IS queries: Kùzu 1-17 ms, DuckDB up to 5,496 ms
(a bad join order), Umbra up to 189 ms (Table 1). Acyclic microbenchmarks: Kùzu ahead
at low selectivity by more than 10×, behind Umbra and DuckDB at 10-100% selectivity but
within 3.3× (§4.2, Table 2). Cyclic queries on web-BerkStan and LiveJournal: Kùzu
faster than its INLJ variant at all selectivities; Umbra faster at 100% on some
(Table 3).

**Limits.** A vision paper with microbenchmarks; numbers on a 2023 prototype; magic
selectivity constants; no graph-analytics kernels; a buffer manager on every adjacency
read. Kùzu itself was archived in 2025; LadybugDB continues the code.

**Takeaways for Everygraph.**
- It explains the cost seen in `chakraborty-2025-recursive`: every adjacency read goes
  through a page cache. It is the design that our mmap store avoids.
- Factorization and worst-case-optimal joins are what a query engine needs for
  cyclic graph patterns. We do not build a query language (ADR 0021); the m9-03 bridge
  should target an engine that has them (LadybugDB has, DuckDB since 2025 partly; see
  `gross-2025-factorization`). No change.

**Safe claims and do-not-claim.** Safe: "Kùzu reads adjacency through a 4 KB-page buffer
manager with GClock (Feng et al. CIDR 2023, §2)". Do not claim its 2023 numbers for
LadybugDB 0.23.

**Citation leads.** GraphflowDB papers; Gupta, Mhedhbi, Salihoğlu (columnar storage, VLDB 2021,
carded as `gupta-2021-columnar`); Mhedhbi and Salihoğlu (WCO joins).

**Decision proposed.** monitor.

## fontana-2024-webgraphrs

```yaml
title: "WebGraph: The Next Generation (Is in Rust)"
authors: Tommaso Fontana, Sebastiano Vigna, Stefano Zacchiroli
year: 2024
venue: WWW 2024 Companion
doi: 10.1145/3589335.3651581
fulltext: https://hal.science/hal-04494627
local: /home/tux/graphlab/papers/r6-systems/query-sota/hal-04494627.pdf sha256:6ae43093772d9c27b43c82c9b8abed24fe919e6c9739b499268ad4d1079a8bcd
record: Crossref 10.1145/3589335.3651581 (not fetched); open copy hal-04494627
read: full
read_parts: [whole paper (4 pages), Table 2]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** Random access, 10 M random nodes, best of 3, ns per arc, Java → Rust (Table 2): enwiki-2023 (degree 24.9) 61 → 31; eu-2015 (85.7) 24 → 17; swh-2023 104 → 47. i7-12700KF (first two), Xeon Gold 6342 (swh). BV read a word at a time; monomorphic decoder; Elias-Fano offsets. About 0.77 µs per list on enwiki [E].

**Takeaways.** BV is not a faster point-query format than ours: #118 measured 87-217 ns per random list on our format (other graphs; not comparable directly).

**Safe claims and do-not-claim.** Safe: "webgraph-rs reads random successor lists at 17-47 ns per arc (Table 2)". Do not compare its per-list time with ours as a ratio: different graphs and machines.

**Citation leads.** Cologni-Vigna WAW 2026 (missing).

**Decision proposed.** monitor (ADR 0004 context).

## francis-2023-gpc

```yaml
title: "GPC: A Pattern Calculus for Property Graphs"
authors: Nadime Francis, Amélie Gheerbrant, Paolo Guagliardo, Leonid Libkin, Victor Marsault, Wim Martens, Filip Murlak, Liat Peterfreund, Alexandra Rogova, Domagoj Vrgoč
year: 2023
venue: PODS 2023
doi: 10.1145/3584372.3588662
arxiv: 2210.16580
fulltext: https://arxiv.org/abs/2210.16580v2
local: /home/tux/graphlab/papers/r6-systems/round3/gpc-2210.16580.pdf sha256:064a44a07f5874600c1ce6ab9c720b328879d05d2a0060957eaaf97ea34ee931
record: OpenAlex W4308014576
read: partial
read_parts: [§1-3 (syntax, typing, semantics of restrictors), Theorem 10 and its proof sketch, § "Looking ahead"]
retrieved: 2026-11-30
area: r6-systems
cites: [deutsch-2022-gpml]
cited_by: []
```

**Problem and contract.** A small calculus for the pattern-matching core shared by GQL and
SQL/PGQ, with a formal semantics under set semantics.

**How it works.** Patterns: node and edge patterns, concatenation, union, conditions,
bounded and unbounded repetition. Every query pattern must carry a restrictor: `simple`,
`trail`, `shortest`, `shortest simple` or `shortest trail` (Fig. 1). `shortest` keeps,
for each pair of endpoints, all matches of minimal length. Theorem 10: every query has a
finite answer. The ANY selectors of the standard (ANY, ANY k, ANY SHORTEST) are not in the
calculus. Aggregation over paths with arithmetic makes data complexity undecidable
(Prop. 14), so GQL allows aggregates only in outputs.

**Results.** Theory: finiteness, typing, and enumeration in exponential space (polynomial
for a fixed query).

**Limits.** Set semantics, while the standard uses bags; nulls and selectors left out. Read
partially: the complexity proofs were not checked.

**Takeaways for Everygraph.** It supports T11 from the formal side: the part of the
standard with a well-defined, deterministic answer is the restrictor core, where
`shortest` means all shortest matches. The nondeterministic selectors sit outside it. A
GQL subset under D14 can promise ALL SHORTEST without a tie rule and must state a tie rule
for ANY SHORTEST. Where: m9-03 "what the language does not promise". Cost: none.

**Safe claims and do-not-claim.** Safe: "in GPC, `shortest` returns every shortest match
per endpoint pair, and every query has a finite answer (Francis et al. PODS 2023,
Theorem 10)". Do not claim GPC covers the ANY selectors.

**Citation leads.** Deutsch et al. SIGMOD 2022 (carded); GQL ISO/IEC 39075:2024.

**Decision proposed.** monitor.

## grafeo-2026-graph-bench

```yaml
title: graph-bench, a head-to-head comparison of embedded graph databases (GrafeoDB)
authors: GrafeoDB contributors
year: 2026
venue: software and results page
code: https://github.com/GrafeoDB/graph-bench (not cloned; commit not recorded)
fulltext: https://github.com/GrafeoDB/graph-bench (README, fetched 2026-11-30)
record: none (software)
read: abstract
read_parts: [README via a fetch tool; results/local/results.json and docs/results.md not read]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

**Problem and contract.** Ten embedded databases (Grafeo 0.6.3, DuckDB 2.0.0 + DuckPGQ,
LadybugDB 0.22.3, NeuG 0.3.1, Oxigraph, TuringDB, ArcadeDB 26.10.2, FalkorDB 0.11,
HelixDB, Neo4j Community 2026.10.1), each in its own process, single-threaded, on the
same synthetic LDBC SNB-shaped data at reduced scale; answers checked before timing.
Algorithms: BFS, WCC, PageRank (CDLP, LCC, SSSP, Louvain, betweenness planned).

**Results, with their conditions.** Medium scale (counts not given); CI column on AWS
aarch64 16 cores, local column on a Ryzen 7 7800X3D under WSL2, never ranked against each
other. LadybugDB 0.22.3: WCC "failed", PageRank "failed"; NeuG PageRank "too slow";
Grafeo BFS 29.0 ms, WCC 92.3 ms, PageRank 83.8 ms.

**Limits.** Maintained by the vendor of one compared system (Grafeo); single-threaded;
small graphs; I did not read the results files.

**Takeaways.** A fourth independent harness where LadybugDB's algorithms did not run
(0.22.3). Its "answers checked before timing" rule is the one m3-26 already applies.

**Safe claims and do-not-claim.** Safe: "in graph-bench, LadybugDB 0.22.3 failed WCC and
PageRank (README table)". Do not claim Grafeo is fastest: its own harness, one thread.

**Citation leads.** docs/results.md; Grafeo's GraphStore trait (m9-03 spike B).

**Decision proposed.** monitor.

## grafeo-2026

```yaml
title: "Grafeo 0.6.3 (GraphStore trait and path search)"
authors: GrafeoDB contributors
year: 2026
venue: software
code: https://github.com/GrafeoDB/grafeo @ 5e12db57272f132896019858829a2241f449afda (Apache-2.0)
record: none
read: code
read_parts: [subagent: crates/grafeo-core/src/graph/traits.rs:200-670, execution/path_budget.rs header, operators/shortest_path.rs header and 696-935, grafeo-engine/src/config.rs:1238-1267, docs/model-and-query/gql/conformance.md:1-80]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**How it works.** The `GraphStore` trait has ten required methods (node, edge, edges, has_backward_adjacency, node_ids, all_labels, all_edge_types, all_property_keys, statistics, committed_epoch; traits.rs:242-1224). `edges(node, dir, types, view)` returns a fresh `Vec<(NodeId, EdgeId)>` because the trait is object-safe (traits.rs:228-230, 493-499); `degree()` and `neighbors()` default to that call (638-655). Shortest path: BFS or bidirectional over FxHashMaps. Each path search has a byte budget of a quarter of the query memory limit, at most 256 MiB, and fails with GRAFEO-S001 past it (config.rs:1238-1267). GQL conformance is self-declared.

**Takeaways (m9-03 spike B).** An `.eg` adapter must override degree and neighbors to avoid an allocation per call, and derive an EdgeId (entry offset plus position). Grafeo's per-search budget maps onto ours.

**Safe claims and do-not-claim.** Safe: "Grafeo's GraphStore has ten required methods (traits.rs)". Do not claim its GQL conformance as verified.

**Citation leads.** graph-bench (card grafeo-2026-graph-bench).

**Decision proposed.** experiment: m9-03 spike B as planned, with the two overrides.

## graph-tool-2026

```yaml
title: graph-tool 4.1dev
authors: Tiago P. Peixoto
year: 2026
venue: software; figshare doi 10.6084/m9.figshare.1164194
code: https://git.skewed.de/count0/graph-tool @ 5ea62e6bce50e1c62b9c1a0bf3f078061c78f472 (2026-11-29, LGPL-3.0-or-later)
record: none fetched
read: code
read_parts: [subagent: src/graph/graph_adjacency.hh:155-228 and 650-676, src/graph/parallel_rng.hh, src/graph_tool/__init__.py:1858-1935 and 4911-4925, subpackage __all__ lists, OpenMP counts, README.md]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent.

**Problem and contract.** A C++/Boost/OpenMP library with Python bindings, strongest in
statistical inference (stochastic block models, nested SBM by minimum description
length) and drawing (sfdp, Cairo). In RAM.

**How it works.** Its own `adj_list`: per vertex an out-count and one vector of (vertex,
edge index) pairs holding out and in edges; about 32 B per edge
(graph_adjacency.hh:156-167). `GraphView` filters by vertex and edge masks over the same
storage, without a copy (graph_filtered.hh). No PyPI wheels (an empty placeholder);
conda-forge, Debian and Docker.

**Determinism.** `seed_rng(0)` at import means random by default (__init__.py:4911-4917);
one RNG stream per OpenMP thread (parallel_rng.hh), so random results depend on the
thread count.

**Filtered views, by a second subagent** (graph_filtered.hh:30-410, graph_filtering.hh:157-167): masks are Boost filter_iterators; an out-edge passes when edge_pred(e) and vertex_pred(target) hold, so every entry of a list is still visited (:35-48); a filtered out_degree counts by iteration (:383-390); num_vertices() and num_edges() return the unfiltered counts on purpose (:300-317); "no overhead when not filtered" comes from dispatch to an unfiltered type (graph_filtering.hh:157).

**Takeaways.** Mask views without a copy: the same idea as our D10 views. graph-tool's masks do not skip whole lists and report unfiltered counts; m7-04's node mask over the Elias-Fano offsets would go beyond it. Nested SBM is
the quality reference for hierarchies (r3); it is costly and stochastic.

**Safe claims and do-not-claim.** Safe: "graph-tool has no PyPI wheels". Do not claim its
SBM speed or scale: not read.

**Citation leads.** Peixoto's SBM papers (r3 owns them).

**Decision proposed.** monitor.

## graphscope-2026

```yaml
title: GraphScope (GRAPE analytical engine, Vineyard, Flex)
authors: Alibaba GraphScope team
year: 2026
venue: software; papers: Fan et al. SIGMOD 2017 (GRAPE), VLDB 2021 (GraphScope), arXiv 2312.12107 (Flex)
code: https://github.com/alibaba/GraphScope @ d8581c18ac92f7cf1f0ffdd2f4a739958cbdcd1c (2026-06-18, VERSION 0.31.0, Apache-2.0)
read: secondary
read_parts: [subagent read: docs/performance_and_benchmark.md (GAE part), flex/Performance.md:130-185, python/graphscope/analytical/app/__init__.py, python/graphscope/framework/graph.py:264-290, analytical_engine/core/fragment/arrow_projected_fragment.h (parts); I read none of it myself]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: []
cited_by: [neug-2026]
```

Read by a subagent only; not checked at the files by me. No decision rests on it.

**Problem and contract.** A distributed in-memory graph platform. Its analytical engine
(GAE) runs GRAPE's PIE model (partial evaluation, incremental evaluation) on edge-cut
fragments over MPI. A standalone mode is the same engine with one worker. GPU version for
small graphs. No out-of-core.

**How it works.** The property graph lives in Vineyard (shared memory, Arrow-based) and is
projected into an `ArrowProjectedFragment`: about 16 B per edge per direction with 64-bit
vertex and edge ids (not confirmed). Optional `compact_edges`: varint plus delta,
"half the memory … at most 10%~20% performance degeneration" (graph.py:286-288),
decoded in fixed batches (arrow_projected_fragment.h:228-320).

**Results.** The "6.04 s PageRank on Friendster" row is from docs/
performance_and_benchmark.md:42 (also flex/Performance.md:167): 4 × Alibaba Cloud
r6.8xlarge, 32 threads each; what is timed, the iteration count and repetitions are not
stated. A cluster of 128 threads; not comparable with one machine.

**Memory and structure.** Vineyard objects shared between engines; apps are classes with
PEval/IncEval. Not read in depth.

**Takeaways for Everygraph.** The vendor's own trade-off for delta-varint neighbour
lists (about 2× memory for 10-20% time) is a prior for r5-storage's codec Pareto, not a
measurement we can reuse. Do not quote the 6.04 s next to single-machine numbers.

**Safe claims and do-not-claim.** Safe: "GraphScope's 6.04 s Friendster PageRank is from a 4-node cluster (docs/performance_and_benchmark.md:42)". Do not claim it next to single-machine numbers.

**Citation leads.** Fan et al. SIGMOD 2017 (GRAPE, 10.1145/3035918.3035942); GraphScope VLDB 2021 (10.14778/3476311.3476369); Flex arXiv 2312.12107.

**Decision proposed.** reject as a competitor for one machine (distributed design);
monitor through NeuG, its single-machine product.

## gross-2025-factorization

```yaml
title: Adaptive Factorization Using Linear-Chained Hash Tables
authors: Paul Groß, Daniël ten Wolde, Peter Boncz
year: 2025
venue: CIDR 2025
fulltext: https://vldb.org/cidrdb/papers/2025/p21-gro.pdf
local: /home/tux/graphlab/papers/r6-systems/round3/factorization-cidr25.pdf sha256:ca3f23154365a844b486ad7da9d1ce5e62db828f10564effb75fb410d327792d
record: OpenAlex W7162909202 (CWI repository record, no DOI)
read: full
read_parts: [§1-5, Figs. 1-9, Table 1]
retrieved: 2026-11-30
area: r6-systems
cites: [feng-2023-kuzu, tenwolde-2023-duckpgq]
cited_by: []
```

**Problem and contract.** Factorized aggregation and worst-case-optimal joins in DuckDB,
used only when they pay, decided at run time without base-table statistics (§1).

**How it works.**
- Linear-Chained hash table (§2, Fig. 1): linear probing between different keys,
  chains only for duplicates of one key; a 15-bit salt and a collision bit in the
  pointer's top 16 bits. Adopted in DuckDB 1.1.0.
- A probe can emit a chain pointer instead of expanding (a d-representation). For
  SUM and COUNT over the probe side, multiply by chain length; partial aggregates are
  cached per chain (Fig. 4).
- Triangle as WCOJ: two lookups return two chain pointers; intersect the lists (Fig. 6).
- Run-time choice (§3): AMS and HLL sketches built from the hashes already computed during
  the hash-join build, plus average chain lengths, feed a heuristic or a small model that
  picks binary join or WCOJ before the probe starts. Sketch overhead 0.35% on average.

**Results, with their conditions.** TPC-H: the new table is faster at every scale factor
with the salt (Fig. 2). Microbenchmark, 500K × 1M rows: factorized aggregation 1.25×,
with caching 17.58× (Fig. 5). Triangle joins on web-BerkStan (685K nodes, 7.6M edges),
40 threads Xeon Gold 5115: DuckDB WCOJ slightly ahead of Kùzu 0.4.2's WCOJ, which needed
hints to pick it; Umbra's binary join fastest overall (Fig. 9). WCOJ speedups range from
0.23× to 14.91× across relations (Fig. 8), so choosing matters.

**Limits.** Only cyclic triangle shapes are adaptive; parts of the WCOJ are not parallel;
the model is trained on their workloads. Whether the factorized operators are in a DuckDB
release is not stated (only the hash table is).

**Takeaways for Everygraph.**
- A cheap sketch built during a pass that runs anyway, used to choose the strategy before
  the next pass: the same shape as the owner's "cost model that chooses the fraction"
  (emphasis 1). For us: degree statistics and list-size histograms gathered at ingest
  could pick residency per list class at run time. Where: r1/r11 planner. Cost: small.
  Test: none here; r11 owns the design.
- For m9-03, DuckDB now has the hash table that factorized plans need, but not yet a
  general factorized planner. No change.

**Safe claims and do-not-claim.** Safe: "DuckDB 1.1.0 adopted a linear-chained join hash
table; factorized aggregation and WCOJ are chosen at run time from build-side sketches
(Groß et al. CIDR 2025)". Do not claim that DuckDB releases ship WCOJ by default.

**Citation leads.** 3D hash join (Birler et al.); "Saving Private Hash Join" (VLDB 2025);
Umbra's lookup and expand split (Birler, Kemper, Neumann).

**Decision proposed.** monitor; pass the sketch-then-choose pattern to r11.

## gupta-2021-columnar

```yaml
title: "Columnar Storage and List-based Processing for Graph Database Management Systems"
authors: Pranjal Gupta, Amine Mhedhbi, Semih Salihoğlu
year: 2021
venue: PVLDB 14(11)
arxiv: 2103.02284
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2103.02284.pdf sha256:75e5e9d316a4a7c5b1150a9291a57dd32382a78c2296bdb543664bae9c0be883
record: arXiv:2103.02284
read: partial
read_parts: [§ 8.1-8.2, Tables 2-3]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Problem and contract.** GraphflowDB (Kùzu's predecessor): columnar storage of adjacency and properties for read-heavy graph queries.

**Results.** 2× E5-2670, one core, JVM. Leading-zero suppression of adjacency ids cuts forward lists 1.81× and backward lists 1.90× (2.96× and 2.74× overall on LDBC100, Table 2a). Edge properties stored in adjacency order make forward 1-hop and 2-hop queries 1.9-4.7× faster; backward plans gain nothing (Table 3; LDBC100, WIKI, FLICKR).

**Takeaways.** Pair columns read by entry offset in list order (already planned in m7-01) have published evidence for forward hops; a backward list gets no locality, so the reverse direction needs its own column order or accepts the cost.

**Safe claims and do-not-claim.** Safe: "properties in adjacency order sped forward 1- and 2-hop queries 1.9-4.7× in GraphflowDB (Table 3)". Do not extend it to backward traversals.

**Citation leads.** Kùzu CIDR 2023.

**Decision proposed.** adopt as evidence for m7-01's pair columns (no change).

## hayashi-2016-dynamicdistance

```yaml
title: Fully Dynamic Shortest-Path Distance Query Acceleration on Massive Networks
authors: Takanori Hayashi, Takuya Akiba, Ken-ichi Kawarabayashi
year: 2016
venue: CIKM 2016, pp. 1533–1542
doi: 10.1145/2983323.2983731
record: Crossref 10.1145/2983323.2983731
local: /home/tux/graphlab/papers/r6-systems/2016-hayashi-dynamicdistance.pdf sha256:4c859b494ce23c0d21e46f6c9da38fc67a9393b2f4a3c3c86138e47caed38a48
read: full
read_parts: [§1–§6, Algorithms 1–5, Tables 1–4, Figs. 1–4; table rows checked with pdftotext -layout]
retrieved: 2026-11-30
area: r6-systems
cites: [akiba-2013-pll]
cited_by: [farhan-2019-highway]
```

**Problem and contract.** Exact point-to-point distance on unweighted billion-edge graphs,
in memory, with edge insertions and deletions. 2-hop labelings (PLL) do not build at this
scale.

**How it works.**
- *Optimized bidirectional BFS* (§4.1, Alg. 1): expand whole levels, always the smaller
  side; stop as soon as the two sides meet, since a level-synchronous search has already
  ruled out shorter paths.
- *Landmarks* (§4.2): K top-degree vertices R with a distance array each (8 bits per
  vertex). Query: upper bound min over r of δr[s] + δr[t], then the bidirectional BFS on
  G \ R, pruned when ds + dt + 1 reaches the bound. High-degree vertices are never scanned.
- *Bit-parallel SPTs* (§4.3, Alg. 2): each landmark also covers up to 64 of its neighbours
  with two 64-bit masks per vertex: 17n bytes for 65 trees (0.27n per tree).
- Index reduction (§4.4): drop the masks on an independent set of vertices and rebuild
  them during a query; about half the size at N = 2.
- Updates (§4.5, Algs. 4–5): partial re-BFS of the affected vertices.

**Results, with their conditions.** One thread, Xeon E5-2670, 512 GB; K = 20, N = 2;
100,000 random pairs; graphs treated as undirected (Tables 2–3).
- Friendster (66 M, 1.8 B): build 3,067 s, index 9.8 GB (graph itself 13 GB), query
  0.821 ms; insertion 0.55 ms, deletion 67 ms.
- Twitter: 1,865 s, 4.2 GB, 0.166 ms; Orkut: 100 s, 740 MB, 0.121 ms; uk2007: 881 s,
  7.571 ms (web graphs have longer distances).
- PLL and HDB did not finish (10 h or 128 GB) above enwiki2013 (Table 2).
- The optimized BFS alone was up to 6× faster than plain bidirectional BFS; with the
  landmarks up to 70× on Twitter (Fig. 2). K beyond 20 helps little (Fig. 3).

**Limits.** In memory only; queries still walk adjacency (G \ R). Unweighted. Effective
mainly on graphs with very high-degree hubs and small diameter (Fig. 4).

**Takeaways for Everygraph** (m7-07).
- Our lab bidirectional BFS (`79446ebc88b2:lab/m1-13-compressed/src/pq.rs`, `bibfs`) is already
  level-synchronous and expands the side with the smaller degree sum, so the "optimized
  BFS" gain is in; it finishes the level before stopping, which is still exact.
- The remaining gain is the landmark bound and the search on G \ R: the same query shape
  as Highway Labelling (farhan-2019-highway). On Friendster in RAM the two are close:
  0.82 ms with a 9.8 GB index (Hayashi, one thread build 51 min) against 1.09 ms with
  2.5–5.2 GB (HL, 64-thread build 135 s). Different machines; not a like-for-like A/B.
- Under a 16 GiB budget HL's smaller index fits beside the working set; Hayashi's 9.8 GB
  barely does. Out of core, both read adjacency blocks for the G \ R search, so the block
  count is what m7-07 must measure.
- Its dynamic updates are the only exact fully dynamic method at this scale: relevant to
  r9-dynamic, not to 0.1.

**Safe claims and do-not-claim.** Safe: "Hayashi et al. answered Friendster distance
queries in 0.82 ms in memory with a 9.8 GB index built in 3,067 s on one thread (Tables
2–3)". Do not compare its times directly with HL's (different machines and thread counts),
and do not claim out-of-core behaviour.

**Citation leads.** Akiba et al. WWW 2014 (dynamic PLL); Delling et al. 2014 (RXL, CRXL).

**Decision proposed.** keep HL as m7-07's first arm (smaller index); add Hayashi's
bit-parallel trees as an option only if 20 plain landmarks prune too little.

## icebug-2026

```yaml
title: Icebug, a NetworKit fork for read-only graphs on Arrow CSR
authors: Ladybug-Memory (Arun Sharma and contributors), on NetworKit
year: 2026
venue: software
code: https://github.com/Ladybug-Memory/icebug @ 3299989df9ec954285dffcfc90483fc2ce58bd0d (2026-11-19, release 13.6, MIT)
read: code
read_parts: [README.md:1-120, docs/ICEBUG_DESIGN.md (headings and §§ 1-5, 371-380), include/networkit/graph/GraphR.hpp:1-140, Graph.hpp:19-40, ReferenceGraph.hpp:1-80, GraphW.hpp:34-80, networkit/cpp/centrality/PageRank.cpp:220-360, include/networkit/community/ParallelLeidenView.hpp (comments), networkit/cpp/community/ParallelLeidenView.cpp (grep of randomness and atomics), io/ readers (grep for mmap and Parquet), CHANGES.md head; GitHub metadata (created 2026-02-01, 63 stars, releases 12.7-13.6)]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: [networkit-2026]
cited_by: [ladybugdb-2026, bugscope-2026]
```

**Problem and contract.** NetworKit's algorithms over an immutable graph held in Arrow
arrays. The README claims "5x more CPU and 5x more memory efficient when using columnar
memory such as Apache Arrow" (README.md:11). I found no benchmark in the repository or in
icebug-format that backs this number.

**What it replaced from NetworKit.**
- NetworKit's single `Graph` (vectors of vectors, card `networkit-2026`) became two
  concrete types: `GraphW`, the old mutable adjacency vectors (GraphW.hpp:34-66), and
  `GraphR`, a read-only CSR made of `std::shared_ptr<arrow::UInt64Array>` indices and
  indptr, out and in, plus optional `DoubleArray` weights (GraphR.hpp:18-45).
- `Graph` is now a non-owning `ReferenceGraph` that holds a `std::variant` of pointers to
  GraphW, GraphR or an `InducedSubgraphView`, resolved statically, not through a vtable
  (ReferenceGraph.hpp; Graph.hpp:33). Algorithms take `const Graph&` unchanged.
- `CoarsenedGraphView` and `ParallelLeidenView` replace the copies made at each Leiden
  coarsening level with a view (ICEBUG_DESIGN.md § 4-5).
- `fromCSR` and `fromIcebugMemGraph` build a GraphR without a copy when the column is
  one `uint64` chunk; other integer types are cast, which allocates (README).

**Its CSR and Arrow/Parquet use.** 8 B per entry (u64), 8 B per node for indptr, and for
a directed graph both out and in arrays: 16 B per edge. Weights add 8 B per entry. GraphR
has no Parquet reader; Parquet ("icebug-disk") is read by LadybugDB or by pyarrow, and
the arrays must then be in memory. The only memory maps in the C++ tree are NetworKit's
text and binary readers (io/MemoryMappedFile.cpp).

**Out of core or not.** Not out of core. An Arrow array from a memory-mapped Arrow IPC
file would work through the page cache, but nothing in the code plans for it.

**Determinism.**
- PageRank (shared with NetworKit): pull with one division per edge (`scoreData[v] * w /
  deg[v]`), an OpenMP reduction for the sink mass, and an L1 or L2 norm pass every
  iteration (PageRank.cpp:259-345). The pull sum per node is sequential. The sink
  reduction's order depends on the thread count, so directed results can differ in the
  low bits across thread counts.
- `ParallelLeidenView`: shuffles with per-thread generators, atomics on volumes and
  moves (ParallelLeidenView.cpp:329-680). Its own header warns that it "might create a
  small fraction of disconnected communities" and can have lower modularity than other
  Leiden implementations and even Louvain (ParallelLeidenView.hpp, constructor doc).
- Seeding is NetworKit's: `seed + omp_get_thread_num()` (networkit Random.cpp:31), so
  random streams depend on the thread count.

**Kernels.** All of NetworKit's: centrality, community, components, distance, embeddings,
generators and so on (card `networkit-2026`). The new work is in the graph layer, views
and Leiden. Releases add SIGMOD'25 exact parallel core decomposition (13.5) and Steiner
k-core (13.6) (LadybugDB gds_registry.cpp:5-15).

**Memory use (owner's emphasis 1).** None managed. Everything is in RAM, sized by the
graph; no budget, no refusal, no estimate.

**Code structure (owner's emphasis 2).** NetworKit's module tree (`centrality/`,
`community/`, …; each algorithm a class with `run()`), plus a graph abstraction that
splits storage (GraphR, GraphW) from algorithms through a static variant handle. This is
the same separation our `Source` trait aims at, done with C++ templates and concepts
(`GraphLike`, GraphR.hpp:95-140).

**Results, with their conditions.** None published. The only notebook in our earlier
download is an 18-node example (sota-2026-11-26/papers/ingest-query/icebug/mem.ipynb).

**Is our lead over NetworKit still true against Icebug?** Our official orkut runs
(`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`, idle, 16 cores, f64,
warm, kernel time, median of 5) give:

| Kernel, 16 threads | Everygraph | NetworKit 11.3 | Ratio |
|---|---|---|---|
| PageRank, 20 iterations | 0.504 s, 1.03 GiB peak | 2.738 s, 6.28 GiB peak | 5.4× |
| WCC | 0.020 s | 0.25 s | 12× |
| k-core | 0.575 s | 0.585 s | 1.0× |
| Leiden | 5.25 s (lab, deterministic) | 5.58 s (ParallelLeiden), 9.14 GiB | 1.06× |

What Icebug changes, by reading the code (not measured):
- *Memory:* GraphR removes the vectors of vectors. For orkut (3.07 M nodes, 234.4 M
  adjacency entries) the CSR is about 1.9 GB (arithmetic: 234.4 M × 8 B + 3.07 M × 8 B),
  against about 0.94 GB for our raw u32 CSR (234.4 M × 4 B + offsets). So the memory lead
  narrows from about 6× at peak to about 2× on the graph, if Icebug's working arrays stay
  as they are. Our compressed default is smaller again.
- *PageRank speed:* the PageRank code is unchanged: a division per edge and a norm pass
  per iteration remain. CSR traversal removes one pointer chase per node. My estimate:
  some of the 5.4× gap closes, most stays. This is an estimate, not a measurement.
- *k-core and Leiden:* we are level today. A memory-lean ParallelLeidenView may reach our
  memory but keeps its non-determinism and the disconnected-community warning.
- *Determinism:* our lead holds by construction: Icebug promises none.

So the lead is probably smaller but still there on PageRank and WCC, and on determinism.
It is untested; the experiment below decides it.

**Takeaways for Everygraph.**
1. *Experiment E-r6-1:* Icebug 13.6 from PyPI on orkut and Friendster through
   `Graph.fromCSR` on our raw u64 export, against our kernels: PageRank 20 iterations
   f64, WCC, k-core, ParallelLeidenView, at 1 and 16 threads, interleaved, under
   `MemoryMax`. Cost in the experiment section of the synthesis.
2. *Static dispatch over storage kinds* (ReferenceGraph): a design reference for r2's
   "one contract, several physical strategies".
3. *A uint64 Arrow CSR is the de facto interchange* between Icebug and LadybugDB. See
   card `ladybugdb-2026`, takeaway 1.

**Safe claims and do-not-claim.** Safe: "Icebug's GraphR holds the graph as uint64 Arrow arrays (GraphR.hpp)"; "Icebug's ParallelLeidenView warns that it may create disconnected communities (its header)". Do not claim: Icebug's "5x CPU and memory" (no benchmark found); a measured lead over Icebug (not run).

**Citation leads.** SIGMOD'25 parallel core decomposition (in Icebug 13.5); GVE-Leiden (Sahu) cited in the ParallelLeidenView header; icebug-format.

**Decision proposed.** experiment (E-r6-1). Icebug is the nearest library competitor for
in-RAM analytics in Python. It is not a component for us: it has no budget and no
determinism, and it pulls in Arrow 26 and OpenMP.

## icebug-format-2026

```yaml
title: icebug-format (icebug-disk and icebug-memory)
authors: Ladybug-Memory
year: 2026
venue: software and format description
code: https://github.com/Ladybug-Memory/icebug-format @ be7ca65f5e12e84a0036fc5451f65fcb5599ed4d (2026-08-22, MIT)
read: code
read_parts: [README.md (full), bench/benchmark_ldbc.py:1-40, file list; LadybugDB docs/icebug-disk.md (full)]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: []
cited_by: [ladybugdb-2026, icebug-2026]
```

**Problem and contract.** A graph interchange format: CSR as plain Parquet files
(icebug-disk) or Arrow tables (icebug-memory). Always directed; reverse edges are added
on request, all or nothing per conversion (README "Caveats"). Each Parquet file has
`icebug_disk_version = v1` in its metadata.

**How it works.** Per node table `nodes_<name>.parquet`; per rel table
`indices_<name>.parquet` (column `target` plus edge properties, sorted by source) and
`indptr_<name>.parquet` (N + 1 row pointers); a `schema.cypher` that mounts the files in
LadybugDB. Three converters: pyarrow in memory (fastest, RSS grows with edges), DuckDB
with external sort under `--memory-limit`, DataFusion streaming (lowest RSS, README).

**Results.** A benchmark script measures conversion RSS and time on LDBC graphs
(bench/benchmark_ldbc.py); no results are committed.

**Limits.** Plain Parquet: no codec choice for adjacency beyond Parquet's own encodings,
no random access within a row group, no checksums of our kind. "ladybugdb is the only
known implementation today" (README).

**Takeaways for Everygraph.**
1. An `export --format icebug-disk` is cheap (Parquet through arrow-rs, already an
   optional dependency) and makes our graphs mountable in LadybugDB and loadable in
   Icebug and Polars. Where: m6-03 or m6-05. Cost: about one day (estimate). Test: mount
   the export of lj in LadybugDB 0.23.1 and compare 1-hop answers with ours.
2. Not a computing format for us: Parquet decoding per scan, no budgeted access path.

**Safe claims and do-not-claim.** Safe: "icebug-disk is CSR as plain Parquet files (README)". Do not claim: that it is a standard beyond LadybugDB (its README says LadybugDB is the only implementation).

**Citation leads.** Apache GraphAr (r5 owns it); the blog post on graph archiving with GraphAr linked from the README.

**Decision proposed.** adopt as an export target (small); reject as a storage format.

## igraph-2026

```yaml
title: igraph C core and python-igraph 1.0
authors: Gábor Csárdi, Tamás Nepusz, Szabolcs Horvát, Vincent Traag, Fabio Zanini, Daniel Noom, and others
year: 2026
venue: software; arXiv 2311.10260 (igraph paper, 2023)
arxiv: 2311.10260
code: https://github.com/igraph/igraph @ 2370eb8f310e55967cc14f658ab289edf0485c43 (2026-11-30, GPL-2.0)
record: arXiv:2311.10260
local: /home/tux/graphlab/papers/r6-systems/antonov-2023-igraph-arXiv2311.10260.pdf sha256:34eb776d04284a47db2362be45b189cc828eeb7b44b87f2fda0230751b4c9db8
read: full
read_parts: [paper (arXiv 2311.10260 v1, Antonov et al. 2023): whole text, Fig. 1-4, Materials and Methods, read by me; code by a subagent: include/igraph_datatype.h:80-116, igraph_types.h:45-54, function lists of include/igraph_*.h, src/random/random.c:84-95, doc/threading.xxml:25-40, OpenMP grep; python-igraph src/_igraph/random.c]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Code read by a subagent; the paper read in full by me.

**Problem and contract.** A C library with R, Python and Mathematica front ends.
Single-threaded by design (OpenMP only in vendored PRPACK), thread-safe with one RNG per
thread. In RAM.

**How it works.** Indexed edge list: `from`, `to`, `oi`, `ii` (int64 each, |E| long) plus
`os`, `is` (|V| + 1) (igraph_datatype.h:105-116): 32 B per edge, an undirected edge once.
The widest community catalog of the libraries read: Leiden, Louvain, Infomap, walktrap,
spinglass, edge betweenness, fast greedy, leading eigenvector, label propagation, fluid,
optimal modularity, Voronoi. Layouts: FR, KK, DrL, LGL, GEM, UMAP, Sugiyama and others.

**Determinism.** Reproducible with a seed, by being single-threaded (random.c:86-94);
python-igraph uses Python's `random`.

**Results.** Ours, official, orkut, 1 thread: BFS 1.82 s at 7.13 GiB, WCC 0.07 s,
k-core 3.77 s (reference results file). igraph's WCC at 1 thread beat ours at 1 thread
(0.126 s) on that run; the case is one graph, one kernel.

**Takeaways.** igraph defines the breadth users expect in communities and layouts (r3,
r4). Its 32 B per edge and one thread make it a small-graph competitor. The paper's scale
claim is about construction only: "constructing an undirected Bethe lattice with 3.2
billion edges took 4 minutes on a tower workstation using a single CPU core" (Fig. 1,
p. 2), on a Xeon Platinum 8160T with 512 GB (Materials and Methods). At 32 B per edge
that graph takes about 100 GB [E]. No kernel is timed at that scale. Its testing story
(CI on several architectures, address sanitizers, pixel tests of plots) is a reference
for r7.

**Safe claims and do-not-claim.** Safe: "igraph's kernels are single-threaded". Do not
claim we beat igraph on WCC: on orkut at one thread it was faster.

**Citation leads.** arXiv 2311.10260 and its citers.

**Decision proposed.** monitor.

## iyer-2026-duckgql

```yaml
title: DuckGQL (duckdb-gql), ISO GQL subset and CSR algorithms for DuckDB
authors: Rahul Iyer
year: 2026
venue: software
code: https://github.com/rahul-iyer/duckdb-gql (MIT; not cloned; commit not recorded)
fulltext: https://github.com/rahul-iyer/duckdb-gql (README, fetched 2026-11-30)
record: none (software)
read: abstract
read_parts: [README via a fetch tool]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

**Problem and contract.** An experimental DuckDB 2.0 extension: a GQL subset plus a CSR
layer. Algorithms: BFS, DFS, SSSP, shortest-path length, PageRank, WCC, SCC, Louvain,
degree, closeness, LCC, triangles.

**How it works.** Algorithms build and cache the smallest projection they need; concurrent
builders coalesce. Snapshots are immutable and version-checked; `gql_build_csr` saves
them in DuckDB tables, paged on demand through DuckDB's buffer manager and evictable
under memory pressure. Inserts go to a small delta read beside the snapshot; updates and
deletes invalidate the snapshot. No budget beyond DuckDB's; weighted SSSP tie parents may
change across reloads.

**Results.** README: LDBC SNB SF10 projection (30 M nodes, 179 M edges), 4 threads, 8 GB:
16 Interactive reads match SQL; summed latency 7.2× slower than SQL. Hardware not stated.

**Takeaways.** The same design as ArcadeDB's GAV, inside DuckDB, with the CSR pages under
DuckDB's buffer manager: a cached derived representation that pages under pressure. This
is the closest public example of "partial residency for a derived CSR" (owner's emphasis
1). Read the code before citing it (queue: pending).

**Safe claims and do-not-claim.** Safe: "DuckGQL caches CSR projections in DuckDB tables
and invalidates them on update or delete (README)". Do not claim it as a mature system.

**Citation leads.** DuckPGQ (CIDR 2023); onager (DuckDB community extension on Graphina).

**Decision proposed.** monitor; code read pending.

## kim-2026-arcadedb

```yaml
title: "ArcadeDB in Python: An In-Process Multi-Model Database"
authors: Taewoon Kim
year: 2026
venue: SciPy 2026 (Proceedings of the 25th Python in Science Conference, pp. 509-520)
doi: 10.25080/fwvt2525
arxiv: 2611.07971
fulltext: https://arxiv.org/pdf/2611.07971
local: /home/tux/graphlab/papers/r6-systems/arxiv-2611.07971.pdf sha256:774631231987f59ddf8217302abe09f0d3d200efa8f3faa85b27b8a05e94bee4
code: https://github.com/humemai/arcadedb-embedded-python (not cloned; Apache-2.0 per the paper)
read: full
read_parts: [§1-7, Tables 1-6, Fig. 1-2, footnotes 1-5]
retrieved: 2026-11-30
area: r6-systems
record: arXiv:2611.07971; doi:10.25080/fwvt2525
cites: [arcadedb-2026]
cited_by: []
```

**Problem and contract.** A Python wheel that runs the ArcadeDB Java engine in-process
through JPype and a bundled, jlink-trimmed JRE (about 70 MB per wheel). One database
object serves SQL documents, OpenCypher on the property graph, and vector search. Results
return as lists, NumPy, pandas or Arrow.

**How it works.** JVM in the Python process (§3). Bulk loads cross into the JVM once per
batch (`graph_batch`, `insert_many`). Graph analytics use a GAV (§4.3). Results pass
through one packed columnar buffer; `to_arrow()` wraps it (§5.1).

**Results, with their conditions.** i9-12900HK, 8 logical cores per container, 61 GiB,
Samsung 980 PRO; Docker, one container at a time; median of 5 fresh containers;
ArcadeDB 26.8.1; LadybugDB 0.18.1 (footnotes 1-3). Corpus: Cross Validated Stack
Exchange, 426k posts, 346k users.
- Graph (Table 3): OLAP suite LadybugDB 65.7 ms against ArcadeDB 839.6 ms with a GAV
  (2,023 ms without). GAV build 1.49 s. Peak memory 684 MiB against 11,037 MiB; disk
  41 MiB against 1,841 MiB. OLTP 525 against 3,212 ops/s, but LadybugDB syncs every
  commit and ArcadeDB does not (595 against 525 ops/s when both sync).
- Result transport (Table 6): 100k rows, `iter_dicts` 1,978 ms against `to_arrow`
  109 ms.
- The OLAP suite is four traversal-and-aggregation queries, not Graphalytics kernels
  (footnote 4).

**Limits.** A small graph (well under 1M edges). The author is not from ArcadeData; the
paper says Claude drafted text and helped run experiments. Memory is the container peak,
which includes a 16 GiB-capped heap.

**Takeaways for Everygraph.**
1. *The JVM tax is visible:* about 16× more peak memory than LadybugDB on the graph
   workload (Table 3). An embedded engine in Python is judged on memory as much as on
   speed. This supports our hard-budget promise as a user-visible difference.
2. *Row-wise result transport costs 18× Arrow at 100k rows* (Table 6). We already return
   Arrow (FINDINGS § F2); keep row APIs out of the hot path.
3. On a small graph, a dedicated graph engine (LadybugDB) was 13× faster than ArcadeDB on
   analytical queries. This is evidence against reading ArcadeDB's Graphalytics wins as
   general.

**Safe claims and do-not-claim.** Safe: "on a small Q&A graph, LadybugDB answered an analytical query suite 13× faster than ArcadeDB and used 16× less peak memory (Kim 2026, Table 3)". Do not claim: anything about large graphs from this paper.

**Citation leads.** Its references [8] Datta 2025 (composable Python data stack) and [22] Raasveldt et al. 2018 (fair benchmarking); the arcadedb-embedded-python benchmark suite.

**Decision proposed.** monitor. Nothing to adopt beyond what we do.

## ladybugdb-2026-querypath

```yaml
title: "LadybugDB 0.23.1 query path (recursive joins, single-pair search, semi-masks)"
authors: LadybugDB contributors
year: 2026
venue: software
code: https://github.com/LadybugDB/ladybug @ ea5848c65e85c5fc5c746154dafdfec2945fc266 (MIT)
record: none
read: code
read_parts: [subagent: src/function/gds/bidirectional_sp.cpp:1-80, src/processor/operator/recursive_extend.cpp:255-330, src/function/gds/gds_utils.cpp:118-164, frontier_morsel.cpp, src/include/storage/table/csr_node_group.h:115-190, semi_masker.h, src/include/common/mask.h:41, roaring_mask.h:9,31]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Problem and contract.** How LadybugDB answers k-hop and path queries over its native CSR.

**How it works.** A scan caches offsets and lengths for a vector of bound nodes and decodes the bit-packed CSR header in spans; random lookups use a header of size 1 (csr_node_group.h:137-170). Recursive joins run frontier iterations per source, then a vertex compute (recursive_extend.cpp:288-305). Without an input mask the operator first walks the visibility of every node: O(n) per query before any traversal (recursive_extend.cpp:255-269). Frontier morsel size is max(MIN, maxOffset / max(MIN_COUNT, threads²)) (frontier_morsel.cpp). Since 0.23.0 (PR #1573) SHORTEST and ALL SHORTEST between one pair first run a single-thread bidirectional search, which gives up past 2^16 scanned edges and falls back to the parallel one-sided search (bidirectional_sp.cpp:24-30; recursive_extend.cpp:293-298). Semi-join masks are Roaring bitmaps (roaring_mask.h; mask.h:41). One buffer pool; no operator spills (card `ladybugdb-2026`).

**Results.** No published point-query latencies. Our lab's 2,550 ms shortest path on lj (FINDINGS § F2, 0.22.3) predates the bidirectional search.

**Takeaways.** (1) A cheap single-thread bidirectional search with an edge budget, then a different strategy: a pattern for m7-02. (2) The O(n) per-query preamble is a cost our point queries must not have. (3) Roaring for sparse node masks (m7-04).

**Safe claims and do-not-claim.** Safe: "LadybugDB 0.23 caps its single-pair bidirectional search at 2^16 scanned edges before falling back (bidirectional_sp.cpp:24-30)". Do not claim the F2 shortest-path number for 0.23.

**Citation leads.** Chakraborty and Salihoğlu 2025; Kùzu CIDR 2023.

**Decision proposed.** experiment: E-r6-2 re-runs the query bar on 0.23.1.

## ladybugdb-2026

```yaml
title: LadybugDB (Kùzu fork) after 0.23.0, with its algo extension
authors: LadybugDB contributors (Kùzu Inc. originally)
year: 2026
venue: software
code: https://github.com/LadybugDB/ladybug @ ea5848c65e85c5fc5c746154dafdfec2945fc266 (2026-11-29, MIT); https://github.com/LadybugDB/extensions @ 3e6d45bba993dbcb0a2b80921b9fa5f544b44bb6 (2026-11-21, MIT)
fulltext: release notes v0.22.3, v0.23.0 (2026-11-25), v0.23.1 (2026-11-29) via `gh release view`
read: code
read_parts: [docs/icebug-disk.md (full), docs/design_arrow_csr_zero_copy.md:1-150, src/storage/table/ice_disk_rel_table.cpp:95-260, src/storage/table/arrow_rel_table.cpp:95-175, src/include/storage/buffer_manager/buffer_manager.h:1-140, spiller call sites, src/main/database.cpp:205-230, src/include/common/constants.h:55-56 and 80, src/include/storage/compression/compression.h:115-121, .github/workflows/ci-workflow.yml:375-415, build-extensions.yml:40-80; extensions/algo: CMakeLists.txt, cmake/download_icebug.cmake:1-60, src/function/gds_csr_bridge.cpp (full), gds_registry.cpp:1-80 and 280-300, page_rank.cpp:83-170 and 290-320, file list of src/function]
retrieved: 2026-11-30
area: r6-systems
record: none (software); Kùzu: CIDR 2023
cites: [icebug-2026, icebug-format-2026]
cited_by: [bugscope-2026, neug-2026]
```

**Problem and contract.** An embedded property-graph database with Cypher, inherited from
Kùzu (archived 2025-10). It targets query workloads (joins, paths, patterns) over
persistent storage, with Python, Rust, Node.js, Java and WASM bindings.

**How it works.**
- *Native storage.* Rel tables are CSR "node groups" with gaps for updates
  (`PACKED_CSR_DENSITY = 0.8`, constants.h:80; `csr_node_group.cpp`). Columns are
  compressed by integer bit-packing, constants and ALP for floats (compression.h:115-121).
- *Buffer manager.* A vmcache-style manager: frames in a reserved virtual-memory region,
  optimistic reads, a second-chance eviction queue (buffer_manager.h:31-140). The pool
  size is fixed at open: 80% of available system memory unless the user sets it
  (database.cpp:205-214; constants.h:56). The spiller is used only by bulk COPY
  (chunked_node_group.cpp:811-815, column_chunk_data.cpp:1096-1102). No query operator
  spills, as far as the call sites show.
- *External tables (0.23.0, PR #1456).* "icebug-disk": read-only Parquet files, `indptr`
  read whole into memory once, `indices` streamed by row group. A forward scan reads only
  the row groups that cover the bound nodes' range. A backward scan cannot be limited and
  reads all row groups (ice_disk_rel_table.cpp:122-180). "icebug-memory": Arrow arrays
  registered with `create_arrow_rel_table(..., layout="CSR")`. Both `indices` and
  `indptr` must be **UINT64**, or the table is refused (arrow_rel_table.cpp:158-172).
- *Arrow CSR out.* `query_as_arrow` can return a query's edges as a CSR. On a 0.75B-edge
  scan this took about 45 GB instead of 6.8 GB, because every thread's batch held a dense
  `indptr` over all source rows (design_arrow_csr_zero_copy.md § 1-2). The design doc
  proposes a sparse per-batch fix; I did not check whether it is merged.
- *Algorithms, two families* (extensions/algo):
  - Hand-written kernels on the Kùzu GDS frontier framework, which scans storage through
    the buffer manager: PAGE_RANK, WCC, SCC (two variants), k-core, Louvain (InMemGraph),
    spanning forest. PageRank sums each storage chunk of a node's neighbours and adds the
    chunk sum with a CAS loop on `atomic<double>` (page_rank.cpp:83-90, 136-160). The
    order of the chunk additions depends on the threads, so the low bits can vary for
    high-degree nodes. There is no dangling-mass term: rank = d × sum + (1 − d)/n
    (page_rank.cpp:171-195, 290-312).
  - GDS_* functions backed by Icebug (card `icebug-2026`), 18 rows in a registry
    (gds_registry.cpp:281-298): PageRank, PPR, Louvain, Leiden, Node2Vec, betweenness,
    degree, closeness, harmonic, Katz, eigenvector, core and parallel core, connected
    components, PLP, cut clustering, BFS distance, Steiner k-core. They get the graph
    from a `PROJECT_GRAPH` CSR pinned as Arrow (zero-copy when the change epoch still
    matches), or else from a scan of storage into an in-memory CSR (gds_csr_bridge.cpp:
    1-120). `GDS_PAGE_RANK` is undirected only and accepts `maxIterations` but ignores it
    (gds_registry.cpp:56-66).
- *Why the extension failed to load in 9f0476a5d069:lab/f2-python.* Our lab note says the 0.22.3
  extension "needs libnetworkit.so from a patched NetworKit (undefined symbol
  NetworKit::ParallelCoreDecomposition with pip networkit 11.2/11.3)"
  (9f0476a5d069:lab/f2-python/scripts/engines/eng_ladybug.py:52-54). The code confirms the cause: the
  extension links the Icebug fork of NetworKit, not upstream NetworKit (CMakeLists.txt
  of algo; download_icebug.cmake, ICEBUG_VERSION 13.6), and Icebug in turn needs
  `libarrow.so.2600` (Arrow 26). v0.23.0 has the fix "pin conda libarrow to 25.x to
  unbreak algo extension load" (PR #1467), and its CI installs Arrow 26 from Apache's
  repository and asserts the SONAME (ci-workflow.yml:386-412). The ArcadeDB harness hit
  the same failure on macOS (`@rpath/libnetworkit.dylib`). Bugscope's README describes a
  third failure mode: a stale cached extension replayed from the WAL "bricks the file".
  Loading still depends on three binaries agreeing (liblbug, the extension, libnetworkit
  plus Arrow 26).

**Memory use (owner's emphasis 1).** One fixed pool (80% of RAM by default) for pages and
in-memory buffers. There are no steps and no adaptation per query. The GDS_* path
materializes a u64 CSR outside any budget (Arrow allocations), plus Icebug's working
arrays.

**Code structure (owner's emphasis 2).** Clear module boundaries: `storage/` (tables,
buffer manager), `processor/`, `function/gds/` (frontiers, `GDSUtils::run*Compute`,
gds_utils.h:13-33), and extensions in a separate repository. A native algorithm is an
`EdgeCompute` plus a `VertexCompute` class driven by the frontier loop. An Icebug
algorithm is one registry row built from a shape template (`makeNodeScoreFunc`,
`makePartitionFunc`, gds_generic_algo.h). Shapes that do not fit are "rejected at design
time" (gds_registry.cpp:15-17). This registry-of-shapes pattern is cheap to extend.

**Results, with their conditions.**
- NeuG's table (card `neug-2026`): ladybug 0.18.0 on com-friendster, PageRank 2,667 s,
  WCC 991 s, against NeuG 14.8 s and 0.95 s (EPYC 9T24, 64 threads). These are the
  native kernels; GDS_* did not exist in this form in 0.18.
- ArcadeDB's harness: BFS only (card `arcadedb-graphalytics-2026`).
- Our lab F2 (0.22.3, lj, 3 threads, warm): shortest path 2,550 ms, 2-hop 0.64 ms
  (FINDINGS § F2). Out of date per FINDINGS.
- Kim 2026 (0.18.1): 13× faster than ArcadeDB on a small analytical query suite.

**Limits.** No query-time spill. Arrow CSR only as uint64. GDS_* are in-RAM and inherit
Icebug's non-determinism. The algorithm extension is fragile to install. The project
releases quickly (0.20.0 to 0.23.1 in three months); behaviour moves.

**Takeaways for Everygraph.**
1. *m6-03 must change.* It plans `uint32` `indices` for the Arrow CSR. LadybugDB refuses
   anything but UINT64, and Icebug's GraphR stores `UInt64Array`. To mount our graph in
   either, the export must be uint64: 8 B per entry, a materialized copy on any storage,
   accounted in the budget. Offer both widths and say which consumer needs which. Cost:
   small. Test: mount orkut's export in LadybugDB 0.23.1; a uint32 export must be refused.
2. *m9-03 spike A is still feasible but costs a full uint64 copy.* For Friendster that is
   about 28.9 GB of `indices` plus 0.5 GB of `indptr` (arithmetic: 3.61 B × 8 B;
   65.6 M × 8 B), outside our budget once handed over. This weakens LadybugDB as our query
   engine for graphs near RAM size.
3. *Pattern: a registry of algorithm shapes*: one row per algorithm, input and output
   shapes shared. Relevant to r2's "cost of adding an algorithm".
4. *Do not adopt:* CAS-accumulated floating-point sums; the absent dangling term.

**Safe claims and do-not-claim.** Safe: "LadybugDB's Arrow CSR tables require UINT64 indices and indptr (arrow_rel_table.cpp:158-172)"; "its native PageRank has no dangling-mass term and adds chunk sums with CAS (page_rank.cpp)"; "in NeuG's table, ladybug 0.18.0 took 2,667 s for PageRank on Friendster". Do not claim: that LadybugDB 0.23.x cannot run algorithms (the fix is released; not run by us); any number for GDS_* (none published).

**Citation leads.** Kùzu CIDR 2023 (Feng et al.); Chakraborty and Salihoğlu, VLDB 2025 (arXiv 2508.19379) on frontier morsels; vmcache (Leis et al., SIGMOD 2023) behind the buffer manager; LadybugDB issue #505 (mirrored rows).

**Decision proposed.** experiment (m9-03 spike A with uint64 export; the version pin
recorded) and adopt takeaway 1 in m6-03.

## lemire-2018-streamvbyte

```yaml
title: "Stream VByte: Faster Byte-Oriented Integer Compression"
authors: Daniel Lemire, Nathan Kurz, Christoph Rupp
year: 2018
venue: Information Processing Letters
arxiv: 1709.08990
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1709.08990.pdf sha256:b5347f7d0954fdf34c4e053374bc92b144c99c456892c1babf7f426010af0274
record: arXiv:1709.08990
read: partial
read_parts: [§ 5]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** i7-4770, ClueWeb posting lists, sequential decode into 4,096-integer buffers: Stream VByte 1.1-4.0 billion integers per second, plain VByte 0.3-1.1; worst case about 70% of memcpy.

**Takeaways.** Our lists already use Stream VByte with SIMD (docs/spec/eg-adjacency.md § 2, checked). Bulk decode is near memcpy; for short lists (orkut about 76 entries) the fixed cost per call dominates. The point-query gap is in locating the list, not in decoding it (synthesis § 10).

**Safe claims and do-not-claim.** Safe: "Stream VByte decodes at 1.1-4.0 billion integers per second on long lists (§ 5)". Do not apply that rate to short random lists.

**Citation leads.** Masked VByte (arXiv 1503.07387).

**Decision proposed.** monitor.

## li-2020-coretree

```yaml
title: Scaling Up Distance Labeling on Graphs with Core-Periphery Properties
authors: Wentao Li, Miao Qiao, Lu Qin, Ying Zhang, Lijun Chang, Xuemin Lin
year: 2020
venue: SIGMOD 2020, pp. 1367–1381
doi: 10.1145/3318464.3389748
record: Crossref 10.1145/3318464.3389748
local: /home/tux/graphlab/papers/r6-systems/2020-li-coreperiphery.pdf sha256:851dc4b7746d9cbbb20fc07e44193b8ec8bab8a8b81bba9518e80477dfbe0e1a
read: full
read_parts: [§1–§8, Theorems 1–4, Lemmas 1–6, Tables 1–3, Figs. 7–14]
retrieved: 2026-11-30
area: r6-systems
cites: [akiba-2013-pll]
cited_by: []
```

**Problem and contract.** Exact distance queries by labeling on large social and web
graphs, where 2-hop labels are too big. Shows why, and trades index size for query time.

**How it works.**
- Theory (§4.1, Theorem 1): the smallest possible maximum 2-hop label size is Θ(treewidth)
  up to log n, so any 2-hop index is about n × treewidth; social and web graphs have large
  treewidth (web graphs hold cliques of > 3,000 nodes).
- **Core-tree decomposition** by minimum degree elimination (MDE): eliminate nodes while
  their bag has at most d + 1 nodes (the *bandwidth* d); the rest is the core (§4.2–4.3).
- **CT-Index** (§4.3–4.4): PLL (in practice PSL, its parallel version) on the core, a
  weighted graph with "local distances"; for each periphery node, local distances to its
  tree ancestors and to its tree's interface (≤ d core nodes). A query takes up to d × d
  core lookups when both ends are in the periphery. Size O((h_F + d)(n − |core|) +
  |core| log|core| × tw).
- d chosen by binary search so the index fits a memory limit (Exp. 7).

**Results, with their conditions.** 48 cores, 384 GB, index built with 45 threads; 30
graphs up to UK07 (5.5 B edges), 10⁶ random queries.
- CT-100 was the only method to build on all 30 graphs; PSL+ failed on 6 (Fig. 7). Index
  4.79× smaller than PSL+ on average; queries 7.55× slower than PSL+, below 0.4 ms on all
  graphs (0.39 ms on UK07).
- UK05 (0.94 B edges): index 182.94 GB at d = 5, 69.02 GB at d = 20, 29.11 GB at d = 100
  (§7, Exp. 4).
- Their "Friendster" (FRIE) has 8.66 M nodes and 55 M edges (Table 2): **not** the SNAP
  Friendster (65.6 M nodes, 1.8 B edges) used in our lab.

**Limits.** In memory; index sizes on billion-edge graphs are tens of GB even at d = 100;
query cost grows with d²; static graphs.

**Takeaways for Everygraph** (m7-07's "PLL on the k-core" arm).
- The arm as written is mis-specified: the core that works is the MDE core with a
  bandwidth d, not the k-core, and the periphery needs its own tree index.
- At our scale it does not fit: a 0.94 B-edge web graph needs 29 GB at d = 100, above the
  16 GiB machine budget. Landmark methods (HL 2.5–5.2 GB on Friendster) stay first.
- The *budget-driven parameter* (binary search on d against a memory limit) is the
  pattern the owner asked for: an index whose size follows the budget. If m7-07 ever
  offers a labeling for graphs of ≤ ~10⁸ edges, choose its d this way.
- Theorem 1 is the citable reason why full 2-hop labeling is out for social graphs.
- Where: m7-07 method list (drop or reword the k-core arm). Cost: an issue edit. Test:
  none needed for the drop; for small graphs, CT-Index size at d = 20/100 on orkut.

**Safe claims and do-not-claim.** Safe: "any 2-hop labeling needs labels of order the
treewidth in the worst case (Theorem 1)"; "CT-Index answered queries under 0.4 ms on graphs
up to 5.5 B edges with 384 GB". Do not cite its "Friendster" numbers as the SNAP
Friendster.

**Citation leads.** Akiba et al. 2012 (core-tree for shortest paths); Ouyang et al. 2018
(H2H, road networks).

**Decision proposed.** reject the k-core PLL arm for 0.1-scale graphs; monitor CT-Index
for graphs up to ~10⁸ edges.

## memgraph-2026-mage

```yaml
title: Memgraph MAGE (graph algorithm library, now inside the Memgraph repository)
authors: Memgraph Ltd.
year: 2026
venue: software
code: https://github.com/memgraph/memgraph @ 38146515b156555925023735903fc312138919b7 (2026-11-23), src/mage/ (BSL 1.1 for the files read; the old memgraph/mage repository is Apache-2.0 and archived)
local: /home/tux/graphlab/scratch/competitors/memgraph-mage-files (two files fetched at that commit)
record: GitHub API (memgraph/mage archived, last push 2026-01-23; README "Merging Mage and mgcxx into memgraph/memgraph repo (November 7th, 2025)")
read: code
read_parts: [memgraph/mage README head; src/mage tree listing; leiden_community_detection_module/algorithm/leiden.cpp (grep of random and refine sections, l. 39-65, 166-280); pagerank_module/algorithm/pagerank.cpp l. 50-210]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

**Problem and contract.** The algorithm modules of Memgraph, an in-memory graph database
with Cypher. C++ modules: PageRank, betweenness, Katz, Louvain (Grappolo), Leiden,
node2vec, bridges, biconnected components, cycles, similarity, k-NN; cuGraph wrappers;
Python modules on igraph and NetworkX (tree listing).

**How it works.**
- Leiden: the node order is shuffled and refinement merges are drawn from
  `static std::mt19937 gen(std::random_device{}())` and `static std::minstd_rand
  gen(std::random_device{}())` (leiden.cpp l. 65, 268). No seed parameter in these
  lines: two runs on the same graph can differ.
- PageRank: the edge list is cut into one block per thread (`CalculateOptimalBorders`,
  l. 53-70), each thread sums its block, and blocks are merged (l. 87-120). The float
  sum order depends on the thread count.

**Results.** None read.

**Limits.** Read by grep and partial listing only. Memgraph's storage and per-query memory
limit are in `memgraph-2026-storage`.

**Takeaways for Everygraph.** Neither the Leiden nor the PageRank of Memgraph is
reproducible across runs or thread counts by construction. That supports, from one more
system, the claim that determinism across threads is rare in graph databases. Where:
README competitor table. No change.

**Safe claims and do-not-claim.** Safe: "MAGE's Leiden seeds its generators from
`std::random_device` (leiden.cpp l. 65, 268, commit 3814651)". Do not claim the whole MAGE
catalog lacks seeds: only these two files were read.

**Citation leads.** Grappolo (Lu, Halappanavar, Kalyanaraman 2015).

**Decision proposed.** monitor (landscape row).

## memgraph-2026-storage

```yaml
title: "Memgraph storage memory usage (docs)"
authors: Memgraph Ltd.
year: 2026
venue: vendor documentation
record: none
read: secondary
read_parts: [subagent: memgraph.com/docs/fundamentals/storage-memory-usage]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Facts.** Skip-list objects with delta pointers; an estimate of 204 B per vertex and 154 B per edge (the page's own example uses 252 and 172). Edges can be inlined with `--storage-properties-on-edges=false`. On-disk mode (experimental, RocksDB) still needs every object a transaction touches in RAM. `--memory-limit` defaults to 90% of RAM; a query past it is aborted; `QUERY MEMORY LIMIT` per query.

**Takeaways.** A per-query memory limit that aborts, not a planner that adapts. No competitor here serves queries from compressed adjacency beyond RAM.

**Safe claims and do-not-claim.** Safe: "Memgraph aborts a query past its memory limit (docs)". Do not quote its bytes per object (the page contradicts itself).

**Citation leads.** MAGE algorithm library.

**Decision proposed.** monitor.

## meng-2025-revisiting

```yaml
title: Revisiting Graph Analytics Benchmark
authors: Lingkai Meng, Yu Shao, Long Yuan, Longbin Lai, Peng Cheng, Xue Li, Wenyuan Yu, Wenjie Zhang, Xuemin Lin, Jingren Zhou
year: 2025
venue: Proc. ACM Manag. Data 3(3) (SIGMOD 2025), Article 208
doi: 10.1145/3725345
arxiv: 2506.21811
fulltext: https://arxiv.org/pdf/2506.21811 (v2)
local: /home/tux/graphlab/papers/r6-systems/meng-2025-revisiting-arXiv2506.21811.pdf sha256:73c7dba831837b31d7f88441aef1a5e7b26f48b38e98b8d1ecb5f4895367fb60
record: Crossref 10.1145/3725345; arXiv:2506.21811
read: partial
read_parts: [§1, §3 (Tables 1-3), §4.3 (Table 4), §7.2-7.4, Table 8, §8.5, §9]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

**Problem and contract.** A new graph-analytics benchmark: eight algorithms (PR, SSSP,
LPA, WCC, triangle counting, betweenness, k-clique, core decomposition), a generator
(FFT-DG) that controls density and diameter, and an LLM-based API usability score. It
targets distributed platforms (GraphX, PowerGraph, Flash, Grape, Pregel+, Ligra,
G-thinker).

**How it works.** FFT-DG keeps LDBC-DG's first two steps and replaces the per-edge
sampling (§4). Datasets (Table 4): S8-Std 3.6 M / 153 M edges (diameter 6), S8-Dense
1.2 M / 159 M (diameter 5), S8-Diam 3.6 M / 155 M (diameter 101), S9 variants about
1.4-1.5 B edges, S9.5 4.36 B, S10 12.62 B. Settings (§7.2): PR and LPA 10 iterations;
SSSP and BC from vertex 0; TC and KC report counts only.

**Results, with their conditions.** A 16-machine cluster (4 × Xeon Platinum 8163,
512 GB each); single-machine experiments use 32 threads (§7.1, 7.4). FFT-DG is closer to
LiveJournal than LDBC-DG on six statistics (Table 8). Ligra "performs well for
single-machine tasks" but ranks last overall because it is not distributed (§9).

**Limits.** Distributed focus; the ranking weights usability scored by LLMs; source
vertex 0 for SSSP and BC contradicts the GAP practice that m8-03 adopts (64 sources).

**Takeaways for Everygraph.**
1. *Diameter variants at equal size* (S8-Std against S8-Diam: same n and m, diameter 6
   against 101) isolate the per-level cost of BFS, SSSP and semi-external frontier
   passes. A candidate input for E-r6-3 and for r1's frontier-driver question. Cost:
   generate S8 variants with their artifact (not checked to exist publicly).
2. The algorithm set adds betweenness, k-clique and core decomposition to Graphalytics.
   It supports keeping k-core in the product and betweenness in the plan (m3-09).

**Safe claims and do-not-claim.** Safe: "a SIGMOD 2025 benchmark adds density and
diameter variants of equal size (Meng et al., Table 4)". Do not claim its platform
ranking for single machines.

**Citation leads.** Its artifact (generator code); LDBC-DG; WGB (Ammar and Özsu 2013).

**Decision proposed.** experiment: use the S8-Std/S8-Diam pair if the generator is
public; otherwise a road graph covers high diameter (m3-26 already adds roadnet-ca).

## neo4j-2026-storage

```yaml
title: "Neo4j store formats and GQL conformance (Operations and Cypher manuals)"
authors: Neo4j, Inc.
year: 2026
venue: vendor documentation
record: none
read: secondary
read_parts: [subagent: neo4j.com/docs/operations-manual/current/database-internals/store-formats/; Cypher Manual GQL conformance overview and unsupported mandatory features]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Facts.** Block format (Enterprise, recommended): a node gets a 128 B block of two 64 B records (labels and properties; relationships); about 5 relationships and small properties inline; larger data in dynamic stores, dense B+ trees or a huge store; up to 2^48 nodes. Aligned and record formats are linked lists on disk. No numbers. Cypher 25 "supports the majority of mandatory GQL features"; the unsupported mandatory ones are session, transaction, CURRENT_GRAPH, schema reference and reserved words, none about read-only pattern matching.

**Takeaways.** Their locality unit is a 128 B node block; ours is a compressed record. Neo4j's Cypher covers the read-only GQL core, a reference for what m9-03 must not promise less than.

**Safe claims and do-not-claim.** Safe: quote the manual's wording only. Do not claim speed for the block format.

**Citation leads.** Neo4j 5 block format release notes.

**Decision proposed.** monitor.

## neo4j-gds-2026

```yaml
title: Neo4j Graph Data Science (open-source core)
authors: Neo4j, Inc.
year: 2026
venue: software; Neo4j GDS configuration guide (vendor PDF)
code: https://github.com/neo4j/graph-data-science @ 76a1681e4b48523e5bd2f656bc6226dc4727cf4b (2026-10-20, gdsVersion 2026.11.0, GPL-3.0 for the open part, LICENSE.txt checked by me)
local: /home/tux/graphlab/papers/r6-systems/neo4j-config-guide/Neo4j-Graph-Data-Science-Configuration-Guide-EN-A4.pdf sha256:2b15a378aa52ec9480da49973b8ec1a51f526dcf0bf5606ccf197dc3e8689f13
record: none (software)
read: code
read_parts: [subagent: compression-varlong DeltaVarLongCompressor.java:155-212, CompressedAdjacencyList.java:50-106, compression-packed AdjacencyPacking.java, core AdjacencyListBehavior.java:57-60, algo leiden RefinementPhase.java:130-150, LeidenParameters.java:40-50, doc pages on algorithm tiers, enterprise features, system requirements, determinism; config guide pp. 7-8. Myself: ConcurrencyConfig.java:33 and GraphProjectConfig.java:102, LICENSE.txt, module list, algo/ package list, pagerank/PageRankMemoryEstimateDefinition.java, pregel/ file list]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

**Problem and contract.** Graph algorithms over named in-memory projections of a Neo4j
database (the graph catalog). Projections are snapshots; they change only through
`mutate` procedures. JVM heap, one machine, no out-of-core, no GPU.

**How it works.**
- *Projection storage:* the default adjacency codec is sort, delta, varlong, with
  optional aggregation of parallel edges, into pages from a bump allocator
  (DeltaVarLongCompressor.java:194-209; AdjacencyListBehavior.java:60). A packed variant
  bit-packs blocks of 64 values (AdjacencyPacking.java). Per node: an `int` degree and a
  `long` offset.
- *Memory estimation:* every algorithm has an estimate definition. PageRank's comes from
  its Pregel schema (one double per node) through the Pregel framework
  (PageRankMemoryEstimateDefinition.java). The adjacency estimate is a range from a best
  case (delta 1) and a worst case (delta n/avgDegree) (CompressedAdjacencyList.java:
  64-106). The `.estimate` procedures return [min … max]; runs above the free heap are
  refused unless `sudo: true` (earlier review, sota-ingest-query § 2.5).
- *Concurrency cap:* the community edition caps concurrency at 4
  (ConcurrencyConfig.java:33, validated at GraphProjectConfig.java:102 and
  ConcurrencyConfig.java:58).
- *Catalog:* about 60 production-tier algorithms: centrality, paths (Dijkstra, A*, Yen,
  delta-stepping, max-flow), components (WCC, SCC, k-core), community (Louvain, Leiden,
  LPA, SLLPA, modularity optimization, triangle count, LCC, k-means, HDBSCAN), similarity
  (node similarity, KNN), embeddings (FastRP, HashGNN, Node2Vec; GraphSAGE beta).
- *Determinism:* stated per algorithm only for some. "Deterministic only with
  concurrency=1 and a fixed seed" for approximate max k-cut, filtered node similarity and
  KNN; WCC ids "may differ" because node order is not guaranteed; LPA ties broken
  "arbitrarily but deterministically" (subagent, doc pages). Leiden's local moves are
  parallel with atomics.

**Memory use (owner's emphasis 1).** Fixed JVM heap. A pre-run estimate (range) decides
run or refuse. No partial residency.

**Code structure (owner's emphasis 2).** Many small Gradle modules (`algo`, `algo-common`,
`pregel`, `compression-*`, `memory-estimation`, `projection`, `procedures`, …). An
algorithm is a package under `algo/` (for PageRank: computation, variants, result, memory
estimate definition) plus a procedure facade. A Pregel framework gives the estimate and
the parallel loop to algorithms written as vertex programs. The estimate is part of the
algorithm's definition, so adding an algorithm without one is not possible.

**Results, with their conditions.** Config guide pp. 7-8: GDS 1.5.0 EE on Neo4j 4.0.6,
AWS r5d.16xlarge (64 vCPU, 512 GB, 400 GB heap), LDBC SNB SF100 (317 M nodes, 2.15 B
relationships): projection 91 s and 7.7 GB (EE) against 12.5 GB (CE); PageRank
8.28 min and 110 GB; WCC 36 s and 58 GB; Louvain 12.27 min and 119 GB. Old version;
concurrency and PageRank iterations not stated. Our lab F2 (5.26, lj, warm): PageRank
10.0 s plus 5 s projection (FINDINGS § F2).

**Limits.** Heap only; 4 threads in the community edition; Arrow import and backup only in
the enterprise edition; determinism only partly stated.

**Takeaways for Everygraph.**
1. *The estimate belongs to the algorithm's definition* (Pregel schema → estimate). Our
   planner already estimates; making the estimate a required part of each operation's
   registration is the architecture point for r11. Test: a new kernel without an
   estimate must fail to register.
2. *Benchmark caveat:* any comparison with GDS Community runs at 4 threads at most; say
   so next to the number.
3. *Delta-varlong with parallel-edge aggregation* is GDS's default storage. It is the
   codec family our census (m1-16) already covers; nothing new.

**Safe claims and do-not-claim.** Safe: "GDS Community limits concurrency to 4
(ConcurrencyConfig.java:33)"; "GDS refuses runs whose estimate exceeds the heap". Do not
claim: "GDS is non-deterministic" in general; it states determinism for some algorithms.

**Citation leads.** GDS docs "memory estimation"; Neo4j Aura Graph Analytics (serverless,
2025); the Pregel framework design.

**Decision proposed.** monitor. A competitor for users inside Neo4j; its memory
estimation is the model to beat, and our exact accounting already goes further.

## networkit-2026

```yaml
title: NetworKit 11.3 (code), with Staudt et al. 2016 and Angriman et al. 2022
authors: Christian L. Staudt, Aleksejs Sazonovs, Henning Meyerhenke (2016); Eugenio Angriman, Alexander van der Grinten, Michael Hamann, Henning Meyerhenke, Manuel Penschuck (2022)
year: 2026
venue: software; Network Science 4(4) 2016; Massive Graph Analytics (CRC) 2022
doi: 10.1017/nws.2016.20
arxiv: 1403.3005; 2209.13355
code: https://github.com/networkit/networkit @ 0c622017978899c9e8dfc052ee16ae62d935990d (2026-11-30, MIT)
local: /home/tux/graphlab/papers/r6-systems/Staudt2016_NetworKit_arXiv1403.3005.pdf sha256:b7fba3e11ff8b91f96980d71543ccce36aaa4bb2bc194b7259e122c9294ab36d; /home/tux/graphlab/papers/r6-systems/Angriman2022_NetworKit_arXiv2209.13355.pdf sha256:beeb86d33a9e289cb3ef3154c25837d45b2d1a6b8665730b60dd50d057bc0d28
record: arXiv:1403.3005; arXiv:2209.13355
read: code
read_parts: [subagent: Graph.hpp, AdjListGraph.hpp:96-113 and 1558 and 1717, Globals.hpp, PLM.cpp, ParallelLeiden.cpp, PageRank.cpp, KadabraBetweenness.hpp:108-123, io/NetworkitBinaryGraph.hpp, NetworkitBinaryWriter.cpp:186-262, profiling/, git log; 2016 paper § 8 text, 2022 chapter text. Myself: community/PLP.cpp:55-104, auxiliary/Random.cpp:18-35; our reference results file]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: [icebug-2026]
```

Papers read by a subagent (text only; the 2016 numbers are box plots). Code partly by me.

**Problem and contract.** A C++/OpenMP network-analysis toolkit with a Python (Cython)
front end. In RAM only; no GPU; no Arrow or Parquet upstream.

**How it works.** `Graph` = `AdjListGraph<uint64, double>`: one `std::vector` of
neighbours per node, in and out, plus weight and edge-id vectors when used
(AdjListGraph.hpp:96-113). Unweighted undirected: 16 B per edge plus 24-48 B per node of
vector headers. Main is being templated on id and weight types. `fromCSR` and
`GraphFromCoo` copy into vectors. Binary format: chunked, prefix-varint absolute ids, not
deltas (NetworkitBinaryWriter.cpp:244-260). A broad catalog: centrality (exact and
approximate betweenness, KADABRA, closeness, top-k closeness, electrical closeness,
group centralities), distances (diameter, HyperANF-like neighbourhood function, PLL),
components, community (PLM, PLP, ParallelLeiden, map equation), cores, cliques, link
prediction, sparsification, generators, layout (MaxentStress, PivotMDS), flows,
matching, "network profiles" (profiling/).

**Determinism.** Per-thread seeds are `seed + omp_get_thread_num()` (Random.cpp:31, checked
by me), so random streams depend on the thread count. PLM moves asynchronously. PLP
writes a `std::vector<bool>` from many threads (PLP.cpp:61 and 100-102, checked by me):
bits share words, so this is a data race. KadabraBetweenness has a `deterministic` flag
"regardless of the number of threads" at more cost (KadabraBetweenness.hpp:113-115).

**Memory and structure.** No budget. Each algorithm is a class with `run()` under a module
directory; Python wrappers per module (`.pyx`).

**Results, with their conditions.** Ours, official, orkut, 16 cores, f64, warm, median of
5 (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`): PageRank 20
iterations 2.738 s and 6.28 GiB peak (ours 0.504 s, 1.03 GiB); WCC 0.25 s (ours 0.020);
k-core 0.585 s (ours 0.575); triangle count 13.58 s (GAP 3.04); PLM 6.07 s;
ParallelLeiden 5.58 s at 9.14 GiB. Load (GraphFromCoo) 27 s, outside the kernel time.
The record field `affinity: [0]` is the main thread's binding under OMP_PROC_BIND, not a
one-core run: user time 210 s against wall time 42 s.

**Takeaways for Everygraph.**
1. KADABRA's deterministic mode keyed by sample index is the pattern for our approximate
   betweenness (r2/r7).
2. "Network profiles" (one call, many measures, a report) is a user feature our CLI
   `info` could grow into (r10/r12).
3. Avoid: thread-id seeding; shared `vector<bool>` writes.

**Safe claims and do-not-claim.** Safe: "on orkut, 16 cores, f64, our PageRank kernel
took 0.50 s against NetworKit 11.3's 2.74 s (official run file)". Do not claim a lead
over NetworKit in general: k-core and Leiden are level, triangle counting was not
compared, and Icebug changes the storage (card `icebug-2026`).

**Citation leads.** Angriman 2022 references (KADABRA, ParallelLeiden, PLM papers);
citers of Staudt 2016 that benchmark against it.

**Decision proposed.** monitor; re-measure against Icebug (E-r6-1).

## networkx-backends-2026

```yaml
title: NetworkX 3.7 backend dispatch and its backends (nx-parallel, graphblas-algorithms, nx-cugraph, nx-arangodb, nx-neptune)
authors: NetworkX developers; backend projects
year: 2026
venue: software documentation
fulltext: https://networkx.org/documentation/stable/reference/backends.html (fetched 2026-11-30 by a subagent)
code: nx-parallel @ cbddbd0fcdaacf35d94a8afd82a2afc38f994847 (BSD-3); graphblas-algorithms @ cde92b4b9a86a28fcc131905ed2911e9cf27afee (Apache-2.0)
record: none (software)
read: secondary
read_parts: [subagent: backends.html, nx-cugraph PR #305, nx-parallel _nx_parallel/__init__.py function table, graphblas-algorithms interface.py and pyproject.toml:64-67]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent.

**Contract.** Dispatch by `backend=`, by input graph type, or by
`backend_priority.algos/generators/classes` (environment variables read at import).
Conversion is opt-in and cached; `fallback_to_nx` defaults to False (an error). Backends
register through entry points.

**State.** nx-parallel covers 40 functions (joblib); graphblas-algorithms about 90 names
with no community detection, last PyPI release 2023.10; nx-cugraph is deprecated with
RAPIDS 26.12 as its final release (PR #305, merged 2026-11-18); nx-arangodb and
nx-neptune offload to databases.

**Takeaways.** The GPU backend leaving opens the "fast NetworkX" slot. ADR 0020's premise
already moved (sota-ingest-query § 2.5): a backend helps only when the graph is built by
the backend (`generators` or `classes` priority). r12-interfaces owns the decision.

**Safe claims and do-not-claim.** Safe: "nx-cugraph's last release is RAPIDS 26.12".
Do not claim function counts beyond the subagent's own count.

**Citation leads.** NetworkX dispatch design docs; Infomap's new backend (search only).

**Decision proposed.** defer to r12-interfaces.

## neug-2026

```yaml
title: NeuG embedded graph database and its GDS extension (GraphScope team, Alibaba)
authors: GraphScope team
year: 2026
venue: software; blog https://graphscope.io/blog/tech/2026/07/02/release-v0.1.3-gds
code: https://github.com/alibaba/neug @ 5a014f9a0ea618e7fa2007e8272842b2c3aa53bf (2026-11-30, NEUG_VERSION 0.3.1, Apache-2.0)
read: code
read_parts: [extension/gds/Performance.md (full; I re-read the friendster and graph500-26 sections myself), extension/gds/benchmark/README.md and graphalytics_bench.py (subagent, full), extension/gds/src/impl/ file list, page_rank_undirected_impl.cc:25-100 (myself), include/utils/parallel_utils.h (subagent), louvain_impl.cc and leiden_impl.cc (subagent, parts), include/neug/storages/csr/nbr.h and csr_view.h (subagent, parts), include/neug/config.h.in:68-72 and 118-139 (myself), the release blog]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: [szarnyas-2021-lagraph]
cited_by: []
```

Read partly by a subagent; the items marked "myself" were checked by me at the file.

**Problem and contract.** An embedded HTAP graph database (Cypher, transactions, vector
and full-text search) with a GDS extension of 9 algorithms: WCC (Afforest from GAPBS),
BFS, weighted SSSP, PageRank, Louvain, Leiden, CDLP, LCC, k-core. Each has a variant with
vertex and edge predicates (`*_pred_impl.cc`). Exact, fixed-iteration kernels.

**How it works.** Kernels read the storage CSR in place through generic graph views; no
projection copy (page_rank_undirected_impl.cc:44-47, myself). Ids are uint32; an
immutable neighbour is 4 B per direction, a mutable one 8 B with an MVCC timestamp
(subagent, nbr.h:71-125). Storage is file-backed with a memory level fixed in the config:
in memory, sync to file, or huge pages (config.h.in:68-72, myself). One thread pool with
chunks of 4,096 vertices. Undirected PageRank keeps rank/degree in its array, so the
pull adds without a division, and handles dangling mass (page_rank_undirected_impl.cc:
55-95, myself). Louvain uses a fixed seed 42 and deterministic tie-breaks; modularity
sums use per-thread partials (subagent). No written determinism statement.

**Results, with their conditions** (extension/gds/Performance.md, re-read by me):
AMD EPYC 9T24 cloud VM, 32 cores / 64 threads, 495 GB RAM, 64 threads; all graphs
undirected; "algorithm execution only", median of 5 after load; PageRank 10 iterations
(graphalytics_bench.py:104, subagent). com-friendster (65,608,366 V, 1,806,067,135 E):

| Algorithm | NeuG | GraphBLAS 8 + LAGraph | Gemini | ladybug 0.18.0 |
|---|---|---|---|---|
| BFS | 0.840 | 1.580 | 0.993 | – |
| WCC | 0.945 | 1.141 | 8.471 | 991.129 |
| PageRank | 14.830 | 14.760 | 14.521 | 2667.213 |
| CDLP | 23.629 | 79.490 | – | – |
| LCC | 55.568 | 122.007 | – | – |

graph500-26 (1.05 B edges): PageRank 6.047 s (do not confuse with GraphScope's 6.04 s).
Memory use is not reported. Only the NeuG driver is published; the other systems'
scripts and logs are not. Timers differ per system (internal timer against query wall
time). Warm, load excluded.

**Memory use (owner's emphasis 1).** One mode chosen at open (in memory, file-synced, huge
pages); kernels allocate their per-vertex arrays on the heap with no budget.

**Code structure (owner's emphasis 2).** One implementation file per algorithm and one
predicate variant per algorithm under `extension/gds/src/impl/`, over a read interface
(`StorageReadInterface`, generic out/in views). Adding an algorithm means two files;
the predicate variant duplicates the kernel.

**Limits.** In RAM (or mmap of its own files); no budget; vendor numbers; PageRank at
1.48 s per iteration on 64 threads is the least impressive row.

**Takeaways for Everygraph.**
1. *A published Friendster Graphalytics table on a 32-core server* that we can compare
   with by ratio, for the same algorithms, after our own run on this desktop. Same
   variant as ours (SNAP com-friendster counts).
2. *LadybugDB's native kernels are 180× (PR) and 1,000× (WCC) slower than NeuG on
   Friendster* (same table). LadybugDB's own kernels are not a competitor for analytics.
3. *Kernels on the stored CSR, no projection* confirms our `.eg`-first design.
4. *Predicate variants of every kernel* (filtered views as kernel input) match our D10
   views; NeuG doubles each kernel, we should not.

**Safe claims and do-not-claim.** Safe: "NeuG reports PageRank 14.8 s, WCC 0.95 s and BFS 0.84 s on com-friendster with 64 threads on an EPYC 9T24 (Performance.md)" — always with "vendor" and the hardware. Do not claim: NeuG's memory use (not reported); that its comparisons are reproducible (other systems' scripts not published).

**Citation leads.** GraphScope Flex (arXiv 2312.12107); GeminiGraph (OSDI 2016); the GraphBLAS Graphalytics platform; GAPBS Afforest (its WCC source).

**Decision proposed.** monitor, and use its table as an external reference row
(labelled vendor, different hardware).

## pibiri-2021-invidx

```yaml
title: "Techniques for Inverted Index Compression"
authors: Giulio Ermanno Pibiri, Rossano Venturini
year: 2021
venue: ACM Computing Surveys 53(6)
arxiv: 1908.10598
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1908.10598.pdf sha256:b9460bd6b7d4b09cb19b98c708e6b4a87d8e25f6cd8e90b875d3b2419404477e
record: arXiv:1908.10598
read: partial
read_parts: [setup, Tables 9 and 11]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** i9-9900K, mmapped and warm. ns per decoded integer (Table 11): VByte (SIMD) 0.96-1.09, partitioned Elias-Fano 0.76-1.31, Roaring 0.50-0.71, Opt-VByte 0.72-0.92. A prefix sum over gaps costs about 0.5 ns per integer and "sometimes dominates".

**Takeaways.** Roaring decodes fastest: supports Roaring for sparse node masks (m7-04). Prefix sums are a real share of our decode cost.

**Safe claims and do-not-claim.** Safe: cite Table 11 with its machine. Do not transfer posting-list numbers to graph lists without saying so.

**Citation leads.** Ottaviano-Venturini PEF (SIGIR 2014, missing).

**Decision proposed.** monitor.

## pygraphistry-2026

```yaml
title: Graphistry Python client and GFQL
authors: Graphistry, Inc.
year: 2026
venue: software; benchmark page https://pygraphistry.readthedocs.io/en/0.60.0/gfql/benchmark_graphframes.html
code: https://github.com/graphistry/pygraphistry @ c170026735002e637607b12ff88825abddcb6470 (2026-11-25, 0.62.2, BSD-3-Clause; the visual server is closed source)
record: none (software)
read: code
read_parts: [subagent: graphistry/Engine.py:30-56, compute/gfql/call/*.py, plugins/igraph.py:430-461, plugins/cugraph.py:448-491, compute/gfql/index/build.py:1-48, registry.py:36-60, compute/hop.py, the benchmark page; our lab F2 GFQL rows (FINDINGS § F2) myself]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent; the benchmark page and the lab rows are the sources of every number.

**Problem and contract.** GFQL is a dataframe-native graph query language (with a Cypher
front end) that runs on pandas, cuDF, Dask or Polars (Engine.py:30-42). Algorithms are
delegated to igraph on CPU and cuGraph on GPU (plugins). The visual client is a hosted
GPU service.

**How it works.** Hops are joins and filters on the edge frame. An optional CSR sidecar
index (argsort, int64 offsets and positions: at least 16 B per edge per direction)
speeds hops (index/build.py:24-48), and is validated by object identity plus a cheap
fingerprint (registry.py:36-47).

**Results, with their conditions.** Benchmark page: NVIDIA GB10 "dgx-spark", 20 CPU,
about 119 GB unified memory; median of 5 after 2 warm-ups; load not timed. Orkut
(117 M edges): PageRank on CPU through igraph 170.6 s (solver 7.8 s), on GPU through
cuGraph 2.9 s (solver 0.16 s); GraphFrames 34.9 s. Friendster: CPU 2-hop 164.9 s at
over 100 GiB resident; the GPU run was killed at 1-hop and the GPU PageRank was refused by
a memory preflight that estimated 87 GB. Our lab F2 (lj, 3 threads): 1-hop 268 ms, 2-hop
1,206 ms (FINDINGS § F2).

**Memory and structure.** No budget except a GPU preflight. Engines swap behind one
dataframe interface; algorithms are thin plugin tables.

**Limits.** Dataframe joins scale poorly for iterative kernels and multi-hop queries.

**Takeaways for Everygraph.**
1. GFQL shows the cost of graph work as joins: at Friendster, 2-hop takes minutes and
   100 GiB. A positioning point for our traversal API, not a technique.
2. Index validation by identity plus fingerprint: an option for derived-view reuse,
   weaker than the freshness certificate in card `arcadedb-2026`.

**Safe claims and do-not-claim.** Safe: "GFQL did not attempt PageRank on Friendster in
its own benchmark". Do not claim speed numbers for the Graphistry visual client: none
are open.

**Citation leads.** GraphFrames (Dave et al. 2016); graphframes-rs (card
`sinchenko-2026-graphframes-rs`).

**Decision proposed.** monitor.

## shun-2015-ligraplus

```yaml
title: "Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+"
authors: Julian Shun, Laxman Dhulipala, Guy E. Blelloch
year: 2015
venue: DCC 2015
fulltext: https://people.csail.mit.edu/jshun/ligra+.pdf
local: /home/tux/graphlab/papers/r6-systems/query-sota/ligraplus-dcc15.pdf sha256:380088279207bfbb7d60a25ee2c332938a84799f148f0a6127e44f53c9c526c4
record: none fetched
read: full
read_parts: [§1-5, Figs. 1-5, Tables 1-2 (full read by me, 2026-11-30)]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** 40 cores (4× E7-8870). com-Orkut, byte code vs raw (Table 2): BFS 1 thread 0.899 vs 0.663 s (1.36×), 40 threads 0.031 vs 0.029 s (1.07×); PageRank 40 threads 0.146 vs 0.158 s (faster compressed).

**Takeaways.** Whole-graph kernels hide decoding when bandwidth-bound; point queries are latency- and instruction-bound, which fits our neighbour gap (2.1-2.5×) against 3-hop (1.0-1.2×) (inference).

**Safe claims and do-not-claim.** Safe: "Ligra+ byte codes ran PageRank on orkut no slower than raw at 40 threads (Table 2)".

**Citation leads.** Ligra+ code.

**Decision proposed.** monitor.

**Full read, 2026-11-30 (additions).**
- Ligra+ compresses only the edge lists. "Vertex offsets into the edge arrays and their
  degrees are stored in a separate array, uncompressed" (§ 3, Graph Storage), because
  edges outnumber vertices. This is the design that T6 (a decoded-offset tier) proposes to
  test against our Elias-Fano offsets: a published system pays plain offsets and degrees
  for fast list location.
- Lists with more than T = 1,000 entries are cut into chunks with a stored offset each, and
  the first entry of each chunk is coded against the source, so one list decodes in
  parallel (§ 3, Parallel Decoding). The space cost is at most |E|/T offsets. A fit for our
  largest lists if intra-list parallelism or random access inside a list is needed.
- Byte codes with run-length headers (groups of up to 64 values of the same byte width)
  decode without a continue bit; nibble codes are smallest and slowest. Sizes: com-Orkut
  950 MB raw against 421-466 MB (Table 1). Twitter PageRank one iteration: 2.68 s raw
  against 2.74 s byte at 40 cores (Table 2).

## sinchenko-2026-graphframes-rs

```yaml
title: "Algorithms on billion-scale graph using 10GB RAM: I love DataFusion!" (graphframes-rs)
authors: Sem Sinchenko
year: 2026
venue: blog post, 2026-07-05
fulltext: https://semyonsinchenko.github.io/ssinchenko/post/datafusion-graphs-cc-2/
code: https://github.com/SemyonSinchenko/graphframes-rs (not cloned; licence not stated on the page)
record: none (blog)
read: full
read_parts: [the whole post, via a fetch tool]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

**Problem and contract.** GraphFrames-style graph algorithms (PageRank as Pregel joins,
WCC after Bögeholz et al. arXiv 1802.09478) on Apache DataFusion, out of core through
DataFusion's spill pools, sort-merge joins and Parquet checkpoints.

**Results, with their conditions.** Two CPU cores (`AllowedCPUs=0-1`), Fedora, CPU and
disk not stated. graph500-26 (1.05 B edges): PageRank 15 iterations in about 30 min under
a 5 GB limit (4 GB DataFusion pool). twitter_mpi (1.96 B edges, 3.23 B after
symmetrizing): WCC about 41 min under 10 GB. The author reports `FairSpillPool`
deadlocks in extreme cases.

**Limits.** Two cores; join-based kernels; minutes where in-RAM engines take seconds.

**Takeaways.** The only other project found that runs billion-edge kernels under a hard
memory limit on one machine. It degrades gradually through a generic spill pool, at a
large constant cost. A capacity competitor, not a speed competitor. Reference row for the
"same budget" comparison (synthesis § 6, E-r6-4).

**Safe claims and do-not-claim.** Safe: "graphframes-rs ran WCC on twitter_mpi in about
41 minutes on two cores under 10 GB (author's blog)". Do not claim it is slow per core:
it used two cores.

**Citation leads.** Bögeholz et al. 2018 (WCC); GraphFrames (Dave et al. 2016).

**Decision proposed.** monitor; candidate reference for the capacity benchmark.

## sparx-2026

```yaml
title: sparx (sparx-graph), memory-mapped static sparse-graph analytics in Rust
authors: alexfaisca
year: 2026
venue: software
code: https://github.com/alexfaisca/sparx (Apache-2.0; not cloned; commit not recorded)
fulltext: https://github.com/alexfaisca/sparx (README, fetched 2026-11-30)
record: none (software)
read: abstract
read_parts: [README via a fetch tool]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

**Problem and contract.** A Rust library with PyO3 bindings: memory-mapped graph store,
working memory "in RAM or spilled to disk under a policy (`auto`, `ram`, `disk`)", with
results claimed "the same bit for bit" across memory policies. Broad catalog: k-core and
k-truss, Louvain/Leiden (GVE variants), label propagation, spectral clustering, Brandes
and KADABRA betweenness, HyperBall, PageRank, BFS, Dijkstra, Δ-stepping, A* with
landmarks, components, biconnectivity.

**Results.** README only: NetworKit 11.3 comparison on a 32-vCPU Xeon E5-2670 guest, ten
graphs up to about 148-199 M edges; the table is mostly a chart; NetworKit wins on small
graphs and some PageRank cases. One maintainer, 1 star.

**Takeaways.** The nearest project to ours in intent (Rust, mmap, memory policy that does
not change results, thread-count independence for some kernels). Its scale is below
ours and nothing is verified. Worth one code read (queue: pending) to see its memory
policy and its determinism tests.

**Safe claims and do-not-claim.** Safe: "sparx claims bit-identical results across its
memory policies (README)". Do not claim any of its numbers.

**Citation leads.** GGCAT input; GVE-Leiden; KADABRA.

**Decision proposed.** monitor; code read pending.

## szarnyas-2021-lagraph

```yaml
title: "LAGraph: Linear Algebra, Network Analysis Libraries, and the Study of Graph Algorithms" (with SuiteSparse:GraphBLAS 10.5.4 and python-graphblas)
authors: Gábor Szárnyas, David A. Bader, Timothy A. Davis, James Kitchen, Timothy G. Mattson, Scott McMillan, Erik Welch
year: 2021
venue: IPDPS Workshops (GrAPL) 2021
arxiv: 2104.01661
code: https://github.com/GraphBLAS/LAGraph @ 7543de1f310371c540c23ff5da82705aa4e94ea0 (2026-07-21, v1.2, BSD-2-Clause); https://github.com/python-graphblas/python-graphblas @ c23dc85066f3715b1d77337b027b9c6923bbb6a7 (2026-11-29, Apache-2.0)
local: /home/tux/graphlab/papers/r6-systems/Szarnyas2021_LAGraph_arXiv2104.01661.pdf sha256:d61efa1f96b928fae8c419debdbaf3725118ed58e8968c4c1276fe79f14e5c87; /home/tux/graphlab/papers/r6-systems/GraphBLAS_UserGuide.pdf sha256:2c946d75ca8b49b9756c28cd4cd6b8afa49d25a82436946e8ad7650ceabb09b0
record: arXiv:2104.01661
read: partial
read_parts: [subagent: LAGraph paper Tables III-IV (pp. 8-9); GraphBLAS user guide on sparsity formats, the ANY monoid, AxB methods, V3 history, 32/64-bit indices, serialization; LAGraph src/algorithm and experimental listings, LG_CC_FastSV6.c, LAGraph_cdlp.c:30-36, LAGr_PageRankGX.c:2-26; python-graphblas io/]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent; not checked by me at the pages.

**Problem and contract.** Graph algorithms written in the GraphBLAS (sparse linear
algebra over semirings). SuiteSparse picks among CSR/CSC, hypersparse, bitmap and full
formats by density, with 32- or 64-bit indices since v10. OpenMP plus a JIT. In RAM.

**Determinism.** The user guide states that "round-off errors can differ with the number
of threads used, for floating-point types", and that the ANY monoid is non-deterministic
unless paired with PAIR (subagent, guide about lines 3494-3506 and 18558). Integer
results (CC labels, BFS levels, triangle counts) are exact.

**Results, with their conditions.** LAGraph paper Table III: 20-core Xeon E5-2698 v4,
40 threads, 256 GB; GAP graphs. Twitter (61.6 M nodes, 1.47 B entries): PageRank GAP
15.16 s against SuiteSparse 17.21 s; CC 0.23 against 1.47; TC 79.58 against 239.58. Road:
BFS 0.25 against 3.32 (about 6,980 levels with per-call overhead).

**Memory and structure.** No budget. Algorithms are C functions over a small `LAGraph_Graph`
object with cached properties (degrees, transpose), stable vs experimental directories.
An algorithm is one file; the matrix format is the library's choice, not the
algorithm's.

**Takeaways.**
1. Format switching by density (sparse ↔ bitmap) is one contract with several physical
   strategies, done by the library. Reference for r2/r11.
2. The road-graph lesson: per-iteration fixed cost dominates on high-diameter graphs.
   Our semi-external loop must not pay setup per level (r1).
3. LAGraph is the Graphalytics baseline the earlier review chose (S14); NeuG's table
   (card `neug-2026`) gives its Friendster numbers on a server.

**Safe claims and do-not-claim.** Safe: "SuiteSparse states that float results may change
with the thread count". Do not claim LAGraph is slow in general: it is within 15% of GAP
on PageRank in its own table.

**Citation leads.** Davis TOMS Algorithm 1000 (10.1145/3322125) and 1037
(10.1145/3577195), both in missing.md; graphblas-algorithms (NetworkX backend).

**Decision proposed.** experiment: the LAGraph Graphalytics driver as a baseline (S14,
unchanged).

## tenwolde-2023-duckpgq

```yaml
title: "DuckPGQ: Efficient Property Graph Queries in an analytical RDBMS"
authors: Daniel ten Wolde, Tavneet Singh, Gábor Szárnyas, Peter Boncz
year: 2023
venue: CIDR 2023
fulltext: https://www.cidrdb.org/cidr2023/papers/p66-wolde.pdf
local: /home/tux/graphlab/papers/r6-systems/round3/duckpgq-cidr23.pdf sha256:301446161a23e479902ed9d7371202f28ec498feb8d8135fff5957bd6274e219
record: CIDR 2023 proceedings PDF (CC BY 4.0); not found in OpenAlex by title on 2026-11-30
read: full
read_parts: [§1-5, Listings 1-2, Table 1, Figs. 1-3]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: [chakraborty-2025-recursive, gross-2025-factorization]
```

**Problem and contract.** SQL/PGQ inside DuckDB as an extension. Claims: a competent
graph system must first be a competent analytical RDBMS (c1-c8: columnar storage,
vectorized execution, morsel-driven parallelism, a good optimizer, bulk APIs, an
out-of-core buffer manager, explicit memory control), then add fast CSR creation (g1),
bulk path finding (g2), worst-case-optimal joins (g3) and factorization (g4) (§2).

**How it works.** The parser extension rewrites PGQ into plain SQL with joins; path
finding goes through vectorized scalar UDFs: a CSR built on the fly per query from the
edge table (Listing 1: degree count, prefix sum, fill), then multi-source BFS with
512-bit lanes per node (Listing 2, AVX-512). ANY SHORTEST only; no ALL Kleene star, no
path grouping at that time (§1, footnote 4). Generic optimizations added to DuckDB:
shared hash tables for repeated identical joins, "perfect" joins and aggregates on
dense row ids (§3).

**Results, with their conditions.** 48 vCPU, 248 GB, NVMe RAID-0, cold database, 1 h
timeout (§4). Path finding on SNB Person-knows-Person, 16K pairs, SF10-SF3000: Umbra's
recursive SQL runs out of memory; Neo4j (bidirectional) finishes everything; DuckPGQ
(unidirectional MS-BFS) "generally" beats Neo4j (Fig. 3). LSQB SF10-SF100: DuckPGQ and
Umbra within an order of magnitude; Neo4j fails four queries at SF100; Q6 and Q9
(explosive paths) finish only on Umbra with its WCO join, or on nobody (Fig. 2).

**Limits.** The CSR is rebuilt per query (the authors present this as an advantage under
updates; `chakraborty-2025-recursive` § 5.2 found the build dominates end-to-end time).
Unidirectional search. g3 and g4 left as future work. Numbers are in figures only.

**Takeaways for Everygraph.**
- The g1-g4 list is a fair checklist for the m9-03 bridge target. Our store gives g1
  for free (the CSR is the store); a bridge to DuckDB would rebuild it per query unless
  DuckPGQ can mount an external CSR. Where: m9-03. Test: in E-r6-2's DuckDB arm, time
  CSR build separately from the query.
- MS-BFS with 512 lanes needs 3 × 64 B of lane state per node per batch (plus parents
  for paths); with `duckpgq-2026` (39.7 GB on lj for unbounded paths) this is the reason
  to bound lanes by the budget in our own batch API (#49, #91). Cost: none now.

**Safe claims and do-not-claim.** Safe: "DuckPGQ builds a CSR per query and runs
multi-source BFS with 512 lanes (ten Wolde et al. CIDR 2023, §3)". Do not quote its
speed against Neo4j as a number: figures only, cold runs, 2022 versions.

**Citation leads.** Then et al. MS-BFS (VLDB 2015); LSQB (Mhedhbi et al. GRADES-NDA 2021);
Groß, ten Wolde, Boncz CIDR 2025 (carded).

**Decision proposed.** monitor.

## trindade-2020-kaskade

```yaml
title: "Kaskade: Graph Views for Efficient Graph Analytics"
authors: Joana M. F. da Trindade, Konstantinos Karanasos, Carlo Curino, Samuel Madden, Julian Shun
year: 2020
venue: ICDE 2020
arxiv: 1906.05162
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-1906.05162.pdf sha256:cd20e42e2e17a5f7efd945503d73157112cbdaf576238d419cb049c36e214f31
record: arXiv:1906.05162
read: partial
read_parts: [§ V-A, V-B]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**How it works.** View size = number of k-hop paths, estimated as n · deg_α^k with α the 50th-95th percentile out-degree (α = 100 is "a very loose upper bound"); creation cost proportional to size (I/O dominates); selection is a 0-1 knapsack under a space budget, value = (query cost / rewritten cost) / creation cost. Up to 50× on its workloads (Neo4j 3.2, 28 cores).

**Takeaways.** The form of m7-04's planner rule: passes × time saved per pass against build time, under the budget, with size from degree percentiles.

**Safe claims and do-not-claim.** Safe: "Kaskade selects views by a knapsack under a space budget (§ V-B)". Do not quote the 50× outside its setting.

**Citation leads.** Graphsurge (r9).

**Decision proposed.** adopt the rule's form in m7-04 (constants from our crossover grid).

## versari-2020-zuckerli

```yaml
title: "Zuckerli: A New Compressed Representation for Graphs"
authors: Luca Versari, Iulia-Maria Comşa, Alessio Conte, Roberto Grossi
year: 2020
venue: IEEE Access
arxiv: 2009.01353
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2009.01353.pdf sha256:a1feedf0135f0eb7b17ff46906b9fb0d694d2bf20fea83afd8c13a077b70c81f
record: arXiv:2009.01353
read: partial
read_parts: [§ 4.5, Tables 7 and 9]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** BFS and DFS, mean µs per adjacency-list access (Table 9), raw / Zuckerli / WebGraph-Java: tw-2010 0.27 / 2.74 / 4.61; uk-2007-02 0.11 / 1.42 / 1.62; range 0.04-0.28 / 0.92-3.44 / 0.94-5.70. Machine not stated. WebGraph iterates lazily; Zuckerli decodes whole lists.

**Takeaways.** Dense codecs cost 10-20× raw per random list; our 2.1-2.5× (exploratory, ADR 0004) is small by that standard. Density bought with point-query latency is a bad trade for m7.

**Safe claims and do-not-claim.** Safe: "Zuckerli's random list access was 10-20× slower than raw in its own Table 9". Do not quote absolute times: machine unknown.

**Citation leads.** Cologni-Vigna 2026.

**Decision proposed.** monitor.

## wang-2021-qbs

```yaml
title: "Query-by-Sketch: Scaling Shortest Path Graph Queries on Very Large Networks"
authors: Ye Wang, Qing Wang, Henning Koehler, Yu Lin
year: 2021
venue: SIGMOD 2021
arxiv: 2104.09733
local: /home/tux/graphlab/papers/r6-systems/query-sota/arxiv-2104.09733.pdf sha256:859e06c5c5bea32eebd7e86e51ed758445ab6c57b5488e7c31d144ef60e8c069
record: arXiv:2104.09733
read: partial
read_parts: [§1 (by me, 2026-11-30), scan of §2-5 for the labelling, meta-graph and determinism statements; subagent: § 6.1-6.2, Tables 2-3]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
```

Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Results.** Xeon W-2175, 512 GB; 20 landmarks, 20 B per node. Returns the shortest-path graph (all shortest paths). Friendster: labels 1.22 GB plus 0.01 GB meta-graph; build 416.5 s with 12 threads (2,354 s on one); query 11.97 ms against 3,600 ms for bidirectional BFS (Table 2). Twitter 164 ms; orkut 4.2 ms. In RAM.

**Takeaways.** Closest fit for m7-07 (paths, k × n bytes, Friendster measured) and for an "all shortest paths (bounded)" result in m7-02.

**Safe claims and do-not-claim.** Safe: "QbS returned all shortest paths on Friendster in about 12 ms in RAM (Table 2)".

**Citation leads.** its baselines (PLL, HL).

**Decision proposed.** experiment (m7-07), the first candidate.

**Additions, 2026-11-30 (partial read by me).** QbS answers the shortest-path-graph
query: the subgraph of all shortest paths between two vertices, without enumerating
paths (§1). That is the GQL ALL SHORTEST answer in a compact form, which GQL and GPC treat
as deterministic (`deutsch-2022-gpml`, `francis-2023-gpc`). The labelling is deterministic
for a fixed landmark set, so the parallel build is thread-count independent (§1,
contribution 2). Read depth stays partial: the proofs and §6.3-6.5 were not read.
