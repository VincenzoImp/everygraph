---
id: arcadedb-2026-gavquery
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
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**How it works.** A fused chain replaces k ExpandAll operators with one walk over int ids in the CSR; only variables used downstream become Vertex objects; rows in rounds of 16,384; below 8,192 sources it runs on the calling thread; a pushed-down filter is split per depth (GAVFusedChainOperator.java:53-80). ExpandInto is a binary search on the sorted CSR slice (GAVExpandInto.java:46-60). Distinct-endpoint variable-length expansion is a depth-bounded BFS with a bitmap, its state reused across sources. Unweighted shortestPath stays a bidirectional BFS over RID hash sets even with a CSR (SQLFunctionShortestPath.java:97-98). Weighted point-to-point: CCH if ready for the snapshot, else bidirectional Dijkstra (ShortestPathFinder.java:44-58). CCH (nested dissection with inertial-flow-like cuts) is refused above 16 supergraph arcs per edge; the configuration text names social graphs and supernodes as the cases that need far more (GlobalConfiguration.java:3838-3848).

**Takeaways.** (1) A query bridge must not build objects per hop: materialize only the variables returned (m9-03). (2) has_edge as a binary search on a sorted list (m7-01). (3) A vendor that built CCH disables it for social graphs: drop CH/CCH from m7-07 for social graphs.

**Safe claims and do-not-claim.** Safe: "ArcadeDB refuses a CCH above 16 supergraph arcs per edge and names social graphs as unsuitable (GlobalConfiguration.java)". Do not claim latency numbers: none published.

**Citation leads.** Dibbelt, Strasser, Wagner, CCH (JEA 2016).

**Decision proposed.** adopt takeaways 1-3 as inputs to m9-03, m7-01, m7-07.
