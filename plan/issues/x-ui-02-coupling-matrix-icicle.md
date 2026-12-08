---
title: The coupling matrix of a parent's children, and a linked icicle of the region tree
milestone: 0.x · Interfaces
labels: type:feature, area:viewer, P2, risk:medium, size:L, later
---
**Goal.** Two views beside the map answer what the map cannot: how tightly the children of one region couple with each other (a matrix), and how two regions relate in the hierarchy (an icicle of the region tree). Both are linked both ways with the map, and the icicle is also the tree a keyboard or screen-reader user walks.

**Context**
- The map is a containment layout: positions between top-level regions mean nothing, and structure tasks (the relation of two regions, a common ancestor, depth) are about 2× slower in a treemap than in an icicle (woodburn-2019-hierarchyeval, n = 12; r4 § 7 table of views, `docs/research/review-2026-12/r4-maps/synthesis.md`).
- r4 rates a sibling matrix per parent (at most 64 rows by the fan-out cap) as adequate and small in cost for "how tightly do these regions couple"; production practice ZAME and Okoe et al. 2017.
- The matrix is designed: `design/preview/style/overview.html` on real lj and orkut counts, recorded in `design/DECISIONS.md`, "Connections with nothing selected" (coupling = edges between two rows over the number expected with the same degrees, six fixed steps, spectral order, a "+N" row for children under 0.1 % of the parent, a keyboard grid). The matrices of every parent cost 11.2 MB on lj and 8.5 MB on orkut, fetched one parent at a time (`9f0476a5d069:lab/m1-06-edge-rendering/results/`). The design review of 2026-11-30 placed it after 0.1 (`design/DECISIONS.md`, "Views beside the map that are not designed yet"); the Connections panel, the glyphs and the ribbons stay in {{#m5-07-edge-strategy}}.
- The non-visual structure layer of {{#m5-16-nonvisual-navigation}} renders the focused region and its siblings for screen readers; an icicle is the same tree drawn, so a sighted keyboard user and a screen-reader user follow one path.

**Design**
- Production practice first: Mosaic and Vega-Lite linked views; the icicle of DaisyDisk and of browser performance tools (one row per depth, width by size).
- **Matrix**: as in `overview.html`, opened from the Connections panel over the map, one parent at a time from the `.egmap` quotient of that parent; a cell selects the pair (two `point` clauses, {{#f4-02-selection-model}}) and draws its links; the row under the pointer or the focus reads out its exact count.
- **Icicle**: one row per level, width by addresses, the region colours of the map (`design/DECISIONS.md`, "Region colours: a hue family per top-level region"), aggregates hatched, weak splits dashed; it shows the path from the root to the focus and the focus's children, not the whole tree; a click selects, Shift+click adds a clause, and the map flies there; a selection on the map highlights its row.
- The icicle's DOM is the structure layer of {{#m5-16-nonvisual-navigation}}: the same nodes, the same keys (the keyboard model row of `design/DECISIONS.md`), the same position words ("3 of 64").

**Acceptance criteria**
- [ ] Each matrix cell's count equals the edges between the two regions recomputed from the graph, on lj and orkut (test).
- [ ] A cell or an icicle row selects on the map, and a map selection highlights them (Playwright).
- [ ] On lj, every region reached by the icicle with the keyboard alone is announced with its position and counts, as m5-16's structure layer announces it (Playwright, accessibility tree).
- [ ] An agent session under the protocol of {{#m5-06-viewer-ux}} runs "which regions are most tightly coupled" and "what do these two regions have in common" with and without the views; failures filed as issues, no success rate published.
- [ ] A preview for the icicle under `design/preview/` and a `design/DECISIONS.md` row exist before it is built (CLAUDE.md § 8).

**Depends on** {{#m5-07-edge-strategy}}, {{#m5-16-nonvisual-navigation}}, {{#f4-02-selection-model}}, {{#m8-08-release}}

**Design reference.** The matrix: `design/preview/style/overview.html` (open the matrix from the Connections panel) and `design/DECISIONS.md`, "Connections with nothing selected". The icicle is not designed yet: make a preview first, in the style of `viewer.html` and `components.html`.
