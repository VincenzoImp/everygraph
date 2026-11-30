---
id: pienta-2018-vigor
title: "VIGOR: interactive visual exploration of graph query results"
authors: Robert Pienta, Fred Hohman, Alex Endert, Acar Tamersoy, Kevin Roundy, Chris Gates, Shamkant Navathe, Duen Horng Chau
year: 2018
venue: IEEE VAST 2017 (TVCG 24(1), 215–225)
doi: 10.1109/TVCG.2017.2744898
record: crossref:10.1109/tvcg.2017.2744898
fulltext: https://poloclub.github.io/polochau/papers/17-vast-vigor.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2018-pienta-vigor.pdf sha256:b6ceb1d4be30f63a6cccea08f1290aa56fcfcd85079dcc697c47fe575bed3eb7
read: full
read_parts: [abstract, §1–8, Fig. 1–14]
retrieved: 2026-11-30
area: r10-users
cites: [pienta-2015-sensemaking]
cited_by: []
---
**Problem and contract.** Graph databases return subgraph matches as long tables or lists
(Neo4j, VISAGE; Fig. 2). The analyst must find groups and repeated nodes by hand. VIGOR
helps make sense of a *set* of exact query results.

**How it works.** Four linked views (Fig. 1): an Exemplar View (the query drawn as a graph;
click a query node to pick a value from a searchable drop-down with live counts, to narrow
or relax); a Fusion Graph (all matches merged into one induced graph); a Subgraph
Embedding (each match is a point: degree, egonet edges, egonet neighbours, clustering
coefficient and node attributes, summarized per feature by mean, variance, skew and
kurtosis, reduced by PCA by default, clustered by OPTICS; users lasso their own clusters);
a Feature Explorer (attribute distributions per cluster, compared side by side). Neo4j
back end; PCA first, slower reductions in the background (§4.2).

**Results, with their conditions.**
- Within-subjects study, 12 participants (11 master's, 1 undergraduate, computing majors,
  paid $10, about 70 min), VIGOR vs Neo4j's browser, two task sets of 4 tasks, Latin
  square, queries given (no query writing), 5 min per task (§5.1).
- Time: software effect significant for each task, e.g. task 2 F(1,11) = 41.02,
  p < 0.0001 (§5.1.3). Errors: significant only for tasks 3 and 4 (F(1,11) = 12.27 and
  19.6). Means are shown only as bars in Fig. 10; the text gives no seconds.
- Likert: VIGOR preferred on all 7 aspects (Fig. 11); authors note this is "a common
  experimental effect".
- Think-aloud (not timed): 4 of 12 had trouble with the lasso at first; 2 of 12 failed
  objective 1; in objective 2, 3 of 12 found no explanation for outliers (§5.1.4).
- Participants' feedback on Neo4j: edge auto-complete added edges not in the query, and
  the force layout moved under dragging (§5.1.5).
- A case study with three Symantec researchers (co-authors) on a security-incident graph
  (§5.2): narratives.

**Limits.** Students, not analysts; familiarity with graph querying 1.58/7. Query writing
excluded. Baseline is a database browser, not a graph-analysis tool. Several numbers
disagree inside the paper: DBLP is 59,655 authors … 1,634,742 relations in §2 but 115,989
nodes and 1,543,792 edges in §5; the security graph has 384,172 edges in §5 and 384,182 in
§5.2; tasks "increased in difficulty from 1 through 5" but there are 4. Effect sizes are
not given; "VIGOR is significantly faster across all tasks" covers only time.

**Takeaways for Everygraph.**
- Pattern that held up with users: a picture of the result set *plus* live counts for each
  choice ("does an author node match 3 authors or 3,000?", §3.1). Everygraph's map selection
  returns a table (`m.selection.nodes()`), and filters print counts; the viewer search could
  show "N matches" before fly-to. Level-ish.
- Stable layout under interaction was a named Neo4j failure; Everygraph's fixed map is on
  the right side.
- Not for 0.1: subgraph queries are a non-goal (api-sketch § 8, no query language). If GQL
  arrives (#110), results should not be shown as a flat list only; a merged "fusion" view
  plus per-result summary is the tested pattern. Note in #110.

**Safe claims and do-not-claim.** Safe: "12 students answered query-result tasks faster
with VIGOR than with the Neo4j browser (Pienta et al. 2018)". Do not claim analysts were
tested or that the embedding was shown to help (it had no comparison condition).

**Citation leads.** VISAGE (Pienta et al. AVI 2016, query construction); Graphite (Chau et
al. 2008); g-Miner (Cao et al.); NetSimile; Russell et al. 1993 cost structure of
sensemaking.

**Decision proposed.** monitor (relevant when a query language enters the plan).
