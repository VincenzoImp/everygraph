---
id: heer-2008-generalizedselection
title: "Generalized Selection via Interactive Query Relaxation"
authors: Jeffrey Heer, Maneesh Agrawala, Wesley Willett
year: 2008
venue: CHI 2008
doi: 10.1145/1357054.1357203
record: crossref doi:10.1145/1357054.1357203
fulltext: https://idl.cs.washington.edu/files/2008-GeneralizedSelection-CHI.pdf
local: /home/tux/graphlab/papers/r4-maps/2008-heer-generalizedselection.pdf sha256:43e091add56bb9b1f1de432f0e404ea14f57eef60e9aa197ec58bd384e396e2a
code: none
read: full
read_parts: [all sections, Figs. 1–12, Table 1. Round 2 read abstract, introduction, model, study set-up; round 3 (2026-11-30) read the rest]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [satyanarayan-2017-vegalite, heer-2025-mosaicselections]
---
**Problem and contract.** Users often mean "items like this one", not the items they
clicked. Model a selection as a declarative query and let the user *generalize* it by
**query relaxation**.

**How it works.**
- *Queries from gestures.* Click → `id = …` (shift-click ORs ids); drag → ranges on the
  backing data variables; legend click → attribute clause. Internally a tree of operators.
  Default combination: **OR within one interface component, AND across components**.
- *Relaxation* produces a nested query whose inner query is the initial selection:
  - *semantic hierarchies* (time: day → week → month; also "hierarchical clustering
    … cluster trees"): each step moves one level up;
  - *attributes* (flat): all items with the same value as the selected ones;
  - *networks*: neighbours, connected component, ancestors/descendants, items on
    shortest paths between the selected items.
  Repeated clicks cycle through relaxations (repetition mediation); click-and-hold opens
  a dialog. A relaxed query stays *live*: moving the inner range updates the result; it
  can be "collapsed" into a static clause.
- *Output.* Queries export as SQL-like text and as **natural-language captions** ("All
  items from August 1 to August 31"), proposed also for visually impaired users.
- *Pitfall* (§ Query Reuse): moving clauses into separate per-axis widgets can change
  `(R1x AND R1y) OR (R2x AND R2y)` into `(R1x OR R2x) AND (R1y OR R2y)`.

**Results, with their conditions.** 16 students, 627-point scatterplot, 3 phases of 12
tasks, 30–45 min. Authoring: 62 % structure-correct, 20 % result-correct, 18 % wrong.
Relaxation was used by 11 of 16 subjects in 28 tasks (15 %); its answers were
structure-correct in 89 % vs 57 % otherwise (χ²(2, 192) = 11.45, p < 0.003); subjects
who used it were not better overall (p > 0.10). Interpretation: 75 % structure-correct on
average, no change before/after use; but a **range relaxed along a category** (items
outside the drawn brush are selected) was hard to read: 96 % of false conjunctions
occurred there, and only 39 % were correct even after use. Ratings: helpful 3.75/5,
confusing 1.75/5.

**Limits.** Small student sample, one small dataset, desktop Flash prototype; the
accuracy gain is for tasks that suit relaxation.

**Takeaways for Everygraph.**
- *"More like this" over the community hierarchy.* The region tree is exactly the
  "semantic hierarchy from hierarchical clustering" of the paper: click a node → its
  leaf region → the parent region → …, each a `point` clause on a region, i.e. one id
  interval (F2). Network relaxations (neighbours, component, shortest paths) are engine
  operations in live mode; in static mode only "neighbours" is possible (adjacency
  chunks). Where: synthesis § 3, #72/#76.
- *Show the derived clause, not only the gesture.* When a selection reaches items
  outside the drawn shape (relaxation, a region from a node), the panel must caption the
  resolved clause in words; the study shows users misread it otherwise.
- *Captions double as the accessible description* of a selection (#197, the non-visual
  tree).
- *Keep the clause grouping* when a selection is shown in another view (the AND/OR
  pitfall).

**Safe claims and do-not-claim.** Safe: the model; "relaxation-made selections were more
often structure-correct (89 % vs 57 %, n = 16)"; "range-by-category relaxations were
hard to interpret (39 % correct)". Do not generalize to large data or experts.

**Citation leads.** Wills 1996 (missing M10); DEVise, VQE, Improvise, VIQING; Martin &
Ward multi-dimensional brushing; TimeSearcher; Chu et al. (query relaxation in databases).

**Decision proposed.** adopt "more like this" as hierarchy relaxation and natural-language
captions of the resolved selection in the selection proposal.
