---
id: cytoscapejs-2026
title: "Cytoscape.js: collections, selectors and selection options"
authors: Cytoscape Consortium (Max Franz and contributors)
year: 2026
venue: software (documentation)
doi: none
record: https://js.cytoscape.org/ (read 2026-11-30)
fulltext: https://js.cytoscape.org/
local: none
code: https://github.com/cytoscape/cytoscape.js (MIT; not cloned)
read: secondary
read_parts: [documentation: core options (boxSelectionEnabled, selectionType), collection building (union, difference, intersection, absoluteComplement), selector syntax]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A JavaScript graph library for small and medium graphs, and the
web sibling of Cytoscape desktop.

**How it works.** Every query returns a *collection*; collections compose with
`union`, `difference`, `intersection`, `absoluteComplement` (alias `complement`); a
selector language (`node[degree > 3]`, `:selected`) filters them. Selection is a state
on elements: `selectionType: 'single'` or `'additive'`, box selection on by default.
Styles map data fields to visual properties (mappers in the stylesheet).

**Results.** None read.

**Limits.** In-memory, per-element objects: small graphs.

**Takeaways for Everygraph.**
- *Set algebra on selections* (union, difference, intersection, complement) is the
  baseline users of graph tools expect; our Selection (api-sketch § 3.8) has none. With
  selections stored as interval lists over hierarchy-ordered ids (see the proposal in
  synthesis.md), these operations are linear merges.
- *`single` vs `additive`* is the toggle choice to state in the viewer (Vega-Lite's
  `toggle`).

**Safe claims and do-not-claim.** Safe: API facts. Do not claim scale.

**Citation leads.** Franz et al., "Cytoscape.js 2023 update" (Bioinformatics); Cytoscape
desktop's `selected` column and visual styles.

**Decision proposed.** adopt set operations in the selection model.
