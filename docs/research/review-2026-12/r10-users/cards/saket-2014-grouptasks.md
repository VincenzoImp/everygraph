---
id: saket-2014-grouptasks
title: Group-level graph visualization taxonomy
authors: Bahador Saket, Paolo Simonetto, Stephen Kobourov
year: 2014
venue: arXiv preprint (cs.HC), 2014
arxiv: 1403.7421
record: arxiv:1403.7421
fulltext: https://arxiv.org/pdf/1403.7421 (v1, the only version)
local: /home/tux/graphlab/papers/r10-users/2014-saket-grouplevel.pdf sha256:40d3d86843002c92c3a05663b13fa4d8abfc681bcfc813ecf19841e218b88a6c
read: full
read_parts: [§1–4, Table 1, Table 2, Fig. 1–3]
retrieved: 2026-11-30
area: r10-users
cites: [lee-2006-graphtasks, amar-2005-lowlevel, brehmer-2013-typology]
cited_by: [saket-2014-nodelinkgroup]
---
**Problem and contract.** Graph task taxonomies (Lee et al.) cover topology and
attributes but not groups or clusters. The paper lists tasks for clustered graphs, to
evaluate techniques such as BubbleSets, LineSets and GMap. Assumes non-overlapping groups
(§4).

**How it works.** 29 group-level tasks (§3), from "studying the user interaction" with
those three techniques and "interviewing experts in the field"; the paper gives no number
of experts, no protocol and no data. Four categories by the information needed (Table 1):
- Group only: neighbouring groups, their count, the group with most neighbours, groups
  reachable from a group, shortest path between groups, the group whose removal
  disconnects the map, number of groups, largest area, longest shared boundary.
- Group–node: the group that contains a node, node count of a group, largest group, are
  two nodes in the same group.
- Group–link: link count in a group, densest and sparsest group, group with the longest
  or heaviest link.
- Group–network: inter-group links whose removal disconnects the network, can two groups
  be cut by removing at most n links, group holding the highest-degree node, smallest
  number of groups crossed on a path from A to B.
§3.1: most group tasks are graph tasks on the "metagraph" (groups as nodes, meta-edges
from original links). Table 2 codes two tasks in Brehmer–Munzner terms.

**Results, with their conditions.** None. Pre-print, never published as a paper as far as
the record shows; the later TVCG study (saket-2014-nodelinkgroup) uses such tasks.

**Limits.** Unstated sample of experts; no validation; non-overlapping groups only; small
drawings in mind (area, boundary length are properties of the drawing, not the data).

**Takeaways for Everygraph.** This is the taxonomy closest to our map, whose regions are
groups and whose top level is a metagraph (the quotient). Coverage:
- Group–node (find a node's region; region size; same region?) — covered: search shows the
  path in the hierarchy; panel exact counts; `Hierarchy.table()`; Python membership via
  `communities`.
- Group–link (links inside a region, densest region) — partly: the panel gives counts;
  density per region is in m4-16 community summary stats, not yet a viewer sort.
- Group only (neighbour regions, the strongest) — covered for the selected region (links
  drawn for the selection, ranked with weights, V5/V8). Shortest path between regions,
  regions crossed by a node path, region whose removal disconnects — no surface.
- Group–network (region holding the top-degree node) — covered by colour by degree or
  `top` plus search.
The cheap additions, if any, are metagraph queries on the stored quotient: "regions
crossed by this path" (count shown beside a drawn path) and "region neighbours ranked"
already exist. Where: m5-06 task list and the agent usability tasks (m5-06 acceptance uses
"find what connects two regions", which is a group-network task). Test: add two group
tasks from Table 1 to the m5-06 agent sessions. Area and boundary tasks do not apply:
our area encodes count, and borders mean nothing (Cells, V2; m5-12).

**Safe claims and do-not-claim.** Safe: "group-level tasks such as … (Saket et al. 2014,
pre-print)". Do not claim the list came from a described expert study.

**Citation leads.** Jianu et al. 2014 "How to display group information on node-link
diagrams" (card jianu-2014-groups exists); Saket et al. 2014 TVCG (card exists); Gansner
et al. GMap.

**Decision proposed.** adopt as the task list for region-level checks in m5-06; monitor
for an empirical version.
