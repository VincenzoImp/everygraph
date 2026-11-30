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
read: full
read_parts: [§1–7 (all), Figs. 1–11. Round 2 read §1, §3, §4.1–4.3; round 3 (2026-11-30) read §2, §4.4, §5–7]
retrieved: 2026-11-30
area: r4-maps
cites: [heer-2008-generalizedselection]
cited_by: [heer-2024-mosaic, heer-2025-mosaicselections]
---
**Problem and contract.** A declarative grammar for multi-view interactive charts. Views
compose by layer, concatenation, facet and repeat; interaction is specified as
**selections**, compiled to Reactive Vega.

**How it works.**
- *Selection* = `(name, type, predicate, domain|range, event, init, transforms, resolve)`
  (§4.1). Types: point, list, interval. A selection stores minimal **backing points** (one
  datum, a list, or two interval ends) and a predicate that tests any datum. Backing
  points are in **data space** by default, so a selection is reused across views with
  other encodings.
- *Transforms* (§4.2): `project` (match only given fields or channels, e.g. all points
  with the same `Origin`; also restricts an interval to one axis), `toggle` (shift-click
  adds or removes), `translate`, `zoom`, `nearest` (Voronoi, a bubble cursor). They
  commute.
- *Use* (§4.3): if-then-else in an encoding channel; materialized as input data
  (`filterWith`, with a `map` transform when schemas differ); as a scale domain (pan/zoom,
  overview + detail). Selections compose with **OR, AND, NOT**.
- *Resolve* (§4.4) when a selection exists in several views (repeat, facet, concat):
  `single` (one global instance, the default: a new brush replaces the previous one),
  `independent`, `union`, `intersect`, and `union others` / `intersect others` (a view's
  own selection is left out: crossfilter, Figs. 10–11).

**Results.** Expressiveness by examples covering Yi et al.'s seven interaction categories;
specifications an order of magnitude shorter than Vega's (§6). No user study and no
performance numbers for large data.

**Limits** (§7). Compile-time parts cannot change interactively (e.g. which field to
bin); no lasso; relaxed selections (heer-2008) not expressible by default but can be a
custom transform; no visual links between views; all data in the browser (the reason for
VegaFusion and Mosaic).

**Takeaways for Everygraph.**
- *Backing points + predicate, in data space.* A region selection is one backing point
  (region id) with the predicate "node in region"; `project` by a field is "all nodes of
  the same community at level k" or "the same label".
- *List + toggle* gives multi-select without lasso; *interval* over a histogram gives
  "PageRank in [a, b]". Both serialize to short JSON: they fit the viewer's URL state.
- *Complement (NOT)* is part of the algebra: our model should keep it (Cytoscape.js
  has it too).
- *Default `single`*: a new brush replaces the old one unless the user asks to combine.
  Our viewer should keep that default.
- *Cross-filter must not filter its own view*; and with overlays (Fig. 11) the brushed
  view also highlights: two different needs, two resolutions.

**Safe claims and do-not-claim.** Safe: the components above (§4). Do not claim
Vega-Lite scales to millions of rows in the browser, or that its selection model has been
tested with users.

**Citation leads.** Reactive Vega (2016); Altair; heer-2024-mosaic; DEVise, VQE, VIQING,
Improvise (selections as queries, §2.3); Domino (visual links, §7).

**Decision proposed.** adopt its selection vocabulary for the proposal (types,
`project`, `toggle`, resolve incl. "others", NOT); defer Vega-Lite export to the
chart-export issue.
