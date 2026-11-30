---
id: lee-2006-graphtasks
title: Task taxonomy for graph visualization
authors: Bongshin Lee, Catherine Plaisant, Cynthia Sims Parr, Jean-Daniel Fekete, Nathalie Henry
year: 2006
venue: BELIV '06 (AVI workshop on BEyond time and errors), pp. 1–5
doi: 10.1145/1168149.1168168
record: openalex:W2107139603
fulltext: https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/Lee_beliv06.pdf (author copy on Microsoft Research; the HAL copy hal-00851754 is behind an anti-bot wall)
local: /home/tux/graphlab/papers/r10-users/2006-lee-taxonomy.pdf sha256:3ffcd9287b6b54c79d2d15aa68ef2f016ff971d521b22f80b460cd524614512d
read: full
read_parts: [§1–9, Table 1, Table 2]
retrieved: 2026-11-30
area: r10-users
cites: [amar-2005-lowlevel]
cited_by: [brehmer-2013-typology, pretorius-2014-mvntasks, saket-2014-grouptasks, li-2023-kgpractice, li-2023-networknarratives]
---
**Problem and contract.** A list of tasks "commonly encountered while analyzing graph data",
detailed enough for designers and for evaluators who compare graph tools (§1). It is a
position paper. The tasks come from example lists in a few domains (friend-of-a-friend,
food webs, gene ontology, airport routes), the InfoVis 2003 tree-task list, and the tasks
of earlier user studies (§1). No users were observed or interviewed for it.

**How it works.** Graph objects: nodes (degree, label, centrality, articulation points),
links (bridges, direction), paths, graphs, connected components, clusters (from links
only), groups (from attributes or user interest) (§2). Low-level tasks: Amar et al.'s ten
(Table 1) plus three: Find Adjacent Nodes, Scan, Set Operation (§3). Compound tasks in four
families, each decomposed into low-level tasks on objects (§4):
- Topology: adjacency (neighbours, their count, the node with most neighbours);
  accessibility (reachable set, within distance n); common connection (nodes linked to all
  of a given set); connectivity (shortest path, clusters, connected components, bridges,
  articulation points).
- Attribute-based: on nodes (nodes with a value), on links (neighbours by link type, the
  extreme-valued link).
- Browsing: follow path; revisit (return to a visited node).
- Overview: "a compound exploratory task to get estimated values quickly", e.g. the size
  of the network; finding patterns and outliers (§4.4).
High-level tasks left out of the scheme (§5): compare two or more graphs (common parts,
differences, missing or conflicting information); decide whether several nodes are the
same entity (duplicate authors); name groups or pick a representative of a cluster; how
the graph changed over time.

**Results, with their conditions.** There is no empirical result. Table 2 rates five tool
families (TreePlus, matrices, NVSS, classic node-link, NetLens) by object and task focus,
"assuming large graphs", with an explicit note that the table "does not claim to be
complete and fully accurate" and only illustrates the method.

**Limits.** Five pages; tasks chosen by the authors from small example domains; no
frequency of tasks in real work; node-centric (Pretorius et al. generalise it to links and
derived entities). "Overview" is one undifferentiated task. Scale is not a dimension.

**Takeaways for Everygraph.** Map of the families onto our surfaces (0.1 as specified in
`docs/api-sketch.md` § 3.2, § 5.1 and `design/preview/README.md`):

| Lee family / task | Python | CLI | Viewer |
|---|---|---|---|
| Adjacency, its count, most neighbours | `neighbors`, `degrees`, `top` | `query neighbors`, `run degrees --top` | inspection panel, links of the selection, colour by degree |
| Accessibility, within n | `khop(k=…)`, `bfs` | `query khop`, `run bfs` | none |
| Common connection | `common_neighbors` (2 nodes) | none | none |
| Shortest path | `path` | `query path` | path, "avoid hubs" toggle |
| Clusters, components | `communities`, `components` | `run …` | the map itself |
| Bridges, articulation points | none | none | none |
| Attribute on nodes / links | `filter(nodes=, edges=)` | `VIEW` filters | colour by a node property (m5-06) |
| Follow path, revisit | n/a | n/a | selection, breadcrumb, URL state; no visit history |
| Overview (estimate size, patterns) | `info` | `info` | map, caption, exact counts |
| Compare graphs; duplicates; name groups; change over time | none in 0.1 (#64 comparison not exposed) | none | time strip only; region names open (#63) |

Where it goes: the coverage table of the area synthesis, and a docs page (m7-10 or m5-12
"questions to ask of this map") that answers each family with one call or one view. Cost:
writing only. Cheapest test: script one task per row on a small known graph and check the
answer, as part of m7-10. Bridges and articulation points (Tarjan, linear time in memory)
are the one classic topology task with no surface; whether to add them is a plan decision
(m6-09-api-gaps), not evidence from this paper.

**Safe claims and do-not-claim.** Safe: "a widely used list of graph tasks (Lee et al.
2006) has these families; our surfaces answer these and not those." Do not claim the list
is complete, empirically grounded, or weighted by how often analysts do each task.

**Citation leads.** Ahn, Plaisant, Shneiderman, temporal network task taxonomy (HCIL
TR 2012-13, TVCG 2014); Valiati et al. BELIV'06 (operational/analytical/cognitive tasks);
infovis-wiki "Tasks Taxonomy for Graphs" (§8).

**Decision proposed.** adopt, as the checklist for the coverage table and for the task
list of m5-06/m7-10; not as evidence of what users need most.
