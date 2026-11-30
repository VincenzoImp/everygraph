---
id: pretorius-2014-mvntasks
title: Tasks for multivariate network analysis
authors: A. Johannes Pretorius, Helen C. Purchase, John T. Stasko
year: 2014
venue: Multivariate Network Visualization (Dagstuhl seminar 13201), LNCS 8380, Springer, pp. 77–95
doi: 10.1007/978-3-319-06793-3_5
record: openalex:W2126572159
fulltext: https://eprints.whiterose.ac.uk/80919/1/chapter3-tasks-v7.0.pdf (accepted version, White Rose repository)
local: /home/tux/graphlab/papers/r10-users/2014-pretorius-tasks.pdf sha256:ab90c7871183eca94bd6e2e3a78ebb95242427704f255475eb870f7f0be9deef
read: full
read_parts: [§1–5, all task tables]
retrieved: 2026-11-30
area: r10-users
cites: [lee-2006-graphtasks, amar-2005-lowlevel, brehmer-2013-typology]
cited_by: []
---
**Problem and contract.** A book chapter that restates graph tasks for networks whose
nodes and links carry many attributes. Entities: nodes, links, paths, networks; derived
entities: clusters (structure) and groups (attributes) (§2). It is a literature synthesis;
the authors say they "have not evaluated the suitability of our framework" (§5).

**How it works.** General tasks from Valiati et al.: operational (visualise, configure),
analytical (identify, determine, relocate, compare), cognitive (infer) (§3.1). Network
tasks generalise Lee et al. to links and derived entities (§3.2): structure-based
(adjacency, accessibility incl. "distance less than n", common connection, connectivity:
shortest path, clusters, components, bridges/articulation points), attribute-based (nodes,
links incl. extreme link value), browsing (follow path, revisit), and "estimation" tasks
in place of Lee's "overview". Estimation splits into understanding (clusters, common
attributes of nodes, common attributes of links, domain of node and link attributes) and
comparison (trends between time slices; causation, which "requires external knowledge").

**Results, with their conditions.** None empirical. The key argument (§3.2): estimation
tasks give approximate answers "unless the entire network is systematically and
algorithmically analysed"; with external support (memory, algorithms) they become exact.

**Limits.** No users. Examples are toy social networks. Presentation and communication
are declared out of scope (§1). Interaction methods are folded into "configure".

**Takeaways for Everygraph.**
- The estimation argument is a direct case for our "exact numbers" promise: the tasks
  people do by eye on a hairball (how big, how many clusters, which nodes share an
  attribute) are the ones a map with exact counts and algorithmic communities turns from
  estimates into answers. Use it in the m5-12 docs page as the reason the map shows exact
  counts and labels its derived regions. Cost: a paragraph.
- Domain tasks ("identify all attributes and their values", nodes and links): CLI `info`
  and `g.columns` list columns; no surface lists the values or their distribution, and
  node columns exist only if a format supplies them (`docs/api-sketch.md` § 7, #183). A
  per-column summary in `info` (type, distinct count, range) would cover them; issue
  m6-09-api-gaps. Test: `everygraph info` on transfers.parquet answers "which columns and
  which values" without Python.
- Comparison over time (trends between slices): `window` makes each slice; nothing
  compares two slices (activity series #94 not in 0.1). Causation needs external data:
  story 6 joins are the route; nothing in the viewer carries it.
- Revisit is named as important for exploration; our viewer has URL state but no visit
  list. Low cost (browser history per state change) if m5-06 pushes states.

**Safe claims and do-not-claim.** Safe: "network tasks include estimation tasks that are
exact only with algorithmic support (Pretorius et al. 2014)". Do not cite it as evidence
of user behaviour.

**Citation leads.** Valiati et al. BELIV'06; Ahn, Plaisant, Shneiderman 2012/2014 temporal
network tasks; the same book's chapter on temporal multivariate networks.

**Decision proposed.** adopt (the estimation argument for docs; the domain-task gap to
m6-09).
