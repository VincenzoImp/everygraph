---
title: Export a graph with its map coordinates and communities to GEXF and GraphML
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:interop, P2, risk:low, size:S, later
---
**Goal.** A user takes a small part of a big graph (a community, a view) to Gephi or another small-graph tool, with the positions and communities Everygraph computed, so the other tool opens it as a starting layout.

**Context**
- {{#m6-05-import-export}} owns the formats and the converters. Its coordinate part waits for the layout ({{#m5-01-layout}}), so the review split it out (plan-diff in git `02ef002c`, § 1, M6: "coordinates → after F4").
- People arrive from Gephi and NetworkX when their graph gets too big, and go back with a small extract.

**Design**
- Production practice: Gephi reads `viz:position` and `viz:color` from GEXF 1.3; GraphML carries them as declared node attributes (yEd, Cytoscape).
- The GEXF and GraphML writers of {{#m6-05-import-export}} gain optional node attributes: map position (from the stored layout result), community id per level and the region colour (from the stored hierarchy). Nothing is computed by the export: a missing layout or hierarchy is a refusal that names the command that makes it.
- The size guard of {{#m6-05-import-export}} applies.

**Acceptance criteria**
- [ ] A community of an oracle graph exported to GEXF validates against the GEXF 1.3 schema; NetworkX's `read_gexf` reads back the same positions and community ids (test).
- [ ] The same for GraphML through NetworkX's `read_graphml`.
- [ ] Export without a stored layout fails with a message that names `everygraph map` / `g.map()` (test).

**Depends on** {{#m6-05-import-export}}, {{#m5-01-layout}}, {{#m6-10-communities-python}}
