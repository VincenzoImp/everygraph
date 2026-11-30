---
id: graph-tool-2026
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
---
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
