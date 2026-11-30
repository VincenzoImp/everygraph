---
id: bigelow-2019-origraph
title: "Origraph: Interactive Network Wrangling"
authors: Alex Bigelow, Carolina Nobre, Miriah Meyer, Alexander Lex
year: 2019
venue: IEEE VAST 2019
doi: 10.1109/VAST47406.2019.8986909
arxiv: 1812.06337
record: crossref:10.1109/vast47406.2019.8986909
fulltext: https://arxiv.org/pdf/1812.06337 (v3)
local: /home/tux/graphlab/papers/r10-users/2019-bigelow-origraph.pdf sha256:16406e05ab962c9fcf5f6e3da66232deafccc7201310244647a29c1d37f5dcd6
code: https://origraph.github.io/ (not read)
read: full
read_parts: [§1–5 (operations taxonomy), §6 views (skimmed), §8–9 use cases (skimmed), §10.3 evaluation, §10.4 limits, §11]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Network data rarely arrives in the shape an analysis needs. The
paper names a set of *network wrangling* operations and builds a tool that lets
non-programmers apply them and see the result at once.

**How it works.** Operations (§5): *model* operations — create a network from tables,
connect classes by matching attributes (with a heuristic that ranks candidate key pairs),
promote an attribute to a node class, convert nodes to edges and back (actor–movie–actor to
actor–actor), project an edge along a path with rules, create supernodes, roll up parallel
edges; *item* operations — filter by attribute, filter by connectivity (multi-hop);
*attribute* operations — derive within a class, derive from connected classes (the
network form of split-apply-combine). Views: the network model (classes and their
relations), an attribute table, a sample of the network.

**Results, with their conditions.** Two use cases (gender in film; money and the war in
Yemen). The authors "consciously chose not to run a quantitative study" (§10.3); usability
is future work. Scales to thousands of nodes and edges (§10.4).

**Limits.** No evaluation with users; small data; the operation set comes from the
authors' experience and a literature analysis.

**Takeaways for Everygraph.**
- Everygraph's import is "edges from columns" with `duplicates=` and `self_loops=` rules
  (`docs/api-sketch.md` § 1, § 9); a graph is immutable, and derivations happen in the
  table library (story 6). Of Origraph's operations, Everygraph covers roll-up of parallel
  edges (`duplicates="sum"`), attribute filters (`g.filter`), and derived attributes outside
  the engine. It has no projection (bipartite to one-mode, path-based edges), no
  node-to-edge conversion, no supernodes from an attribute, and no connectivity-based
  filter by name. For large graphs these reshapes are exactly what a table library cannot
  do cheaply (a projection is a join that can explode). Where: a candidate issue for the
  algorithm catalogue (r2) and the API (r12); the workflow gap list in this area's
  synthesis. Cost: medium; risk: output size (projection of a hub-heavy bipartite graph is
  quadratic in degree), which the planner must estimate before running.
- The wrangling step is part of the analyst's workflow before any map: the ten user stories
  start from a ready edge list. A "from two tables to a graph" story is missing.

**Safe claims and do-not-claim.** Safe: "network wrangling needs operations such as
projection, node–edge conversion and connectivity-based derivation (Bigelow et al. 2019)".
Do not claim users were shown to need them: no user study.

**Citation leads.** Ploceus (Liu et al. 2011), Orion (Heer & Perer 2014); Kandel et al.
2011 Wrangler; Nobre et al. 2019 multivariate networks STAR.

**Decision proposed.** defer (a projection operation and a wrangling story after 0.1; note
the gap now).
