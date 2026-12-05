---
title: Attribute overlays, filters and a time slider on the map
milestone: 0.2 · Queries and the live map
labels: type:feature, area:viewer, P1, risk:medium, size:L, later
---
**Why.** "Where are the exchanges", "show only edges above 10 ETH", "how did this look in March" are the questions an investigator asks of a map.

**Scope**
- [ ] Pre-aggregated layers in the map file, in the families reserved by the `.egmap` freeze ({{#f4-01-egmap-freeze}} F4, F5, F11, F12): `layers.<name>.region` and `.hist` with sufficient statistics (count, sum, mean-centred sum of squares, min, max), so any union of regions gives exact count, mean and variance; quantiles and distinct counts only as mergeable sketches marked approximate
- [ ] Per-tile layer values in the optional tile block (F12), so colour by category needs no request beyond the tiles; selections resolve through these as the selection model says ({{#f4-02-selection-model}})
- [ ] In live mode: a view definition (attribute or time filter) recomputes region statistics and edge aggregates through the engine ({{#m7-04-views}}, {{#m7-05-temporal}})
- [ ] Time slider driven by `time.*` per-region bucket counts (F11), with the two clocks and half-open buckets of {{#m7-05-temporal}}; its histogram covers the whole selection, a union of clauses counted once (`design/DECISIONS.md`, "The selection: clauses joined by "or"")
- [ ] Layout stays fixed across filters so the map remains a stable reference

**Acceptance**
- Colour by category on the lj static map makes no request beyond the tiles (request-log test)
- The count, mean and variance shown for any union of regions equal the values computed from the graph (test)
- Live filter round trip on orkut recorded against the latency classes of r4 § 3

**Depends on** {{#m5-06-viewer-ux}}, {{#m5-08-live-mode}}, {{#f4-01-egmap-freeze}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** Colour by attribute and by metric, the legends and the time strip are drawn in `design/preview/style/viewer.html` and `data.html` (§3, §6, §8); when the fill is the datum it may be solid, unlike region tints.
