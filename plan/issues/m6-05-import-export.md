---
title: Import and export: NetworkX, igraph, GraphML, GEXF, Parquet, Matrix Market
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:interop, P1, risk:low, size:M, later
---
**Goal.** Moving a graph between Everygraph and the tools people already use is one call, both ways.

**Context**
- `everygraph export` already writes edges as Parquet, Arrow, CSV and JSON (`crates/everygraph-cli/src/export.rs`). There is no GraphML, GEXF or Matrix Market, and no `to_networkx` or `from_networkx` (audit `issues.md`, #85).
- An inbound NetworkX converter for small graphs is missing (r12 T17); igraph has one (`antonov-2023-igraph`).
- The coordinates and communities in GEXF/GraphML wait for the layout and moved to {{#f5-03-map-export-gephi}} (plan-diff in git `02ef002c`, § 1, M6).
- Kept loops follow `docs/spec/graph-semantics.md` § 6, § 10 item 9.

**Design**
- Production practice: NetworkX and igraph read and write GraphML, GEXF and Matrix Market; SciPy's convention for the diagonal.
- Readers: GraphML, GEXF, Matrix Market, edge-list dialects (SNAP, KONECT), node/edge CSV pairs in the `neo4j-admin` export layout. Each streams into the ingest; none loads the file into Python objects.
- Writers: Parquet/CSV node and edge tables, GraphML, GEXF, Matrix Market.
- Converters: `to_networkx()`, `to_igraph()`, `to_scipy()`, and `eg.from_networkx(G)`. Each has a size guard: above it, `Unsupported` (exit status 2 on the CLI) with the way forward (export a view, or a file format).
- Loops: `to_networkx()` and `to_igraph()` keep them as loop edges, one edge per pair with its `edges` and summed weight; `to_scipy()` puts w, not 2w, on the diagonal (`networkx.to_scipy_sparse_array`'s convention) and never refuses a weight.
- Apache GraphAr: evaluate once it has a stable release (it is incubating).
- This issue owns the NetworkX and igraph conversion; {{#m7-09-subgraph-bridge}} uses it.

**Acceptance criteria**
- [ ] Round-trip tests for each format and converter on the oracle graphs: ids, properties and kept loops survive (hash of the re-read graph).
- [ ] `from_networkx(to_networkx(g))` equals `g` on the oracle graphs, multigraphs and loops included.
- [ ] `to_networkx()` gives each node its `community` and its map position `x`, `y` when those are computed (`docs/api-sketch.md` § 3.2), and nothing when they are not (test) (2026-12-06)
- [ ] The size guard refuses above its limit with the way forward (test).
- [ ] A Neo4j CSV export imports through the ingest under a budget, and gives the same graph identity as the same edges in one CSV (test on a generated export).

**Depends on** {{#f5-01-python-core}}
