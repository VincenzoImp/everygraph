---
title: F4 close: dogfood, simplification pass, official window, report
milestone: F4 · The map
labels: type:infra, area:foundations, P0, risk:low, size:M, later
---
**Goal.** Close F4 as every milestone closes (REPORT § 9.1; CLAUDE.md § 6 "Product quality", § 10).

**Context.** The map chain is the longest in 0.1 (REPORT § 9.1, risk 3) and spans Rust (`everygraph-map`), TypeScript (the viewer) and the design system. "Closed" must mean "done" (REPORT § 1 item 5).

**Design.**
- **Dogfood pass.** An agent builds and opens maps as a user would, through the CLI and Python, on lj, orkut, roadNet-CA, web-google and Friendster under a budget, follows the user stories of `docs/api-sketch.md` that end in a map, and shares one map through a static host. Each problem becomes an issue. Agent sessions are findings, never a success rate (r10 E1).
- **Cleanup and simplification pass** (REPORT § 6.13): for each module of `everygraph-map` and the viewer package, can it be smaller, with fewer types or variants, without losing a needed feature? `9f0476a5d069:lab/e-map`, `9f0476a5d069:lab/m1-06-edge-rendering`, `9f0476a5d069:lab/m1-07-layout-area`, `9f0476a5d069:lab/m1-12-viewer-no-gpu` and `9f0476a5d069:lab/m1-18-layout-baseline` frozen or deleted now that production has their features. `cargo machete`, dead-code lints, unused public items and unused TypeScript exports: none left. A `cargo-mutants` audit of the map crate.
- **Official window.** The coordinator runs the Friendster end-to-end map build and the viewer frame-time runs on this host once, with the commands the F4 issues handed back.
- **Report** `docs/reports/F4.md`: each exit criterion of {{#f4-00-epic}} with its evidence; each comparison with the lab and the best known tools; what slipped and why; source and test lines per crate and for the viewer.

**Acceptance criteria**
- [ ] Every F4 issue is closed with evidence beside each ticked box, or its leftover is in a named open issue.
- [ ] The simplification pass opened one pull request, and the coordinator found no unused or duplicated code after it.
- [ ] The official result files exist and the report cites them.

**Depends on** {{#f4-01-egmap-freeze}}, {{#f4-04-map-entry-points}}, {{#f4-02-selection-model}}, {{#f4-03-egmap-code-to-spec}}, {{#m4-16-community-summary-stats}}, {{#m5-01-layout}}, {{#m5-03-tile-builder}}, {{#m5-04-search-index}}, {{#m5-05-viewer-core}}, {{#m5-06-viewer-ux}}, {{#m5-07-edge-strategy}}, {{#m5-09-static-export}}, {{#m5-11-perf-accessibility}}, {{#m5-12-honest-map}}, {{#m5-15-summary-export}}, {{#m5-16-nonvisual-navigation}}, {{#m5-17-coordinate-precision}}
