---
title: The selection model: clauses and resolutions, checked on the ten user stories
milestone: F4 · The map
labels: type:spec, area:viewer, P0, risk:medium, size:S
---
**Goal.** One written model of what a user selects, highlights and filters on the map, the same in the viewer, the URL and Python. It fixes the format's needs (map-order intervals, layers) before the `.egmap` freeze.

**Context.**
- Today the words differ between `docs/api-sketch.md` § 3.3 and § 3.8 and the viewer preview. api-sketch § 3.8 says "a table's other columns are not used in 0.1", while m5-10 asks to "highlight … a result column" (r4 § 3).
- The model is r4 § 3 (`docs/research/review-2026-12/r4-maps/synthesis.md`), built on Mosaic Selections (heer-2025-mosaicselections § 4, § 5.1) and Vega-Lite selections (§ 4), both read in full; query relaxation from heer-2008 (read in full).
- Production practice: Mosaic and Vega-Lite selections (clauses with a resolution, crossfilter, an explicit "empty" meaning); deck.gl's GPU data filter for the drawing side.

**Design.**
- **Vocabulary**, one meaning each: hover, highlight, selection, display filter, view, subgraph (r4 § 3 table: what each changes, where it lives).
- **Selection** = a list of clauses plus a resolution. A clause is (source, kind, value, views); kinds: `point` (one node or region), `list`, `interval` (a value range of a layer, or a time window), `match` (text search on labels), `predicate` (an engine filter expression), `set` (a named saved selection). A new clause from a source replaces that source's previous clause. Resolutions: last (default), union, intersect, each with or without crossfilter, and complement. Each view states what an empty selection means.
- **Gestures** (Wills 1996, `wills-1996-selection`, read in full, r4 § 9 late papers f; they match Vega-Lite's defaults): click replaces; click with a modifier toggles; a brush or lasso replaces, or adds and subtracts with a modifier, and never toggles; the full set of operations (replace, intersect, add, subtract, toggle) only behind a visible mode.
- **"More like this"**: node → its leaf region → the parent → …, each a `point` clause on a region, one interval in map order. The panel captions the resolved clause in words; the caption is also the accessible description (m5-16).
- **Materialized form**: a sorted list of half-open intervals over map order (`order.map`, {{#f4-01-egmap-freeze}} F2). Region clauses are exact from the region table. In static mode a value interval resolves through per-region histograms and says so when its boundary falls inside a bin; a `union` of value intervals falls back to the region approximation, said in the caption.
- **Where it travels**: the URL holds clauses only; Python `m.selection` gives `.clauses` and `.nodes()` (Arrow); `g.subgraph(m.selection)` makes a view; a `predicate` clause round-trips to `g.filter(nodes=…)`. A result column is an `interval` clause or a layer, never a highlight.
- **Already decided for the viewer** (`design/DECISIONS.md`, "The selection: clauses joined by "or"", 2026-11-30): point clauses joined by "or" (union); click replaces, Shift+click toggles, Shift+click on empty space does nothing, Shift+Enter in search adds; each clause once in the URL (`select=` and `also=`); each change a history entry; the panel's sentence and copy as code. The model generalizes this; where it changes it (another resolution, a brush), the row is amended.
- Write it in `docs/api-sketch.md` (vocabulary, § 3.3, § 3.8) and as a `design/DECISIONS.md` row.

**Acceptance criteria**
- [ ] The desk test (r4 X7): each of the ten user stories of `docs/api-sketch.md` is written with these clauses and resolutions, in the issue's pull request. A story that needs more than the six clause kinds and the resolutions above changes the model before it is accepted.
- [ ] api-sketch § 3.3 and § 3.8 and the m5-10 text agree with the model (no contradiction left; `rg` for the old words).
- [ ] The format needs (map-order intervals, `layers.*`, per-region histograms) are listed for {{#f4-03-egmap-code-to-spec}} and {{#f4-01-egmap-freeze}}.
- [ ] The gesture rules are written in the model, and each of Wills's five operations is expressed as clauses and a resolution.

**Depends on** no other issue.

**Design reference.** `design/preview/style/viewer.html` (selection as clauses: a double ink ring of 2 px per clause with the rest dimmed, the sentence, chips and copy as code in the panel, `#select=5&also=10,7`; the share dialog keeps state in the URL hash), `design/DECISIONS.md` ("The selection: clauses joined by "or"") and `data.html` § 3, § 8. A brush that makes an interval clause is {{#v02-04-linked-distribution-views}}'s. A visible change to the approved viewer gets a preview first.
