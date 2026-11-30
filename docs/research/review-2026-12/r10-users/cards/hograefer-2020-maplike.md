---
id: hograefer-2020-maplike
title: The state of the art in map-like visualization
authors: Marius Hogräfer, Magnus Heitzler, Hans-Jörg Schulz
year: 2020
venue: Computer Graphics Forum 39(3), 647–674 (EuroVis 2020 STAR)
doi: 10.1111/cgf.14031
record: openalex:W3042697744
fulltext: https://diglib.eg.org/bitstreams/d20b2905-26dd-45b6-bf26-9fbcb4a1ac3c/download (Eurographics Digital Library)
local: /home/tux/graphlab/papers/r10-users/2020-hograefer-maplike.pdf sha256:8e35dc853d64c1f3218dc8ae0313e4c972cbedc97061b590d50eb32aef041e77
read: partial
read_parts: [abstract, §1, §3.1 intro and §3.1.1, §4.1 (tasks, assessing distances, tracing paths), §5.2 excerpt, §5.3 (evaluating map-like visualization), §6]
retrieved: 2026-11-30
area: r10-users
cites: [montello-2003-firstlaw, fabrikant-2004-network, fabrikant-2006-regions, wattenberg-2016-tsne]
cited_by: []
---
**Scope note.** r4-maps has no card for this work (checked 2026-11-30). Read only for what it
says about the map metaphor's effect on users, per the brief; the classification of techniques
is r4-maps' ground.

**Problem and contract.** A survey and classification of "map-like" visualizations: imitation
(abstract data made to look like a map) and schematization (maps simplified toward diagrams),
each over point, line, area and field elements.

**How it works.** Literature survey plus an interview study on what makes something "map-like"
(§2, not read in detail).

**Results, with their conditions (user-effect parts only).**
- Map-likeness is used to borrow map-reading skills, mainly "people's ability to interpret
  spatial relations between map elements as a measure of similarity" (§1); imitation therefore
  requires positions with a meaningful distance (§3.1).
- "Every technique introduces errors into the final image"; the survey suggests encoding the true
  data distance explicitly next to spatial proximity (§4.1.3, citing Skupin 2002).
- Evidence on user benefit is thin and mixed: Tory et al. found area-based imitation worse than
  points for some tasks and density plots hindering recall (§5.3); Alper et al. found a grid
  overlay gave no significant improvement (§5.2). "Structured, generalizable evaluations of
  map-like visualizations are still lacking … unclear … from what point it may in fact be
  detrimental" (§5.3).
- Risk named in §6: "driving the map imitation too far … could also lead the user to draw false
  conclusions based on misinterpretations of the map symbolism".

**Limits.** Survey; the user-effect evidence is cited, not assessed; I did not read §3.1.2–§3.2
or the interview study.

**Takeaways for Everygraph.**
- *The more map-like the view, the more map rules users apply* — including "near = related" and
  "same colour = same kind". Cells are more map-like than Bubbles. This is a better argument for
  keeping Bubbles as default than the shared-border one (see fabrikant-2006-regions).
- *Explicit encoding of true relation beside position* is exactly the Connections matrix and the
  outline tick; the survey supports keeping them one click away.

**Safe claims and do-not-claim.** Safe: "a 2020 survey found no structured evaluation showing
when map-likeness helps or harms". Do not cite as evidence of a specific effect.

**Citation leads.** Tory, Sprague, Wu, So, Munzner 2007 (points vs landscapes, InfoVis);
Tory, Swindells, Dreezer 2009 (dot vs landscape spatializations and visual memory, TVCG);
Alper et al. 2014 (grid for node-link navigation); Skupin 2002 (explicit distance encoding).

**Decision proposed.** monitor.
