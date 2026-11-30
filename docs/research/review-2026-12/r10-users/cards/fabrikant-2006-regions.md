---
id: fabrikant-2006-regions
title: The distance-similarity metaphor in region-display spatializations
authors: Sara Irina Fabrikant, Daniel R. Montello, David M. Mark
year: 2006
venue: IEEE Computer Graphics and Applications 26(4), 34–44
doi: 10.1109/MCG.2006.90
record: openalex:W2107344515
fulltext: https://user.geo.uzh.ch/sfabri/pubs/fabrikant_etal_cga06.pdf (author's site; ZORA copy returns HTTP 401)
local: /home/tux/graphlab/papers/r10-users/2006-fabrikant-regions.pdf sha256:bf275b665521ddd69ef26fb5cbee8f86ce6be7601c69f3c74322de1a53e6cedf
read: full
read_parts: [all pages: sidebar, Exp. 1, Exp. 2, Figs. 2–5, design implications, conclusion]
retrieved: 2026-11-30
area: r10-users
cites: [montello-2003-firstlaw, fabrikant-2004-network]
cited_by: [hograefer-2020-maplike]
---
**Problem and contract.** In a map of documents drawn as points inside regions (a treemap-like
"region display"), how do viewers combine distance, region membership and region colour when
judging similarity? Motivating example: a treemap where unrelated categories share a hue (Fig. 1).

**How it works.** Same paradigm and participants as montello-2003-firstlaw. Exp. 1: 44
students, 10 black-and-white region trials (planar polygons, black borders). Exp. 2: 48
students, 78 region trials: 10 black-and-white, 68 coloured; coloured trials with or without
borders; "unclassed" hues (one per region) or "classed" hues (four hues, adjacent regions
always different, so non-adjacent regions repeat a hue — the political-map rule). Trials grouped
into subsets by how distance and region relations agree or conflict; t-tests against 5.0
(ratings > 5 = the region/hue relation wins).

**Results, with their conditions.**
- Same region, equal distance: region decides (Exp. 1: 6.1, t(43) = 4.89; Exp. 2 B/W: 6.6;
  bordered unclassed colour: 7.3) (Exp. 1 subset 2; Exp. 2 subset 2).
- Region against distance (the farther point shares A's region): Exp. 1 5.6 n.s. — region
  weakened distance; Exp. 2 6.5 and coloured 6.7 — region cancelled distance (subset 1).
- Colour fill strengthened the region effect (B/W vs unclassed colour, subsets 2 and 3:
  t(46) = 3.05 and 3.63) and weakened the distance effect across boundaries (t(46) = 4.77).
- Borders did not matter: no main effect of border presence on coloured displays
  (F(1,47) = 1.92 unclassed; F(1,47) = 0.22 classed).
- **Same hue reads as related.** All three points in different regions, equal distance, one
  region shares A's hue: 6.8 (t(47) = 8.51, Fig. 5a). The same-hue region was preferred even when
  the other point was closer: 5.7 (t(47) = 2.80, four trials, Fig. 5b); several participants
  still followed distance.
- **Adjacency between regions was not read as relation.** Equal distance, neither point in A's
  region, one in the neighbouring region and one a region farther: 5.2, n.s. (Exp. 1 subset 6,
  two trials, Fig. 3f). Distance across boundaries still mattered when membership was equal
  (Exp. 1: 4.4; Exp. 2 B/W: 3.9, five trials).
- Display size had no effect on region displays (Exp. 2, "Display scale").

**Limits.** Students; small synthetic displays; one relative judgment; the adjacency result
rests on two trials in one experiment and was not repeated in Exp. 2. No correction for the
many t-tests. "Similarity" of documents is a proxy for "relatedness" of communities.

**Takeaways for Everygraph.**
- *Five reused region colours will be read as relatedness.* The approved style colours regions
  with "five colours, reused where regions do not touch" (`design/DECISIONS.md`, 2026-11-25;
  style README). That is the "classed hue" condition here: two unrelated, non-touching regions
  in the same colour were judged more related, even against distance (6.8; 5.7). The authors'
  own redesign advice for this case: distinct hues for the top-level categories and
  saturation/value for depth (design implications). Where: a design decision in
  `design/DECISIONS.md` and m5-12. Options: (a) hue = top-level ancestor only, distinct within
  the view, with lightness for depth; (b) keep five colours but make them carry no meaning and
  say so in the caption (weaker: the effect appeared without any instruction about colour);
  (c) neutral fill, colour only on demand. Cost: palette work; the five-colour rule exists
  because a view can show more siblings than distinguishable hues, so (a) needs a cap plus a
  neutral "other". Test: triads of same-hue non-adjacent vs different-hue regions in the
  viewer, n ≈ 20, rate relatedness.
- *The "shared border looks related" worry in V2 is not supported by this evidence.* The only
  test of adjacency between regions found no effect (5.2, n.s., two trials). What this study does
  show for Cells is that distance across borders and hue still drive judgments. The V2 argument
  against Cells should rest on approximate area and one-hue-deep-inside, not on borders, until a
  direct test exists.
- *Nesting will be read as similarity, strongly.* Good for real communities; misleading for
  hatched artefact regions ("aggregate", "subcommunity"): hatching is a texture cue, and this
  study suggests region membership dominates whatever the fill. Where: m5-12; the caption and
  the "About" panel must name artefact regions in words.

**Safe claims and do-not-claim.** Safe: "in region displays, membership and shared hue
dominated distance in similarity judgments; borders made no difference; neighbouring regions
were not judged more similar in the one test made". Do not claim: "users never read adjacency
as relation" (two trials, students).

**Citation leads.** fabrikant-2004-network (read); Fabrikant & Montello 2008 IJGIS
(instructions; missing); Fabrikant & Skupin 2005 "Cognitively plausible information
visualization".

**Decision proposed.** adopt — change the region-colour rule (experiment first with the triad
test) and correct the V2 rationale for Cells.
