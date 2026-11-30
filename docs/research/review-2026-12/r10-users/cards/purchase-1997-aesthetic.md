---
id: purchase-1997-aesthetic
title: Which aesthetic has the greatest effect on human understanding?
authors: Helen C. Purchase
year: 1997
venue: Graph Drawing GD'97 (LNCS 1353), 248–261
doi: 10.1007/3-540-63938-1_67
record: openalex:W1521554751
fulltext: owner download, 2026-11-30
local: /home/tux/graphlab/papers/r10-users/1997-purchase-aesthetic.pdf sha256:c15fa9b38c03637511be33da644faf86abd49b71e731551be507708e0c7d80c7
read: full
read_parts: [§1–4, Figs. 1–3, result statistics (references skimmed)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [soni-2018-perception]
---
**Problem and contract.** Rank five layout aesthetics (edge crossings, bends, symmetry,
minimum angle, orthogonality) by their effect on how well people read a node-link drawing.

**How it works.** One graph of 16 nodes and 28 edges; ten drawings, a strong (+) and a
weak (−) version per aesthetic, the other four kept in a "neutral range" (Figs. 1–2). Three
relational tasks per drawing: shortest-path length, minimum node cut, minimum edge cut
between two highlighted nodes. 55 second-year computer-science students, online, within
subjects, random order and orientation, practice drawings first; time and errors.

**Results.** Crossings: significant for errors (F1,54 = 24.25) and time (F1,54 = 87.98);
c− took 139.8 s against 66.4 s for c+ (Fig. 3). Bends: errors yes, time only approaches
significance. Symmetry: time yes, errors no. Minimum angle and orthogonality: not
significant. Among the weak drawings, crossings differ from every other aesthetic in
errors (Tukey); no other pair differs.

**Limits.** One small graph and one drawing per level, so each comparison is also a
comparison of two particular pictures; "c−" still had a cross-less score of 0.88 (few
crossings); students; path and cut tasks only, not overview or group tasks.

**Takeaways for Everygraph.** Unchanged by the full read: little. Everygraph draws no full
edge set. Crossings matter where we draw edges: the selection's links, the local view and
the optional ribbons. There, fewer crossings is the one aesthetic with evidence; angle and
orthogonality rules would have none from this study. The layout-quality question belongs
to r4-maps.

**Safe claims and do-not-claim.** Safe: "on a 16-node graph and path/cut tasks, crossings
affected errors and time most; bends and symmetry less; angle and orthogonality not
significantly (Purchase 1997, n = 55)". Do not extend it to large graphs, overview tasks or
map-like views.

**Citation leads.** Purchase, Cohen, James 1996 (paper-based precursor); Purchase 2002
(metrics); Ware et al. 2002 (path tracing); Huang et al. (crossing angles).

**Decision proposed.** reject as a decision source (confirms existing guidance only).
