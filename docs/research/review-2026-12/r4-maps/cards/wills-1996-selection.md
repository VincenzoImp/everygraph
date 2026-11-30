---
id: wills-1996-selection
title: "Selection: 524,288 Ways to Say \"This is Interesting\""
authors: Graham J. Wills
year: 1996
venue: IEEE Symposium on Information Visualization (InfoVis) 1996, pp. 54–60
doi: 10.1109/INFVIS.1996.559216
record: crossref doi:10.1109/INFVIS.1996.559216
fulltext: owner download (IEEE Xplore, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/1996-wills-selection.pdf sha256:978c0907fc6dc3f6a7b8cad398d58e0e7f4006111d3e3f271e96c407ee841a7e
code: none
read: full
read_parts: [§1–§6, Tables 1–3, Figs. 1–8]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A taxonomy of selection in visualization systems, where each
item is selected or not, and the user marks a set of items with a tool (§2).

**How it works.**
- Axes: *memory* (each selection source keeps its own state and the result is recomputed,
  as dynamic queries; or memoryless: only the current state), *area* (brush: applied while
  dragging; lasso: applied when drawn), *data dependency* (the tool's area depends on the
  data or not), and the *operation system* (§2).
- An operation maps (state, indicated) ∈ {0,1}² to a new state: 16 operations, 2^16
  systems. Excluding those that select unmarked, unselected items and the useless ones
  leaves five: replace, intersect, add, subtract, toggle (§3, Fig. 3).
- Criteria: simple, powerful (any subset reachable), forgiving (a near miss is easy to
  fix). Toggle is the only practical one-operation system. Recommended (Table 3, in
  order): toggle; replace/toggle; add/subtract; add/intersect; all five with a visible
  mode indicator. Two operations on one modifier key work; Windows 95's two modifiers
  (shift, control) are rarely understood (§3).
- Toggle with a brush makes items flicker; brushes go with replace or add/subtract (§4).
- Memory-based systems are forgiving but hard to coordinate across a map, a scatterplot
  and a network view (§2).

**Results.** None measured: a design argument with examples (EDV, FilmFinder, scatterplot
brushing, Windows 95). EDV's default: rectangular lasso, replace/toggle.

**Limits.** Binary interest only; no user study; the count 524,288 is "more in fun".

**Takeaways for Everygraph** (r4 synthesis § 3, the selection model).
- **An independent school agrees with the model.** The clause model (Mosaic, Vega-Lite)
  is a memory-based system in Wills's terms; its resolutions cover his operations:
  last = replace, union = add, intersect = intersect, complement + intersect = subtract,
  and the `list` clause gives toggle. This answers § 9's "four of five sources from one
  lab" doubt for the vocabulary.
- **Gesture rule for the viewer:** click = replace, modifier-click = toggle; brush or lasso
  = replace, modifier = add, second modifier = subtract only if a visible mode indicator
  shows it. Never toggle with a brush. The full five-operation system only behind a
  visible mode.
- Where: m5-10/m5-06 interaction rules; X7 desk test adds one story per gesture. Cost: a
  table row. Test: X7.

**Safe claims and do-not-claim.** Safe: "five selection operations remain after removing
the useless ones; two-operation systems such as replace/toggle are the recommended
default (Wills 1996, §3, Table 3)". Do not claim user evidence: the paper has none.

**Citation leads.** Ahlberg and Shneiderman 1994 (dynamic queries); Eick and Wills 1995.

**Decision proposed.** adopt the gesture rule; the model stays as proposed.
