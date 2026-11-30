---
id: petgraph-2026
title: "petgraph: capability traits for generic graph algorithms (released visit traits and the petgraph-core rewrite at HEAD)"
authors: petgraph developers
year: 2026
venue: software (petgraph HEAD, petgraph-core 0.1.0 unpublished)
code: https://github.com/petgraph/petgraph @ 926546ca7a02c4c9d4cc8608ca9fa708816f5db7 (MIT OR Apache-2.0)
read: code
read_parts: [crates/core/Cargo.toml; crates/core/src/lib.rs; crates/core/src/graph/mod.rs:1-80; crates/core/src/graph/adjacent.rs:1-20; crates/petgraph/src/lib.rs; rustworkx-core's use of the released visit traits (rustworkx-2026)]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: [rust-api-guidelines-2026, rustworkx-2026]
---
**Problem and contract.** The standard Rust graph crate; how it lets one algorithm run on
many graph types.

**How it works.** Released petgraph (0.8) has many small "visit" traits that algorithms
bound on (`NodeIndexable + IntoNodeIdentifiers + IntoNeighborsDirected + NodeCount + …`,
as rustworkx-core's `betweenness_centrality` shows). HEAD is a rewrite in progress:
`petgraph-core` (no_std, "bootstrap" lints, `publish = false`) defines a base `Graph`
trait with associated id and data types (GATs for node and edge data references) and
capability traits on top: `Successors`, `Predecessors`, `DirectedGraph`,
`UndirectedGraph`, `EditableGraph`, `StorableGraph` (graph/mod.rs:1-80,
adjacent.rs:1-20); the old crate is kept behind a `petgraph-old` feature.

**Results, with their conditions.** None.

**Limits.** HEAD is unfinished; conclusions about the new design are provisional.

**Takeaways for Everygraph.**
- Two Rust styles exist: many fine-grained capability traits (petgraph, rustworkx-core)
  and one concrete reference trait (`GraphRef` in api-sketch § 4, plus the edge-map
  `Source`). Fine-grained traits give generality at the cost of long bounds and
  compile-time monomorphization; petgraph itself is redesigning them. Everygraph's
  single trait is simpler and matches its one-engine design; keep it, and if external
  representations must plug in, add capability traits for what the planner needs
  (sequential lists, random access, in-lists) rather than per-algorithm bounds. Owner of
  the decision: r11.
- petgraph is not a dependency candidate for the core (in-memory, payload-oriented,
  mid-rewrite).

**Safe claims and do-not-claim.** Safe: "petgraph's HEAD is rewriting its trait design
into a petgraph-core crate (2026-11)". Do not describe the rewrite's final API.

**Citation leads.** petgraph 0.8 docs (visit module); graph crates survey on lib.rs.

**Decision proposed.** monitor.
