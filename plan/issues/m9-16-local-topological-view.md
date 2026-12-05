---
title: Local topological view: re-lay a selection by its own links inside the viewer
milestone: 0.x · Interfaces
labels: type:feature, area:viewer, P2, risk:medium, size:M, later
---
**Goal.** A selection (an ego network, a path's neighbourhood, a set of regions) can be laid out by its own links in a side view, while the map stays the orientation.

**Context**
- The map keeps communities inside regions, so two linked nodes can sit far apart (ADR 0017; Spearman about 0.03 on lj, m1-18).
- Views ({{#m7-04-views}}) and export to small-graph tools ({{#m6-05-import-export}}) cover "extract", not "see it in place" (owner, 2026-11-26).
- r10: local node-link views must state a size cap (W8, `yoghourdjian-2021-scalability`); a seed-driven local view (W5, `chau-2011-apolo`) is the same view grown from one node.

**Design**
- Production practice: Gephi's ego-network filter and Apolo's seed-driven exploration.
- A deterministic stress layout of the selected subgraph, starting from the selection's positions on the map.
- A stated size cap, shown in the view; above it, the view offers the ways forward (a narrower selection, an export).
- Brushing between the two views; the exact edge counts of the selection.
- Static mode shows only what the `.egmap` holds; live mode the full neighbourhood.

**Acceptance criteria**
- [ ] The same selection gives the same layout bytes on every run and thread count (test).
- [ ] A selection above the cap shows the cap and the ways forward (Playwright test).
- [ ] Brushing in either view highlights the same nodes in the other (Playwright test).

**Depends on** {{#m5-08-live-mode}}, {{#m7-04-views}}, {{#m8-08-release}}
