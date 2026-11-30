---
id: borner-2018-metaphors
title: "Science map metaphors: a comparison of network versus hexmap-based visualizations"
authors: Katy Börner, Adam H. Simpson, Andreas Bueckle, Robert L. Goldstone
year: 2018
venue: Scientometrics 114(2), 409–426
doi: 10.1007/s11192-017-2596-3
record: crossref:10.1007/s11192-017-2596-3
fulltext: https://cns.iu.edu/docs/publications/2018-borner-scientometrics.pdf (group site; also PMC5959036)
local: /home/tux/graphlab/papers/r10-users/2018-borner-metaphors.pdf sha256:cbd77d304977efc0abfadf6d3f5e0e6405ce1039fea69c8f4a91602124e6704e
read: full
read_parts: [all sections, Figs. 1–13]
retrieved: 2026-11-30
area: r10-users
cites: [saket-2014-nodelinkgroup, saket-2015-recall]
cited_by: []
---
**Found via.** Web search for null results on map metaphors (OpenAlex and Semantic Scholar were
rate-limited; see searches-misreading.md). Added as a 2016–2026 addition: a failed attempt to
reproduce the map-recall benefit on a real, interactive map.

**Problem and contract.** Do people memorise and use a science map better as a hexagon
"landscape" (hexmap) than as the original node-link layout (UCSD map: 554 subdisciplines in 13
coloured disciplines)? Same positions as a start, same interactions.

**How it works.** 76 students from a psychology credit pool; 47 complete (26 hexmap, 21 network).
Spatial-ability test; 3 min to memorise a static screenshot, then drag 13 discipline labels to
their remembered places (score: correlation of relative distances); then interactive retrieval
tasks; questionnaire. t-test and χ².

**Results, with their conditions.**
- Memorisation (H3): no difference, t-test p = 0.49 (Fig. 13).
- Classifying the view as "network" or "map" (H2): 14/21 and 16/26 correct, χ² p = 0.953.
- Retrieval of metrics (H4): χ² p = 0.106; only 4 of 47 found the subdiscipline with the most
  new concepts.
- Labels near the display edges were placed best in both conditions (Figs. 11–12), consistent
  with edges as spatial anchors.
- Liking: 22 "not at all" (15 hexmap); ease: 34 of 47 "not easy at all" or "not very easy".

**Limits.** Small, unbalanced, many dropouts (29 of 76); a crude recall measure; only 13 labels;
the two maps differ in more than metaphor (hover labels, node-size encoding). A null result with
low power — it does not show equivalence.

**Takeaways for Everygraph.**
- *The map-recall benefit does not travel easily* from small synthetic tests
  (saket-2015-recall) to a real interactive map. Do not justify the map style by memory claims.
- *Novices struggle with any large map.* Most found the tasks hard; retrieval needed clicking
  and failed. Everygraph's search, breadcrumb and inspection panel matter more than the drawing
  style; m5-06 tasks should include a "find and report a number" task.
- *Edges of the display anchor memory.* Placement of the largest regions near the centre or edge
  will shape what people remember; minor.

**Safe claims and do-not-claim.** Safe: "a study of 47 students found no difference in memory or
retrieval between a network and a hexmap version of the same science map". Do not claim the two
are equivalent.

**Citation leads.** Skupin et al. 2013 (SOM science maps); Ghani & Elmqvist 2011.

**Decision proposed.** monitor (tempers saket-2015-recall).
