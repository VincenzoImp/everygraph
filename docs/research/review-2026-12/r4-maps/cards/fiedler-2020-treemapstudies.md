---
id: fiedler-2020-treemapstudies
title: "Survey on User Studies on the Effectiveness of Treemaps"
authors: Carolin Fiedler, Willy Scheibel, Daniel Limberger, Matthias Trapp, Jürgen Döllner
year: 2020
venue: VINCI 2020 (ACM)
doi: 10.1145/3430036.3430054
record: openalex doi:10.1145/3430036.3430054 (locations: ACM, Zenodo 10.5281/zenodo.24062276); semantic scholar (CC BY)
fulltext: https://zenodo.org/records/24062276/files/fiedler2020-effectiveness.pdf (authors' revised version 2026-11-08, CC BY)
local: /home/tux/graphlab/papers/r4-maps/round3/2020-fiedler-treemapstudies.pdf sha256:81d530cd69188a9e25282c149b7e5f4d0dfe3260af1df40e202995a097795d69
code: data set github.com/varg-dev/treemap-studies (not cloned)
read: full
read_parts: [§1–6, Figs. 1–2; Tables 1–3 read as far as the text extraction allows (symbols only, cells not legible)]
retrieved: 2026-11-30
area: r4-maps
cites: [kong-2010-treemapperception, auber-2013-gospermap, pang-2019-mapsvstreemaps]
cited_by: []
---
**Problem and contract.** Review 69 user studies on treemaps (1992–2018; 63 used for
results) and judge what can be generalized. "Treemap" here includes non-rectangular and
non-space-filling containment (child inside parent, not required to fill it, §3): nested
circles are in scope.

**How it works.** Classify each study (technique comparison, design element: layout,
visual variables, configuration; usability; meta), its tasks, data, participants and
statistics; summarize only statistically significant findings, re-verified against the
papers.

**Results.**
- Coverage: > 80 % of studies use rectangular treemaps; **one** study has circular
  treemaps (CropCircles, Wang & Parsia 2006) and **three** map-like ones; only three
  studies target layout. No study comparing nested circles with Voronoi or other
  polygonal cells is listed. Data from 5 to 200,000 nodes; three quarters lab studies;
  participants mostly computer-science students.
- Findings (authors warn they are "not intended for citation" without the originals):
  sunburst and icicle beat treemaps for tree-attribute tasks; icicle beats treemaps for
  counting and size; level and sibling tasks are hard with treemaps; nested and titlebar
  treemaps beat non-nested ones for structure tasks; rectangular treemaps are less
  effective but faster than map-like ones for relation tasks (Biuk-Aghai et al. 2017 =
  pang-2019's study family); circular treemaps "might" do better for structure extrema
  tasks; map-like treemaps give strong location recall; users lack a natural reading of
  containment without training (e.g. the size of inner nodes).
- Quality: half the studies state no hypothesis; conditions often not randomized;
  samples too small; claims "go far beyond the results"; no replication study on
  treemaps; visual and verbal metaphor often mismatch (containment shown, "level" asked).

**Limits.** A workshop-length survey; tables not machine-readable in our copy; the layout
studies are left as future work.

**Takeaways for Everygraph.**
- *Closes missing item M16.* The search for a study comparing nested discs with cells
  (synthesis § 10) now has its index: none exists up to 2018. The cells-vs-discs reading
  question rests on design arguments and the related studies already cited.
- *Supports the linked icicle* of the region tree (§ 4): structure tasks (level,
  sibling, relation) are where containment views are weakest; icicles do better.
- *Supports outlines at every zoom*: nested depictions beat non-nested ones for structure.
- *Caution for our own claims*: the field's evidence is weak; never claim the map is
  "easier to read" (synthesis § 11 already says so).
- *Wording*: describe the map with the containment metaphor ("inside"), not "level", in
  captions and tasks (Ziemkiewicz, via §4).

**Safe claims and do-not-claim.** Safe: "a 2020 survey of 69 treemap user studies lists
one study of circular and three of map-like treemaps, and finds little that generalizes".
Do not cite its one-line summaries as findings (the authors ask not to).

**Citation leads.** CropCircles (Wang & Parsia 2006, row 187 of the second graph);
Biuk-Aghai et al. 2017 (map-like vs treemaps); Ziemkiewicz & Kosara (visual/verbal
metaphor, refs 62–64); Johnson's thesis (offset and task, ref 24).

**Decision proposed.** close M16; keep the § 10 decision; add the metaphor wording rule
to the caption rules (m5-12).
