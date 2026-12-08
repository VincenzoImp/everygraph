---
title: F4 epic: the map
milestone: F4 · The map
labels: type:epic, area:map, P0, later
---
Tracking issue for milestone F4 (`docs/research/review-2026-12/REPORT.md` § 9.1, item 4).

**Goal.** Any graph becomes a zoomable map (regions → sub-regions → nodes) with exact numbers at every level, built under a budget with the same bytes at any thread count and budget, written as one `.egmap` file in a frozen format, and opened in a browser from a static URL.

**Where we stand** (REPORT § 4.4). The `.egmap` format is specified and built (`crates/everygraph-map/src/egmap/`, `docs/spec/egmap.md`); layout, tile builder and viewer exist only in the lab (`9f0476a5d069:lab/e-map`). The lab chain failed under 16 GiB on Friendster: the tile builder held tiles in RAM and re-read the graph once per zoom (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` rows 26–29). Neither failure is needed by spec 1.0: tiles hold no edges, and one Hilbert sort orders every zoom (r4 § 1.2 items 1–2, checked on 20,000 cases). Builder memory on Friendster is about 3–5 GB (arithmetic, r4 § 1.2 item 3). No system found builds a node-level zoomable map of a 10^9-edge graph under a memory bound (r4 § 1.1); the bounded tile builders of cartography (planetiler, tippecanoe) are the model.

**Exit criteria** (no numeric targets; REPORT § 8.2)
- [ ] The format: {{#f4-02-selection-model}}, {{#f4-03-egmap-code-to-spec}}, {{#m5-17-coordinate-precision}}, {{#f4-01-egmap-freeze}}
- [ ] The build: {{#m5-01-layout}}, {{#m5-03-tile-builder}}, {{#m5-04-search-index}}, {{#m4-16-community-summary-stats}}. The Friendster map, end to end, builds under a budget below what the lab chain needed, with the same bytes at 1, 4 and 16 threads and at two budgets
- [ ] The viewer: {{#m5-05-viewer-core}}, {{#m5-06-viewer-ux}}, {{#m5-07-edge-strategy}}, {{#m5-16-nonvisual-navigation}}, {{#m5-11-perf-accessibility}}
- [ ] Honesty and sharing: {{#m5-12-honest-map}}, {{#m5-15-summary-export}}, {{#m5-09-static-export}}. The map of a 10^9-edge graph opens from a static URL
- [ ] The entry points: {{#f4-04-map-entry-points}} (`everygraph map` and `open`, `g.map()`, `Map` and `Hierarchy`), which F4's issues run behind and its close dogfoods through
- [ ] Milestone close: {{#f4-99-close}}

**Not in F4** (moved to 0.2): live mode {{#m5-08-live-mode}}, the Jupyter widget {{#m5-10-jupyter-widget}}, attribute overlays and the time slider {{#m5-13-attribute-overlays}}. In 0.1, Python opens the map in the browser.

**Risk** (REPORT § 9.1, risk 3). The map is the longest chain: hierarchy (F3) → layout → tiles → viewer.

**M1 results it uses** (all closed): {{#m1-05-hierarchy-shaping}}, {{#m1-06-edge-rendering}}, {{#m1-07-layout-area}}, {{#m1-09-hierarchy-order}}, {{#m1-12-viewer-no-gpu}}, {{#m1-18-layout-baseline}}; the legal check {{#m0-10-patent-check}}.
