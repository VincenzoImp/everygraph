---
title: F4 close: the milestone judged anew by the steps of CLAUDE.md § 10, and its report
milestone: F4 · The map
labels: type:infra, area:foundations, P0, risk:low, size:L, later
---
**Goal.** F4 ends as every milestone does: this issue is done as the steps of `CLAUDE.md` § 10, and holds besides only the work that F4's close alone owns (the boxes after the first). The map chain spans Rust (`everygraph-map`), TypeScript (the viewer) and the design system, so the steps cover the viewer package too.

**Acceptance criteria**
- [ ] The steps of `CLAUDE.md` § 10, each with its evidence in `docs/reports/F4.md`; the report also gives each exit criterion of {{#f4-00-epic}}
- [ ] The dogfood pass of step 9 builds and opens maps through the command line and Python on lj, orkut, roadNet-CA, web-google and Friendster under a budget, follows the stories of `docs/api-sketch.md` that end in a map, and shares one map through a static host. Agent sessions are findings, never a success rate (r10 E1)
- [ ] The viewer package has no unused TypeScript export
- [ ] The official window of step 11: the Friendster end-to-end map build and the viewer's frame-time runs on this host, with the commands the F4 issues handed back

**Depends on** {{#f4-01-egmap-freeze}}, {{#f4-04-map-entry-points}}, {{#f4-02-selection-model}}, {{#f4-03-egmap-code-to-spec}}, {{#m4-16-community-summary-stats}}, {{#m5-01-layout}}, {{#m5-03-tile-builder}}, {{#m5-04-search-index}}, {{#m5-05-viewer-core}}, {{#m5-06-viewer-ux}}, {{#m5-07-edge-strategy}}, {{#m5-09-static-export}}, {{#m5-11-perf-accessibility}}, {{#m5-12-honest-map}}, {{#m5-15-summary-export}}, {{#m5-16-nonvisual-navigation}}, {{#m5-17-coordinate-precision}}
