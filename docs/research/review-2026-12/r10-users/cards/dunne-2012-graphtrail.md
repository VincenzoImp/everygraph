---
id: dunne-2012-graphtrail
title: "GraphTrail: Analyzing Large Multivariate, Heterogeneous Networks while Supporting Exploration History"
authors: Cody Dunne, Nathalie Henry Riche, Bongshin Lee, Ronald Metoyer, George Robertson
year: 2012
venue: CHI 2012
doi: 10.1145/2207676.2208293
record: crossref:10.1145/2207676.2208293
fulltext: https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/graphtrail_chi2012.pdf (Microsoft Research copy)
local: /home/tux/graphlab/papers/r10-users/2012-dunne-graphtrail.pdf sha256:25e2bb5322cc3385296eede760d536617ba4c6c98b58028153eb835b08606aff
read: full
read_parts: [abstract, introduction, related work, system (aggregates, pivoting, history), field study, lab study, discussion and limitations]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Analysts of multivariate, heterogeneous networks (many node and
edge types) need overviews by attribute, a way to move between related sets, and a
record of how they got to a finding, for themselves and for colleagues.

**How it works.** Each chart is an aggregate of nodes or edges by an attribute (bar,
hybrid bar, matrix). Dragging a bar onto the canvas makes a new chart of that subset;
"pivoting" moves from a set of nodes to the nodes linked to them (many-to-many). Every
chart stays on a free canvas where the user places it; parent links and tooltips show the
operation that made it. The history is the workspace itself: no separate history panel,
no extra effort to keep it.

**Results, with their conditions.**
- Field study, 3 months, 6 archaeologists (3 active), 12,838 nodes of 24 types and 18,927
  edges of 35 types. Before, they used Cytoscape and split the data into many files, one
  network per artifact type, which delayed questions "on the spot". With GraphTrail they
  queried on the fly; one pattern seen in Cytoscape turned out to be a data error. They
  still used Cytoscape node-link pictures to *report* findings.
- Reading history: the analyst explained his own past session from the spatial layout and
  chart content, not from the recorded operations; for a colleague's session the layout
  "does not make sense at all", and he needed the recorded operations and parent links.
- Lab study, 10 HCI researchers, CHI papers data (about 10K nodes, 20K edges): in about 30
  minutes all found the findings NetLens reported; pivoting took about half the session to
  understand; reading two analyses made by others, 3 of 10 made all expected findings and
  the rest about 90%.
- Users made 20–30 charts per analysis and started a new file per question.

**Limits.** Qualitative studies, no baseline condition, small samples; graphs of about
10^4 nodes; history layout cost grows with size.

**Takeaways for Everygraph.**
- The workflow "overview by attribute → subset → linked set → compare" with every step
  kept is what these analysts did; Everygraph splits it between Python (tables, filters,
  `subgraph`) and the viewer (regions, selection), and keeps no history in either. The
  Python side has a history for free (the notebook); the viewer has only URL state (m5-06).
  A minimal gain: make each viewer state that the user reaches (selection, region, colour
  mode) a URL, and add a "copy as code" for the current selection (`g.subgraph(...)` or
  the node list call), so the viewer's steps can be replayed in the notebook. Where: m5-06,
  m5-10. Cost: small. Test: replay a five-step viewer session from the copied code and
  compare the selected node sets.
- History is read differently by its author and by others: for sharing, the recorded
  operations matter more than the layout. A shared `.egmap` with a session should carry the
  operations, not only the final view.
- Node-link pictures remained the reporting medium: PNG/SVG export with caption (m5-06) is
  a real need.

**Safe claims and do-not-claim.** Safe: "analysts used an attribute-aggregate network tool
with in-workspace history to explore and to read colleagues' analyses (Dunne et al. 2012,
qualitative)". Do not claim the history design improved accuracy: no comparison.

**Citation leads.** NetLens, FacetLens; Heer et al. 2008 graphical histories; Shrinivasan &
van Wijk 2008; Data Mountain (Robertson 1998); Jacob's Ladder (graph pivots, arXiv
1810.03019).

**Decision proposed.** experiment (copy-as-code from the viewer; URL per state), defer
in-viewer history.
