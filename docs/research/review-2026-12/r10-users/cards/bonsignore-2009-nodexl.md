---
id: bonsignore-2009-nodexl
title: "First steps to NetViz Nirvana: evaluating social network analysis with NodeXL"
authors: Elizabeth M. Bonsignore, Cody Dunne, Dana Rotman, Marc Smith, Tony Capone, Derek L. Hansen, Ben Shneiderman
year: 2009
venue: 2009 International Conference on Computational Science and Engineering (SIN'09), 332–339
doi: 10.1109/CSE.2009.120
record: crossref:10.1109/cse.2009.120
fulltext: https://www.cs.umd.edu/users/ben/papers/Bonsignore2009First.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2009-bonsignore-nodexl.pdf sha256:1b7e221cf7e4af9e9d13f237e602ee58a1684445ff533a117cfa029b073a9311
read: full
read_parts: [abstract, §I–VI, Fig. 1–5]
retrieved: 2026-11-30
area: r10-users
cites: [perer-2008-statistics, lee-2006-graphtasks, shneiderman-2006-mils]
cited_by: []
---
**Problem and contract.** Can novices learn SNA with a tool that puts metrics and a graph
side by side in a spreadsheet (NodeXL in Excel 2007), and what blocks them?

**How it works.** Two qualitative studies, MILC-inspired.
- IS group: 15 information-science graduate students in a 5-week seminar; almost none knew
  SNA; lab tutorial from the authors' draft textbook; 3 assignments (first on a given
  dataset, then their own); one 1-hour contextual-inquiry session each; diaries; pre- and
  post-surveys (§II-A).
- CS group: 6 computer-science students with network-visualization background; one
  90-minute session each: tutorial, then 30–45 min on a dataset of their choice to find a
  social role, a subgroup and one more thing of interest; observed and surveyed (§II-B).
- Students were taught the four "NetViz Nirvana" goals: every node visible, every degree
  countable, every edge followable, clusters and outliers identifiable (§III).

**Results, with their conditions.** Counts, no statistics:
- CS users: 16 praises over 10 aspects; 96 criticisms and feature requests over 37 areas;
  11 raised by ≥ 2 participants, 2 by ≥ 3 (§IV).
- Top complaint: the tool was not responsive at all times; 3 of 6 wanted a progress
  indicator with stop or pause during layout; linked selection between sheet and graph
  slowed 2 users on large data; one wanted live updating off, 3 liked it on (§IV).
- Wanted: context-menu actions on the graph, simpler ribbon, shortcuts; aggregation of
  duplicate edges by sum, median or mean, not only count (2 users); vector and PNG export.
- All participants rated NodeXL above their current SNA software except one, who rated it
  equal (§IV). The paper does not say whether this is the 6 CS users or all 21.
- "Connect" (sheet ↔ graph linking both ways) was the most-cited useful feature; the graph
  had no automatic legend, so most students drew their own (§V-A, Fig. 3).
- No undo and no history; crashes made students "start over"; students kept many saved
  copies as a workaround (§V-A, §V-B).
- Learning: Excel skill was the main barrier (8 IS users said lack of formula skill held
  them back); 9 of 12 IS users said the step from small sparse to large dense networks was
  too steep and quick; CS users asked for a series of small tasks with set goals. The
  one-click "Calculate Metrics" hid what the metrics mean (§V-B).
- After the study, CS users ranked next features: better layouts, then clustering or
  grouping, then more metrics; all ranked 3D last (§VI).

**Limits.** Students, not working analysts. Author-run evaluation of the authors' tool.
The abstract says 21 students (15 + 6) but §V reports "12 IS users" with no account of the
3 missing. No task success or time measured. Praise and criticism counts are not
normalized by how long each group used the tool. Graph sizes are not reported.

**Takeaways for Everygraph.**
- Level or ahead: plan card, progress with phases and Ctrl-C resume (story 9) answer the
  top complaint; `duplicates="sum"` gives count, sum and first/last time (§7 of
  api-sketch: min/max have no name in 0.1, median none — the same request NodeXL users
  made); the legend and SVG/PNG export are in m5-06 scope.
- Gap: **undo/back and a history of the exploration** are not in m5-06. URL state makes
  the browser's Back button a free undo for position, zoom, selection and colour mode, but
  only if every change writes a history entry (pushState) rather than replacing it. State
  this in m5-06: "Back returns to the previous view". Cost: small. Test: in Playwright,
  select, colour, zoom; press Back three times; the view must match each earlier URL.
- Gap for novices (m7-10): tutorials should grow from small sparse graphs to large dense
  ones in steps and give small tasks with set goals; this matches m7-10's "small enough
  for a laptop" plus "scale it up", but should be an explicit order. A metric computed in
  one call should be explained where it is printed (what PageRank means) — the notebook
  card is the place.

**Safe claims and do-not-claim.** Safe: "students learning SNA with NodeXL valued linked
statistics and graph views, and were held back by missing undo, missing legends and a
steep jump to large dense networks (Bonsignore et al. 2009, qualitative, 21 students)".
Do not claim NodeXL was shown easier to learn than other tools.

**Citation leads.** Hansen, Shneiderman, Smith, *Analyzing Social Media Networks with
NodeXL* (2010); Hansen et al. 2009 "Do you know the way to SNA?" (process model); Dunne
and Shneiderman 2009 readability metrics (HCIL-2009-13); Yi et al. 2007 interaction
categories.

**Decision proposed.** adopt (small): "Back returns to the previous view" in m5-06;
ordered small-to-large tutorials in m7-10.
