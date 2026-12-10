---
title: Communities and their levels in Python: Arrow tables and community views
milestone: F3 · Communities and hierarchy
labels: type:feature, area:python, P0, risk:low, size:M
---
**Goal.** `g.communities()` returns the approved `Communities` object: per-level Arrow tables, the levels of a node, and each community usable wherever a node set is expected. Story 1 of `docs/api-sketch.md` (file → table of communities) runs from Python.

**Context**
- {{#m4-06-hierarchy-artifact}} stores every level of a community result in the graph file and reads it back in Rust as columns (`everygraph_community::hierarchy::Hierarchy`). No Arrow table and no community view is built on it.
- Story 1 runs in no front end today: `everygraph-py` does not depend on `everygraph-community`, and dispatch lives below the community crate (audit `issues.md` #281, `components.md` § 2). The registry in `everygraph-engine`, above both, removes this ({{#f1-01-engine-registry}}); Leiden's registry entry is {{#f3-01-leiden-registry}}.
- People holding a result object look on it for the next step (`stylos-2008-placement`, r12 T14): "analyse community 4" needs a method on the community, not only `g.subgraph(c[4])`.

**Design**
- Production practice: igraph's `VertexClustering` (membership, sizes, `subgraph(i)`) and NetworkX's partition as a list of sets, with our columns kept in Arrow.
- `g.communities(...)` comes from the registry; the Python object wraps the stored hierarchy.
- `c.table(level)` and `c.nodes(level)`: Arrow tables with the columns of `docs/api-sketch.md` § 3.4 (`community`, `nodes`, `internal_edges`, `external_edges`, `share`, `parent`), lent from the stored columns without a copy.
- `c.of(nodes)` (level, community, nodes, from level 1 down) and `c.levels`.
- `c[i]` is a node set: `g.subgraph(c[i])` is a `View` (views in Python come from {{#f2-07-expose-kernels}}), and `c[i].subgraph()` is the same call from the community (r12 T14). The edge count is known from the table for the size guard.

**Decisions.** None new: the object is `docs/api-sketch.md` § 3.4 and § 3.5, approved; `c[i].subgraph()` is in the sketch's list of 2026-12-06. A result of more than one table per key is read from the stored hierarchy (ADR 0033 has one table per result).

**Lane.** Communities in Python (`docs/ROADMAP.md`, "F3's and F4's lanes"): `everygraph-py`, when F2's Exposure and Packages lanes do not hold it, after {{#f2-07-expose-kernels}}. Opus medium (`risk:low`).

**Acceptance criteria**
- [ ] On the oracle graphs, the tables equal the stored hierarchy column for column (test).
- [ ] A test asserts that `c.table(level)` lends the stored buffers (buffer address) and reads no adjacency byte.
- [ ] `g.subgraph(c[i])` and `c[i].subgraph()` have the community's nodes and internal edges (test).
- [ ] Story 1 runs as written in a notebook test.
- [ ] The rest of `docs/api-sketch.md` § 3.5: `len(c)` (the number of communities), `c.modularity`, `c.levels`, `c.meta` with the facts of the entry, `Community.nodes()` and `len(c[i])`, and the text form of § 3.5 (what and how, communities, modularity, disconnected communities, the level sizes, the largest, the median and the singletons, the weight, the direction note, the time) (2026-12-06)
- [ ] The time to read a table of 1 M communities, cold and warm, is recorded in the PR beside reading the same columns with pyarrow from Parquet (exploratory).

**Depends on** {{#f3-01-leiden-registry}}, {{#f2-07-expose-kernels}}

**Design reference.** `docs/api-sketch.md` § 3.4, § 3.5; `design/preview/api.md`.
