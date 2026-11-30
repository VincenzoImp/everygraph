---
id: satyanarayan-2017-vegalite
title: "Vega-Lite: A Grammar of Interactive Graphics"
authors: Arvind Satyanarayan, Dominik Moritz, Kanit Wongsuphasawat, Jeffrey Heer
year: 2017
venue: IEEE TVCG 23(1) (InfoVis 2016)
doi: 10.1109/TVCG.2016.2599030
record: crossref doi:10.1109/TVCG.2016.2599030
fulltext: https://idl.cs.washington.edu/files/2017-VegaLite-InfoVis.pdf
local: /home/tux/graphlab/papers/r4-maps/2017-satyanarayan-vegalite.pdf sha256:52145eafb8847da349d13721f11f6b61237099cb92fd23dc18605a6a3335f04f
code: https://github.com/vega/vega-lite (BSD-3-Clause; not cloned)
read: partial
read_parts: [abstract, §1, §3 (view composition algebra: layer, concat, facet, repeat, resolve), §4.1–4.3 (selection components, transforms, resolve), Figs. 5 and 8]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [heer-2024-mosaic]
---
**Problem and contract.** A declarative grammar for multi-view interactive charts. Views
compose by layer, concatenation, facet and repeat; interaction is specified as
**selections**.

**How it works.** A selection is `(name, type, predicate, domain|range, event, init,
transforms, resolve)` (§4.1). Types: a single point, a list of points, an interval. A
selection is stored as minimal "backing points" (one datum, a list, or two interval
ends) plus a predicate that tests any datum for inclusion. Selections are defined over
data values by default, so they can be reused across views with other encodings (§4.1).
Transforms modify selections: `project` (select by matching fields, e.g. all points with
the same `Origin`), `toggle` (shift-click adds or removes a point), `translate`, `zoom`,
`nearest` (§4.2, Fig. 5). `resolve` says how a selection that exists in several views
(facets, repeats) combines: global, union, intersect, and "union others" / "intersect
others", which leave out the view's own brush — the crossfilter case (§4.3, lines on
Fig. 8).

**Results.** Expressiveness by examples (gallery); no performance numbers for large data.

**Limits.** Everything in the browser on the full data (the reason for VegaFusion and
Mosaic).

**Takeaways for Everygraph.**
- *Store a selection as backing points + a predicate, defined in data space.* A region
  selection is one backing point (region id) with the predicate "node in region"; a
  "project" by a field is "all nodes with the same community at level k" or "the same
  label" — the operations our panel needs. Where: the selection proposal of synthesis.md.
- *Toggle and the list type give multi-select without lasso*; interval selections over a
  histogram give "nodes with PageRank in [a, b]". Both serialize to a short JSON form, so
  they fit the URL state of the approved viewer.
- *Exports:* "a chart is always exported with its table" (export.html §2) can use a
  Vega-Lite spec with inline data as the chart's portable form (not built today).

**Safe claims and do-not-claim.** Safe: the selection model components above (§4).
Do not claim Vega-Lite scales to millions of rows in the browser.

**Citation leads.** Vega (Satyanarayan 2016, reactive dataflow); Altair; heer-2024-mosaic;
Reactive Vega's signals; Improvise's live properties (Weaver 2004).

**Decision proposed.** adopt its selection vocabulary for the proposal; defer Vega-Lite
export to the chart-export issue.
