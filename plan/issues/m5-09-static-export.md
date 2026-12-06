---
title: Static export and hosting recipes
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:low, size:S, later
---
**Why.** "Here is the map, open the link" is the feature that spreads. It must work from the cheapest static hosting.

**Scope**
- [ ] The export behind `everygraph map GRAPH --out FILE --reveal full|summary` (the command is {{#f4-04-map-entry-points}}'s) and `m.export(path, reveal=…)` → `.egmap` file + `viewer.html` beside it; `reveal` is required, and leaving it out is an error that gives the two ways forward
- [ ] `reveal="summary"` writes what {{#m5-15-summary-export}} specifies (k-threshold merging into `aggregate` and "other", provenance reduced to a label, no node-level sections); the share dialog and the caption state k (decided 2026-11-25, `docs/research/README.md` H1)
- [ ] Recipes tested end to end: GitHub Pages (file-size limits and LFS caveats), S3/R2/GCS with range requests and CORS, a plain nginx config
- [ ] Offline bundle: a folder that opens from `file://` or a tiny local server
- [ ] Detail presets with the output size shown before export, computed from counts (entities per zoom, bytes per entity), never from a timer
- [ ] Embedding snippet (iframe and web component)

**Acceptance**
- The lj map and the Friendster map published on a free static host open in Playwright's phone emulation; first-view bytes and requests recorded
- Documentation page with the three recipes, each verified end to end by a script
- The size shown before export is an upper bound of the written file's size, and the gap is recorded (test on lj and orkut)

**Depends on** {{#m5-03-tile-builder}}, {{#m5-05-viewer-core}}, {{#m5-15-summary-export}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The page a recipient sees, the embed and the share image are in `design/preview/style/export.html`. At export the user chooses what the map reveals (`choices.md` C3): full (ids and the links shown) or summary only (regions and counts).
