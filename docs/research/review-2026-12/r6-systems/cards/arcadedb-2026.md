---
id: arcadedb-2026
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
---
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
