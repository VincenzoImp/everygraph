---
title: Research challenge: a navigable map of the Web Data Commons 2012 hyperlink graph on one machine
milestone: 0.x · Scale
labels: type:experiment, area:map, P2, risk:high, size:L
---
**Goal.** A hierarchical, searchable, shareable map of the WDC 2012 page graph (about 3.56 G nodes, 128.7 G arcs) built on one machine. Graph engines have computed on it; nobody has published such a map. A scientific challenge, not a release goal (owner, 2026-11-26).

**Context**
- Its 3.56 G nodes stay below 2^32 (83%), so it does not test u64 ids (r8 § 5).
- Blocked today by the 2^27 limit (L1, lifted by {{#f1-03-node-array}}), in-list streams (L6, {{#f2-02-directed-streams}}), ingest scratch (L17: about 3.2–4.0 TB written for 128.7 B arcs, extrapolated from Friendster) and node state at that size (r8 § 1).
- Sources: BV form 52 + 4 GB, or 45 + 331 GB gzip (`webdatacommons-2012-hyperlinkgraph`). Ingest from the BV form through webgraph-rs avoids the gzip text ({{#m2-15-webgraph-feature}}).
- The host graph (101 M nodes, 2.0 G arcs) fits this machine and is the first step; it is also a matrix graph ({{#m1-10-graph-families}}). r8 E6 measures our codec's bits per entry on it.

**Design**
- Feasibility first, each item estimated (labelled) before any run: disk, state per node, hierarchy depth, hub degrees, coordinate precision ({{#m5-17-coordinate-precision}}), tile count and artifact size.
- The host graph end to end on this host; then the page graph on the rented server of {{#m9-13-server-cartography}} or on this host if the feasibility note says it fits.
- Report what the map can and cannot answer, with the map quality metrics of m1-18.

**Acceptance criteria**
- [ ] The feasibility note with every estimate labelled.
- [ ] The host-graph map built and published with its build record (time, peak, bytes, sizes).
- [ ] The page-graph map built, or a written stop with the measured blocker and its issue.

**Depends on** {{#m9-13-server-cartography}}, {{#x-scale-01-ingest-at-scale}}, {{#m2-15-webgraph-feature}}
