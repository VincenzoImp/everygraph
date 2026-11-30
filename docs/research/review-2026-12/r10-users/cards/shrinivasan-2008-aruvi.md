---
id: shrinivasan-2008-aruvi
title: "Supporting the analytical reasoning process in information visualization"
authors: Yedendra Babu Shrinivasan, Jarke J. van Wijk
year: 2008
venue: CHI 2008, pp. 1237–1246
doi: 10.1145/1357054.1357247
record: crossref:10.1145/1357054.1357247
fulltext: https://www.cs.tufts.edu/comp/250VA/papers/shrinivasan2010supporting.pdf (institutional course copy)
local: /home/tux/graphlab/papers/r10-users/2008-shrinivasan-aruvi.pdf sha256:09d589f2647551d705e85ad5323d26117a0948233e67b3bb6aa49b931bf801d9
read: full
read_parts: [all sections (unnumbered: Introduction, Analytical reasoning, Related work, Approach, Prototype, Use case, User study, Discussion, Conclusion, Future work), Fig. 1–9 captions, references]
retrieved: 2026-11-30
area: r10-users
cites: [callahan-2006-vistrails]
cited_by: [ragan-2016-provenance, gratzl-2016-clue, xu-2020-provenancesurvey]
---
**Problem and contract.** Visualization tools support foraging but leave reasoning in the
analyst's head. The paper proposes three linked views: a *data view* (the visualization),
a *navigation view* (automatic history of visualization states) and a *knowledge view*
(notes, groups and arrows the analyst draws), where a note can link to a state. Prototype:
Aruvi, one scatterplot with dynamic queries.

**How it works.**
- State model (Approach, Fig. 2): state = (data D, specification S); revisiting a state
  regenerates the image from S and D. Changing a revisited state starts a branch, so the
  history is a tree (Fig. 3). The tree can be shown by structure or by time; arrow keys
  move back/forward in creation order (Navigation view).
- Granularity heuristic (History tracking): continuous slider drags are not recorded; a
  state is recorded when the pointer leaves the query panel and at least one filter changed.
- Knowledge view: a flip-chart of sheets; notes, groups, connectors; a starred note links
  to a state; undo/redo for the knowledge view itself. Whole analysis saved to a file.
- Use case by the authors: 565 cameras, 15 attributes (Use case).
- User study (User study): 4 analysts from different domains, own datasets; training,
  then free analysis with no time limit, then an interview on which features mattered.
  Usage patterns logged and drawn (Fig. 7–9).

**Results, with their conditions.** n = 4, no control condition, no task, no quantitative
measure. All outcomes are self-report or observed patterns (Discussion):
- "Analysts agreed … the use of the Aruvi prototype improved their quality of results":
  self-report, not measured.
- Analyst 1 found revisiting from notes "easier and more meaningful" than from the history
  tree, but used the history tree to backtrack recent states; the same pattern was seen in
  the others (Fig. 8). This is the most useful observation: automatic history for "go back a
  few steps", deliberate notes for "return to what mattered".
- Analysts 1, 2 and 4 asked to export notes and views as a report or presentation; all
  "appreciated the possibility to save and restore their analysis".
- Analyst 3 had trouble finding notes and asked for text search; Analyst 2 wanted to prune
  the history into a reusable workflow template for other datasets.
- Authors (Future work): for long sessions the history tree "may not help the user …
  anymore".

**Limits.** Four participants, recruited by invitation, of unclear expertise with the tool;
data sets small (one scatterplot); session length not reported; interview by the authors
(demand effects); no comparison with a plain tool; no follow-up over days, so the recall
benefit is not tested. The positive claim rests on opinions.

**Takeaways for Everygraph.**
1. The observed split supports two light mechanisms, not one heavy one: a short automatic
   back stack (recent steps) and explicit named bookmarks (important states). For 0.1, the
   back stack over URL states in `plan/issues/m5-06-viewer-ux.md` (browser history). Cost:
   small. Bookmarks: later, with the m9-06 project file.
2. Record steps at commit points, not continuously: Aruvi's pointer-leaves-panel rule is
   the same idea as pushing a history entry on "zoom into region" or "select", not on
   every pan or wheel tick. Where: m5-06 implementation note.
3. Requests for export (3 of 4) match m5-06's PNG/SVG export with caption; make the
   caption include the view link so the figure leads back to the state.
4. Notes in a separate canvas are out of reach for 0.1 and this study is too weak to
   justify them; text notes on region ids, if ever, come with search (Analyst 3).
5. Cheapest falsifiable test for (1): in the m5-06 usability check, give 5–6 people a
   task with several drill-downs and returns; log how often Back is used and whether anyone
   gets lost. If Back is rarely used and nobody is lost, the stack is not worth more than the
   browser default.

**Safe claims and do-not-claim.** Safe: "in a 4-analyst qualitative study, analysts used
automatic history to backtrack recent steps and their own notes to revisit key states".
Do not claim: that linked notes improve analysis quality; any generalization beyond a
single scatterplot tool.

**Citation leads.** Shrinivasan and van Wijk 2009 (follow-up, contextual knowledge);
Shrinivasan, Gotz, Lu HARVEST note recommendation 2009; Derthick and Roth 2001 (branching
history); Brodlie et al. GRASPARC 1993 (history tree); Kadivar et al. CzSaw VAST 2009
(scripts from graph exploration); Gotz et al. Harvest 2006.

**Decision proposed.** experiment (back stack plus later bookmarks; test in m5-06's
usability check). Weak evidence; do not use it to justify a knowledge view.
