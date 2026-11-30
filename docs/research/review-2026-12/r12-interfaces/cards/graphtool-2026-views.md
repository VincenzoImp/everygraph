---
id: graphtool-2026-views
title: "graph-tool's GraphView and property maps: filtered views, direction and reversal as views (code)"
authors: Tiago P. Peixoto
year: 2026
venue: software (graph-tool HEAD)
code: https://git.skewed.de/count0/graph-tool (mirror clone) @ 5ea62e6bce50e1c62b9c1a0bf3f078061c78f472 (LGPL-3.0); src/graph_tool/__init__.py:367, 1035, 4501-4545
read: code
read_parts: [src/graph_tool/__init__.py:4501-4545 (GraphView docstring and constructor), 367 (PropertyMap), 1035 (VertexPropertyMap), 2239-2275 (views in graph copy); grep of GILRelease in src/graph]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
---
**Problem and contract.** How the library with the most mature view model expresses
subgraphs. r6 holds the system-level card (`graph-tool-2026`); this one is about the API.

**How it works.** `GraphView(g, vfilt=, efilt=, directed=, reversed=)` shares the
underlying data; filters are boolean property maps or NumPy arrays (O(1) to create) or
Python predicates (O(V) or O(E) to evaluate); a view can change directedness or reverse
edges; views of views stack; property maps work on a graph and its views alike
(__init__.py:4501-4545). Mutating a view mutates the base graph. The C++ core releases
the GIL in 83 source files (grep of `GILRelease`).

**Results, with their conditions.** None.

**Limits.** No PyPI wheels (`pypi-wheels-2026`); in memory.

**Takeaways for Everygraph.**
- graph-tool lets a mask be given as a boolean array, which is exactly what a user holds
  after computing in NumPy or Polars ("nodes with pagerank above x"). Everygraph's views
  take text filters on stored columns, or node sets (`g.subgraph(table)`); a filter on a
  *computed* column is not specified (api-sketch § 7, "Filters over computed columns").
  `g.subgraph(t.filter(...))` covers nodes; an edge mask from a computed edge column has
  no path. Monitor for 0.2.
- Reversal and undirected projection as views (`reversed=True`, `directed=False`) match
  Everygraph's in-adjacency and projection, which the planner picks internally; graph-tool
  exposes them as user views. Not needed for 0.1.
- Mutation through views is the opposite of Everygraph's immutability; the view model
  works either way.

**Safe claims and do-not-claim.** Safe: "graph-tool views accept boolean property maps or
arrays as filters and are O(1) to create in that case". Do not claim its licence permits
reuse in Everygraph's permissive crates (LGPL-3.0).

**Citation leads.** graph-tool documentation, "Graph views".

**Decision proposed.** monitor.
