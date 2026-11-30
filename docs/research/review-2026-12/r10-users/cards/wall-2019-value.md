---
id: wall-2019-value
title: "A Heuristic Approach to Value-Driven Evaluation of Visualizations"
authors: Emily Wall, Meeshu Agnihotri, Laura Matzen, Kristin Divis, Michael Haass, Alex Endert, John Stasko
year: 2019
venue: IEEE Transactions on Visualization and Computer Graphics 25(1) (IEEE VIS 2018)
doi: 10.1109/TVCG.2018.2865146
record: crossref:10.1109/tvcg.2018.2865146
fulltext: https://www.osti.gov/servlets/purl/1485468 (OSTI accepted manuscript, SAND2018-11898J; scanned, text from OCR, Figs. 5–7 tables partly garbled)
local: /home/tux/graphlab/papers/r10-users/2019-wall-value.pdf sha256:7fe04c7a4d9dfeb799776aba012aa62bf061e6f79b1467922f0c85e83b2bda88
read: full
read_parts: [abstract, §1–10, Figs. 1–3, Fig. 5 (averages), Fig. 7 (heuristic list, as far as OCR allows)]
retrieved: 2026-11-30
area: r10-users
cites: [saraiya-2005-insight, shneiderman-2006-mils, forsell-2010-heuristics]
cited_by: []
---
**Problem and contract.** Stasko's value equation V = T + I + E + C (time, insight,
essence, confidence) was descriptive. The paper turns it into a rating instrument
("ICE-T") that visualization-literate raters fill in after using an interactive
visualization. It targets value, not usability, and does not produce a list of problems
(§9).

**How it works.** Heuristics built in five stages (Fig. 2, §4): literature (17 items),
four brainstorms (70 items), a workshop, affinity diagramming, trial ratings; rephrased
where raters read them differently. Result: 4 components → guidelines → 21 low-level
heuristics (§6.2), each rated 1–7 or N/A; scores averaged up the hierarchy (§5.3).
Assessment (§6): 23 invited, 15 visualization researchers completed (12 male, 3 female;
7–30 years of experience, mean 14). They rated three student-built interactive
visualizations of the same U.S. colleges data, order counterbalanced, plus a 1–4
confidence per rating. No time limit; time spent not recorded (§6.3).

**Results, with their conditions.**
- Mean overall score: Vis B 5.30, Vis A 4.67, Vis C 3.96, matching the course
  instructors' grades and the authors' own ranking (§7.1, Fig. 5). 11 of 15 raters
  scored B highest; 11 scored C lowest.
- Rater-to-group correlation (each rater vs the mean): A r = 0.68, B r = 0.75, C r =
  0.54 (§7.1.1). By component: insight 0.56, time 0.58, confidence 0.55, essence 0.49
  (p = 0.06).
- Power analysis: with mean r = 0.66, α = 0.05, β = 0.20, "five raters would be
  sufficient" (§7.1.2).
- Mean rating confidence 3.22 of 4 (SD 0.70) (§7.3). Raters were sceptical of the method
  in free comments; wanted a persona or task and relative rather than absolute rating
  (§7.4). Raters used N/A inconsistently (§8).

**Limits.** Three visualizations, one dataset, one rater population (experts). The
validation is agreement with course grades of the same three projects (§10, "not a formal
validation"). The rater-to-group correlation includes each rater in the group mean, which
inflates it; the "5 raters" figure is a power calculation for detecting that correlation,
not evidence that 5 raters rank new tools correctly. Simple averaging weights heuristics
unequally (§10). No people other than experts, no comparison with insight-based results
(left as future work, §10).

**Takeaways for Everygraph.**
- Nielsen's ten heuristics check usability; they do not ask whether the map conveys the
  essence of the graph or misleads. ICE-T has items that fit Everygraph's map directly:
  "provides a big-picture perspective", "avoids misleading representations", "helps
  understand data quality", "supports smooth transitions between levels of detail" (Fig. 7).
  Where: m5-06 heuristic pass, and m5-12 (honest map). Cost: a 21-item form per state
  reviewed. Licence: the form is published at visvalue.org (terms not checked).
- Rating by an agent is outside what the paper tested: raters were human vis experts. If
  used with agent raters, treat the scores as formative and report the spread across
  independent runs, as Wall reports rater agreement.
- The paper's own fix applies to m5-06: give raters the intended users and task before
  rating (§8). The m5-06 personas already do this.
- Cheapest test: two independent rating passes over the same viewer build; if the
  per-heuristic scores disagree by more than about one scale point on most items, drop
  the numbers and keep the comments.

**Safe claims and do-not-claim.** Safe: "a 21-item value heuristic set rated by 15 vis
experts ranked three student visualizations in the order the instructors did (Fig. 5)".
Do not claim ICE-T is validated against outcomes, or that five raters suffice in general.

**Citation leads.** Stasko 2014 "Value-driven evaluation of visualizations" (BELIV);
Tarrell et al. 2014 BELIV (heuristic evaluation pitfalls); Zuk & Carpendale 2006;
Amar & Stasko 2005 knowledge precepts; visvalue.org; later uses of ICE-T (forward
citations, 2019–2026).

**Decision proposed.** experiment (add the ICE-T items that concern essence and
misleading representation to the m5-06 heuristic pass, beside Nielsen's ten).
