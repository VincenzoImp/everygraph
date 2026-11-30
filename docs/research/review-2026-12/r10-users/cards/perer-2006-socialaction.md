---
id: perer-2006-socialaction
title: Balancing systematic and flexible exploration of social networks
authors: Adam Perer, Ben Shneiderman
year: 2006
venue: IEEE InfoVis 2006 (TVCG 12(5), 693–700)
doi: 10.1109/TVCG.2006.122
record: crossref:10.1109/tvcg.2006.122
fulltext: https://www.cs.umd.edu/~ben/papers/Perer2006Balancing.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2006-perer-socialaction.pdf sha256:7e937860fba4c96e0466b96ad83ba07ceba2f472f316a42d1a48c022fdf4c636
read: full
read_parts: [abstract, §1–10, Fig. 1–6]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [perer-2008-statistics, vanham-2009-doi, pienta-2015-sensemaking, bonsignore-2009-nodexl]
---
**Problem and contract.** SNA tools of 2006 are "a medley of statistical methods and
overwhelming visual output", so analysts explore opportunistically and may miss facets
(§2–3). SocialAction aims at *systematic yet flexible* exploration: a fixed order of steps
the analyst can follow, with freedom to leave it.

**How it works.** A system paper, the design of SocialAction 1.0:
- Rank nodes by a structural measure chosen from a menu (barycenter, betweenness,
  closeness, cut-points, degree, HITS, power centrality); the ranking appears as an
  ordered list beside a node-link view and as a green–black–red colour on the nodes;
  selection is linked both ways (§4, Fig. 1).
- Filter by rank with a double range slider: nodes below the threshold fade and lose
  labels, or can be removed (§4.1, Fig. 2).
- A scatterplot of two measures, linked to the network, with nodes coloured by distance
  from a fitted line, so outliers (low degree, high betweenness) show in both views (§4.2,
  Fig. 3).
- Communities (Newman's fast algorithm) with a slider for granularity, drawn as convex
  hulls; a community can be collapsed to a meta-node (size ∝ members, link width ∝ links)
  or opened alone, with all rankings recomputed for it (§5, Fig. 4).
- Multiplex links: iterate link types (e.g. years) with node positions kept fixed, plus a
  matrix of node × link type coloured by rank (§6, Fig. 5–6).
- The layout stays stable through every operation "to preserve the user's mental model"
  (§7).

**Results, with their conditions.** No evaluation in this paper. Running example: a
terrorism network (97-node component, 276-node subgraph). Tested with "approximately 1000
nodes" on a PowerBook G4 (§8). Two case studies with sociologists were "initiated", with
"encouraging feedback" (§9) — reported later in perer-2008-statistics. Design partners
studied networks of 300–3000 nodes (§9).

**Limits.** A design paper with no measured outcome. Small graphs. The authors say per-node
ranked lists may not suit much larger networks (§9).

**Takeaways for Everygraph.** See perer-2008-statistics for the evidence; this card gives
the design to compare against.
- Everygraph has colour by PageRank/degree (m5-06) and exact counts in the panel, and
  keeps the layout fixed across time windows and filters (V11, m5-13). Level on "stable
  layout" and "colour by measure".
- Not found in the viewer design I read (design/preview/README.md, m5-06, m5-13): a
  **ranked list of nodes by a chosen measure, linked to the map** (select in the list →
  fly to and highlight; select on the map → row highlighted), and **filtering by measure
  range**. Python has `g.pagerank().top(100)` and `m.highlight(...)`, so the analyst can
  do it in two languages, but not inside the map. For a region, a "top nodes by measure"
  list scoped to the selection is cheap (per-region top-k can be precomputed into tiles).
  Where: m5-06 scope (list in the inspection panel), m5-13 (range filter). Cost: small to
  medium. Test: task "find the three highest-betweenness nodes of community 4 and where
  they sit" timed via map only vs map + Python.
- Collapse/open a community with rankings recomputed for it matches the hierarchy
  navigation of the map; Everygraph's precomputed hierarchy replaces the granularity
  slider. Level.

**Safe claims and do-not-claim.** Safe: "SocialAction (Perer and Shneiderman 2006)
coupled ranked lists of network measures with a stable node-link view". Do not cite this
paper as evidence that the design works; it has none.

**Citation leads.** Seo and Shneiderman 2005 (rank-by-feature framework, HCE); Vizster
(Heer and boyd 2005); NetLens (Kang et al. 2006); TreePlus; Perer and Shneiderman 2008 IUI
(guided systematic exploration).

**Decision proposed.** experiment: a linked "top nodes by measure" list in the inspection
panel (m5-06), see perer-2008-statistics for the reason.
