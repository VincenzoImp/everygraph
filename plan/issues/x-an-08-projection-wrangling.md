---
title: Build and reshape a network from tables: bipartite projection, attributes promoted to nodes
milestone: 0.x · Analytics
labels: type:feature, area:algorithms, P2, risk:medium, size:M, later
---
**Goal.** A user who holds tables, not an edge list, builds the network they mean: a one-mode projection of a bipartite graph (people linked through shared groups), and an attribute promoted to nodes (a column of the edge table becomes nodes of their own). Both run under the budget, with the same bits on every machine.

**Context**
- r10 W4 (`docs/research/review-2026-12/r10-users/synthesis.md` row W4, and the "Wrangle and import" row of its task table): the projection and wrangling story is the first wrangling item after 0.1. In AlKadi et al. 2022 (read in full), 13% of 534 logged sessions never built a network, and abstraction was the most frequent barrier (6 of 24). Origraph (bigelow-2019-origraph) designs the operations but has no user study.
- Today: edges come from columns, with `duplicates=` and `self_loops=` at ingest; there is no projection and no node–edge conversion, and no user story starts from two tables.
- Production practice: NetworkX `bipartite.projected_graph` and `weighted_projected_graph`; igraph `bipartite_projection`; Neo4j GDS node similarity and Cypher projections; in SQL, a self-join on the shared key grouped by the pair.

**Design**
- **Projection** as a registry operation that writes a new graph: for a bipartite graph and one side, an edge between two nodes of that side for each shared neighbour, with the count (or the sum of a weight) as the edge weight. Computed as a sort of (neighbour, node) pairs and a merge per neighbour, in bounded memory through the build's external sort; a hub on the other side is refused or capped only by a stated, user-visible parameter, never silently.
- **Attribute to nodes** at ingest: a column of the edge table becomes a node type, and each edge becomes two edges through it.
- Both name their inputs in the result (R8 of the `.eg` text decisions) and return a graph, not a table.

**Acceptance criteria**
- [ ] The projection equals NetworkX's `weighted_projected_graph` on the oracle corpus's bipartite graphs, including repeated pairs (property test)
- [ ] Under a budget below the in-memory need, the projection runs through the external sort, and a refusal names the smallest budget, which then runs
- [ ] The same bits at 1, 4 and 16 threads and two budgets (determinism grid)
- [ ] A user story in `docs/api-sketch.md` that starts from two tables and ends in communities, run as a test
- [ ] A like-for-like comparison with igraph's `bipartite_projection` on one bipartite graph of the matrix, recorded

**Design reference.** `docs/api-sketch.md` (a new story and the method names, added with a preview first: CLAUDE.md § 8).

**Depends on** {{#f1-01-engine-registry}}, {{#m8-08-release}}
