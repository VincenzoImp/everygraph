---
id: blythe-1996-layout
title: The effect of graph layout on inference from social network data
authors: Jim Blythe, Cathleen McGrath, David Krackhardt
year: 1996
venue: Graph Drawing GD'95 (LNCS 1027), 40–51
doi: 10.1007/BFb0021789
record: crossref:10.1007/BFb0021789
fulltext: owner download, 2026-11-30
local: /home/tux/graphlab/papers/r10-users/1996-blythe-layout.pdf sha256:346ecd8d139b8f7316199b9506c6a5d465f037b16da438898a76618d69a3fe04
read: full
read_parts: [§1–4, Tables 1–5, Figs. 1–4]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Note on the id given in the brief.** The DOI in the brief (10.1007/BFb0021784) resolves to
a different chapter: Agarwal, Aronov, Pach, Pollack, Sharir, "Quasi-planar graphs have a
linear number of edges" (GD'95), a combinatorial-geometry result with no bearing on this
area. The owner downloaded it too; it was checked (title, abstract) and not carded. The
correct DOI, from Crossref, is 10.1007/BFb0021789.

**Problem and contract.** Conference precursor of mcgrath-1997-spatial: does the layout of
one fixed social network change what viewers infer about prominence, bridging and the
number of groups?

**How it works.** 80 graduate students who had just finished an organisational-theory
course; one symmetric graph of 12 actors and 24 ties, density 36 %, four cliques; five
hand-made drawings (drawing 5 a circle); each student rated five focal nodes on 1–7 scales
in three of the five drawings (incomplete balanced Latin square) and wrote a group count.

**Results.** Mean-centred prominence and bridging scores change with the drawing for each
focal node (ANOVA, F from 2.42 to 6.99; Tables 2–3). OLS over 1,127 observations:
prominence rises with degree and **falls with distance from the drawing's centre**; bridging
rises with betweenness and falls with the node's mean "betweenness angle" (both p < .001).
"While the ordering of prominence and importance as a bridge does not change across
drawings, the relative values ... do change" (§ 3). Group counts differ by drawing; the
circle gives a much flatter distribution (Kolmogorov–Smirnov, Table 5); a two-clump drawing
was not read as two groups by many.

**Limits.** One 12-node graph, hand-made drawings, trained students; Likert ratings, not
decisions. The journal version (mcgrath-1997-spatial) has the full models and the error
analysis.

**Takeaways for Everygraph.** None beyond mcgrath-1997-spatial; the full read confirms it.
One nuance for wording: in this paper the *mean* rank order of the focal nodes held across
drawings; the misreadings are in individual judgments and in relative values (the journal's
error tables). So the claim stays "position changes judged centrality", not "position
reverses the average ranking".

**Safe claims and do-not-claim.** Safe: "with structure held fixed, distance from the
drawing's centre lowered judged prominence (Blythe et al. 1996, n = 80, 12-node graph)".
Do not claim the average ranking flips.

**Citation leads.** None new.

**Decision proposed.** adopt as a confirming source for mcgrath-1997-spatial.
