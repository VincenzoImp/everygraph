---
id: jianu-2014-groups
title: How to display group information on node-link diagrams: an evaluation
authors: Radu Jianu, Adrian Rusu, Yifan Hu, Douglas Taggart
year: 2014
venue: IEEE TVCG 20(11), 1530–1541
doi: 10.1109/TVCG.2014.2315995
record: crossref:10.1109/TVCG.2014.2315995
fulltext: https://openaccess.city.ac.uk/id/eprint/15379/1/paper_TVCG2014_groupinfo.pdf (accepted version, City Research Online)
local: /home/tux/graphlab/papers/r10-users/2014-jianu-groups.pdf sha256:77b22cdb91f1c6513d4cfb020dcee9a064e1559eebdf3d9181a9cdc4bd881140
read: full
read_parts: [§1–6, Table 1, Figs. 1–6]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [saket-2014-nodelinkgroup, saket-2015-recall]
---
**Problem and contract.** Which of four ways to show non-overlapping groups on a node-link
diagram — coloured nodes, GMap (filled map-like regions with labels), BubbleSets, LineSets —
supports group, network and memory tasks?

**How it works.** Online, between subjects, Amazon Mechanical Turk, 788 unique users; ~30 per
technique for group tasks, ~60–70 for network, mixed and memory tasks (Table 1). One
book-recommendation network of ~850 nodes, 26 clustered groups, one neato layout, same colours
and labels in all conditions; tiled as a Google Maps view with search. Ten task types with short
fixed time limits (2 s to 45 s), so accuracy mixes speed and correctness. Kruskal–Wallis,
Mann–Whitney with Bonferroni. Four-person informal eye tracking.

**Results, with their conditions.**
- Group membership: BubbleSets best overall (e.g. Task 2, 7 s: vs coloured nodes p < 0.001,
  r = 0.54) (Table 1). GMap was best when the two nodes were in well-separated or adjacent groups
  of similar colour, and worst when one group was split into islands (Fig. 5, p < 0.001).
- Relative group size (Task 4): differences significant (H(3) = 28.67), GMap vs BubbleSets
  r = 0.58 (Table 1).
- Network tasks: adding any group encoding cost about 25 % accuracy in path tracing (Task 6)
  (§4.2). LineSets users read "visited by the same curve" as "connected" and picked wrong
  neighbours (Tasks 5, 7).
- Memory (Task 10, relocate a node after ~5 min): GMap best, but re-running GMap without labels
  dropped retrieval from about 0.23 to 0.1, the level of the others (§4.3). Labels, not the map
  look, carried memory.
- A hand-edited GMap that linked islands of the same group beat BubbleSets on fast membership
  (Fig. 6).

**Limits.** One dataset and one layout; no attention checks (authors admit); very short time
limits; approximate participant counts; the GMap-without-labels rerun is a post-hoc second
session.

**Takeaways for Everygraph.**
- *Encodings get read as relations they do not mean.* LineSets' curve was read as edges. In
  Everygraph the planned outline tick "towards its strongest partner" and the strongest-links
  ribbons are candidates for the same misreading (tick read as an edge to the nearest bubble in
  that direction). Where: Connections design. Test: ask "which region is this one linked to?"
  with the tick only.
- *Labels make maps memorable, not the map style.* For recall, region names matter more than
  Bubbles vs Cells. Everygraph names regions and keys unnamed ones (`#3`), which is the right
  lever.
- *Disconnected pieces of one group confuse.* Bubbles never split a region; Cells derived from a
  layout could. Keep regions contiguous in any Cells view.

**Safe claims and do-not-claim.** Safe: "group overlays cost about a quarter of path-tracing
accuracy; map labels, not the map look, explained better recall". Do not claim GMap is generally
best or worst.

**Citation leads.** Gansner, Hu, Kobourov GMap; Collins BubbleSets; Alper LineSets.

**Decision proposed.** adopt (test the outline tick for edge misreading; keep regions
contiguous; keep labels).
