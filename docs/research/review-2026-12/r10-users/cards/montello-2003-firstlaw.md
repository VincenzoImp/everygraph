---
id: montello-2003-firstlaw
title: Testing the first law of cognitive geography on point-display spatializations
authors: Daniel R. Montello, Sara Irina Fabrikant, Marco Ruocco, Richard S. Middleton
year: 2003
venue: COSIT 2003 (LNCS 2825), 316–331
doi: 10.1007/978-3-540-39923-0_21
record: openalex:W2138469265
fulltext: https://user.geo.uzh.ch/sfabri/pubs/montello_etal_cosit03.pdf (author's site; the ZORA repository copy returns HTTP 401)
local: /home/tux/graphlab/papers/r10-users/2003-montello-firstlaw.pdf sha256:58bb1728e66eab184cad41daac86f5ae0d94dc11b11e48b9e70a9e854987995a
read: full
read_parts: [§1–4, Figs. 1–3]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [fabrikant-2006-regions, hograefer-2020-maplike]
---
**Problem and contract.** Do people who view a cloud of points that stand for documents judge
nearer points as more similar ("first law of cognitive geography"), and what besides distance
changes that judgment? No legend or instruction told them what distance means.

**How it works.** Two lab experiments with geography undergraduates (Exp. 1: n = 44; Exp. 2:
n = 48, none repeated). Projected displays of black points; three labelled A, 1, 2. Task: a
9-point scale, "A:1 much more similar" … "equally similar" … "A:2 much more similar" (5 =
neutral). Exp. 1: 10 point trials varying distance, a vertical/horizontal contrast and an
emergent cluster. Exp. 2: 16 trials; distance ratio A:2/A:1 of 1.0–3.0 with matched
orientation, emergent clusters, 1–4 intervening points; display size Small (≈20° visual angle)
or Large (≈37°) between subjects. Per-participant Pearson r between distance ratio and rating,
Fisher z averaged; one-sample t-tests against 5.0.

**Results, with their conditions.**
- Distance is read as similarity: mean per-person r = .43 in Exp. 1 (positive for 37 of 44;
  t(43) = 6.31) and .70 in Exp. 2 on the five pure-distance trials (37 of 48; t(45) = 6.06)
  (§2.2, §3.2). Ratings fell 4.9, 4.4, 3.7, 3.3, 3.4 as the ratio rose 1.0 → 3.0 — roughly
  linear, flat beyond 2.5 (§3.2).
- Display size changed the strength: r = .52 Small vs .83 Large, F(1,44) = 4.93, p < .05 (§3.2).
- Perceptual distortions pass into similarity: equal distances, one vertical — mean 4.4,
  t(43) = 2.21 (Fig. 2c).
- Emergent groups override distance. Two points inside a visible cluster were judged more
  similar than a closer pair outside it: 6.7 (Exp. 1, Fig. 2d, equal distances) and 6.4
  (Exp. 2, Fig. 3a, the in-cluster pair much farther apart); this held on all seven cluster
  trials of Exp. 2, even for sparse clusters (Fig. 3b). A line of ≥ 3 intervening points also
  bound the ends together (3.8 and 3.4; 1–2 points had no effect) (§3.2, Fig. 3c–d).
- Self-reports tracked behaviour only weakly (r = .32 Exp. 1; .16 n.s. Exp. 2) (§2.2, §3.2).

**Limits.** Students, simple synthetic displays of a few dozen points, no task consequence, no
time pressure, a relative judgment of one triple at a time. The network and region trials of
the same sessions are reported in fabrikant-2004-network and fabrikant-2006-regions. No
correction for many t-tests. Effects are large on the rating scale but the scale is abstract.

**Takeaways for Everygraph.**
- *The default reading of a bubbles map is "near = similar".* Viewers apply it without being
  told (§1 procedure: "no information was provided on how to judge similarity"). D17 states
  that distance between large regions carries little meaning (Spearman 0.03 between layout and
  hop distance on lj). So the map will be read in a way that the layout does not support at the
  top level. Where: m5-12. Cost: words. The cheap test is the one in this paper: triples of
  regions, rate "which pair is more related", compare with the coupling matrix.
- *Bigger screens strengthen the reading* (.52 → .83). A full-screen viewer and exported
  posters are the strong case; a caption is more needed there, not less.
- *Nesting is an "emergent cluster" made explicit.* Being inside the same bubble will dominate
  distance (see fabrikant-2006-regions). This is the reading Everygraph wants for real
  communities, and the wrong one for artefact regions ("aggregate", "subcommunity").

**Safe claims and do-not-claim.** Safe: "untrained viewers read nearer points as more similar,
and visible groupings override distance". Do not claim this for expert analysts or for
interactive maps; neither was tested.

**Citation leads.** Fabrikant & Montello 2008 IJGIS (effect of instructions on distance and
similarity judgments) — directly tests whether telling people what distance means changes the
reading; PDF on the author site is password-protected; in missing file.

**Decision proposed.** adopt (evidence for the m5-12 caption and for testing it).
