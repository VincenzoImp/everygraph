---
title: Edges on the map: production implementation
milestone: F4 · The map
labels: type:feature, area:viewer, P0, risk:high, size:L, lab-evidence, later
---
**Why.** Edges are the difference between a graph map and a bubble chart, and they are the weakest part of the lab prototype (fog inside giant communities; 90% of edge weight undrawn on orkut at the deepest zoom).

**Scope.** Implement the approach selected in {{#m1-06-edge-rendering}}; expected ingredients:
- [ ] Aggregated edges between entities of comparable screen size, ranked by significance rather than raw weight
- [ ] Per-entity "external weight" indicators instead of thousands of faint lines
- [ ] On-demand ego edges for the selected node or region from the per-node adjacency section (static) or the engine (live)
- [ ] Hub handling: degree-capped drawing with an explicit "+k more"
- [ ] Shown vs omitted weight displayed for every view
- [ ] The "strongest links" ribbons as decided (`design/DECISIONS.md`, "Connections with nothing selected"; `design/preview/style/overview.html`): each total between two regions is a filled ribbon with no outline, never a stroked line, its width from that total, in ink at 37 % (dark) and 50 % (light). A width from coupling (weight relative to the two regions' volumes; r10 M4, fabrikant-2004-network) is not the decision: it is a visible change that needs a preview and a new row first (2026-12-06)
- [ ] The overview without selection, as decided (`design/DECISIONS.md`, "Connections with nothing selected"; `design/preview/style/overview.html`): the Connections panel (edges inside against between, the most tightly coupled pairs), a per-region external-weight glyph, the key of an unnamed region, and "showing X% of the edges between regions" on the strongest-links layer. The matrix of the current parent's children comes after 0.1: {{#x-ui-02-coupling-matrix-icicle}}
- [ ] The evaluation includes the task "which regions are most tightly coupled" (from m1-06)

**Acceptance**
- The evaluation tasks from {{#m1-06-edge-rendering}} ("which regions does X bridge", "what are the strongest ties of this community", "is this node a hub", "which regions are most tightly coupled") run on lj and orkut in agent sessions under the protocol of {{#m5-06-viewer-ux}}; failures filed as issues; no success rate claimed. A session with people is advisable after 0.1, not a gate
- No frame draws more edges than the cap in force (on a software renderer the decided 600; `design/DECISIONS.md`, "The viewer without a usable GPU") (test), and the shown and omitted weights in the caption equal the file's values exactly (test)
- Selection-to-edges latency from a static file recorded by {{#m5-11-perf-accessibility}}

**Depends on** {{#m1-06-edge-rendering}}, {{#m5-05-viewer-core}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** Approved default: links are drawn only for the selection, as curved ink bands at 55% opacity with width by weight and exact figures in the panel; "strongest links always" is an optional layer; hierarchical bundling is dropped (`design/preview/style/SPEC.md`, `data.html` §4 and §6). The experiment in {{#m1-06-edge-rendering}} still has to show this answers the three user tasks on dense graphs.
