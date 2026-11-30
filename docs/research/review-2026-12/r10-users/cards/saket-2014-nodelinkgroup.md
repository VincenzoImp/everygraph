---
id: saket-2014-nodelinkgroup
title: Node, node-link, and node-link-group diagrams: an evaluation
authors: Bahador Saket, Paolo Simonetto, Stephen Kobourov, Katy Börner
year: 2014
venue: IEEE TVCG 20(12), 2231–2240 (InfoVis 2014)
doi: 10.1109/TVCG.2014.2346422
record: openalex:W2592653114
fulltext: https://arxiv.org/pdf/1404.1911 (arXiv v1, pre-publication)
local: /home/tux/graphlab/papers/r10-users/2014-saket-nodelinkgroup.pdf sha256:a7845c2e40261abfe035a9ee940ee492f56203ed8b574bb36f4f18b134e88d17
read: full
read_parts: [§1–6, Table 1, Figs. 5–7]
retrieved: 2026-11-30
area: r10-users
cites: [jianu-2014-groups]
cited_by: [saket-2015-recall, borner-2018-metaphors]
---
**Problem and contract.** Does adding links (NL) and then filled group regions (NLG, GMap) to a
point layout (N) help or hurt node, network and group tasks?

**How it works.** 36 science/engineering students, 12 per technique (between subjects). Three
real datasets (recipe ingredients, world trade, colours), 50/100/200 nodes, link densities
1×/2×/4× nodes; MDS positions and modularity clusters (GraphViz); GMap regions; NL and N made by
removing regions and links, so node positions are identical. 9 tasks (3 node, 3 network,
3 group), 81 trials per person, multiple choice, zoom/pan allowed. 2×3 ANOVAs, Tukey post hoc.

**Results, with their conditions.**
- Node tasks: no difference between techniques (Fig. 5a).
- Network tasks: NL 79.5 % and NLG 83.3 % vs N 12.2 % accuracy; NLG and NL faster than N
  (24.3 s, 23.8 s vs 32.5 s) (Fig. 5).
- Group tasks: NLG 94.8 % accuracy, faster (10.8 s vs 13.4 s NL) (Fig. 5). The advantage comes
  mainly from T9, "find the groups neighbouring group X" — a task whose answer is defined by the
  shared borders that only NLG draws (§5).
- Network-task accuracy fell with density: NL 86.4 % → 75.5 % at 4× links (Fig. 6).

**Limits.** 12 people per condition; ANOVA degrees of freedom (2, 99) suggest per-cell means
were treated as independent observations — not explained. Time analyses exclude wrong trials
(26 % for N). T9 favours NLG by construction. Graphs ≤ 200 nodes; static images; students.
The authors note it contradicts jianu-2014-groups and attribute this to fragmented GMap regions
and labels there.

**Takeaways for Everygraph.**
- *Regions cost nothing on node and link tasks here, and help group-membership tasks.* Weak
  support for drawing region outlines at all; it says nothing about Bubbles vs Cells.
- *Adjacency of regions is salient enough to be a task.* People can list a region's neighbours
  from a map (T9). Whether they read neighbours as related was not asked — see
  fabrikant-2006-regions for the one test.
- *Do not cite the overall "8 % more accurate" figure* as a benefit of maps: it is driven by a
  task the map defines.

**Safe claims and do-not-claim.** Safe: "on small graphs, filled group regions did not hurt node
or link tasks and helped group tasks". Do not claim: "maps are more accurate than node-link
diagrams" in general.

**Citation leads.** Saket et al. 2014 group-level task taxonomy (arXiv 1403.7421, already in
papers/r10-users as 2014-saket-grouplevel.pdf — another cluster's); GMap (Gansner, Hu, Kobourov
2010); Kelp, LineSets, BubbleSets comparisons.

**Decision proposed.** monitor (supports outlines; no change).
