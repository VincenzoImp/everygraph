---
id: grafeo-2026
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
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**How it works.** The `GraphStore` trait has ten required methods (node, edge, edges, has_backward_adjacency, node_ids, all_labels, all_edge_types, all_property_keys, statistics, committed_epoch; traits.rs:242-1224). `edges(node, dir, types, view)` returns a fresh `Vec<(NodeId, EdgeId)>` because the trait is object-safe (traits.rs:228-230, 493-499); `degree()` and `neighbors()` default to that call (638-655). Shortest path: BFS or bidirectional over FxHashMaps. Each path search has a byte budget of a quarter of the query memory limit, at most 256 MiB, and fails with GRAFEO-S001 past it (config.rs:1238-1267). GQL conformance is self-declared.

**Takeaways (m9-03 spike B).** An `.eg` adapter must override degree and neighbors to avoid an allocation per call, and derive an EdgeId (entry offset plus position). Grafeo's per-search budget maps onto ours.

**Safe claims and do-not-claim.** Safe: "Grafeo's GraphStore has ten required methods (traits.rs)". Do not claim its GQL conformance as verified.

**Citation leads.** graph-bench (card grafeo-2026-graph-bench).

**Decision proposed.** experiment: m9-03 spike B as planned, with the two overrides.
