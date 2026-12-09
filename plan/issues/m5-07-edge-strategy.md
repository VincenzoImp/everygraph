---
title: Edges on the map: links for the selection, the Connections panel and the strongest-links layer, with shown against omitted
milestone: F4 · The map
labels: type:feature, area:viewer, P0, risk:high, size:L, lab-evidence
---
**Goal.** The map answers questions about connections without fog: links are drawn for the selection with exact figures, an overview says how the regions on screen connect with nothing selected, a hub never floods the view, and every view says how much weight it shows and omits.

**Context.**
- Edges are the difference between a graph map and a bubble chart, and they were the weakest part of the lab prototype: fog inside giant communities; 90% of edge weight undrawn on orkut at the deepest zoom.
- Decided (`design/DECISIONS.md`): links are drawn only for the selection, as curved ink bands at 55% opacity with width by weight and exact figures in the panel; "strongest links always" is an optional layer; hierarchical bundling is dropped (2026-11-25, `design/preview/style/SPEC.md`, `data.html` § 4 and § 6). With nothing selected, the Connections panel, the per-region glyph, the key of an unnamed region and the ribbons of the strongest-links layer ("Connections with nothing selected", 2026-11-26; `design/preview/style/overview.html`, on real lj and orkut counts from {{#m1-06-edge-rendering}}).
- On lj the 12 heaviest links show 25% of the weight between the 71 top regions, 11 of them touch the largest region, and none of the 10 most tightly coupled pairs is among them (the same row): raw weight alone ranks the wrong pairs, so the panel ranks by coupling.
- Tiles hold no edges (`docs/spec/egmap.md` § 3.7): links for a selection come from `adjacency.*` (per node) and the sibling matrices `matrix.*` (per parent, fetched one parent at a time), both in the fixtures of {{#f4-03-egmap-code-to-spec}}.
- Uncharted's tiles drop edges by length per zoom without accounting (r4 § 1.1): the counter-example for silent omission.

**Design.** Production practice: Graphistry and Cosmograph draw every edge and rely on the GPU, which is the fog; deck.gl's arc and path layers with a data filter; Gephi Lite and sigma.js hide edges while moving and draw the hovered node's; flow maps aggregate by region and rank by significance. We draw aggregates between entities of comparable screen size and exact ego links on demand.
- **Links for the selection**: for a region, bands to its siblings and to its parent's siblings from `matrix.*`, width by weight, the panel's ranked list beside them; for a node, its neighbours from `adjacency.*`, fetched by chunk. Bands are instanced geometry in the renderer of {{#m5-05-viewer-core}}.
- **Hubs**: a node's drawn links are capped; the panel and the caption say "+k more", with k exact from the node's degree. The cap is the software renderer's decided 600 there; on a GPU it is the count the view can show without overdraw past the caption's claim, a function of the viewport, not a constant of the product.
- **Shown against omitted** for every view: the weight drawn and the weight not drawn, each an exact sum from the file; the strongest-links layer reads "showing X% of the edges between regions".
- **The overview without a selection**, as decided: the Connections panel (edges inside against between, the most tightly coupled pairs), the per-region glyph (a meter of the edges kept inside, a tick towards its strongest partner), the key of an unnamed region. Coupling is the edges between two regions over the number expected with the same degrees, computed in the viewer from `matrix.*` and the regions' volumes; two pairs are ordered by exact integer cross-multiplication, never by a rounded quotient, so that the panel's order is the same in every browser.
- **The strongest-links layer**, optional: each total between two regions as a filled ribbon with no outline, never a stroked line, its width from that total, in ink at 37% (dark) and 50% (light). A width from coupling (r10 M4, fabrikant-2004-network) is not the decision: it is a visible change that needs a preview and a new row first (2026-12-06).
- The matrix of the current parent's children comes after 0.1: {{#x-ui-02-coupling-matrix-icicle}}.

**Decisions.** None new for what is drawn: the two rows above decide it. ADR 0018 is amended with what the viewer reads for edges (`adjacency.*`, `matrix.*`) and the hub cap's rule. A change to the approved look (a ribbon by coupling, a matrix view) is a preview and a row first.

**Lane.** Viewer, block 2 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with the structure layer of {{#m5-16-nonvisual-navigation}}: `viewer/`. Built and tested on the fixtures; the evaluation tasks on the lj and orkut maps run in {{#m5-06-viewer-ux}}'s sessions, and the selection-to-edges latency is recorded by {{#m5-11-perf-accessibility}}.

**Acceptance criteria**
- [ ] Selecting a region draws its bands and lists its strongest connections; every weight in the panel, and the shown and omitted weights in the caption, equal the file's values exactly, read from the file beside the page (Playwright on the fixtures)
- [ ] Selecting a node draws its links from `adjacency.*`; a node above the cap draws the cap and says "+k more" with k exact; no frame draws more edges than the cap in force (on a software renderer the decided 600) (Playwright)
- [ ] With nothing selected the Connections panel, the glyphs and the keys show as decided; the panel's most tightly coupled pairs equal a recount by an independent script from the file's `matrix.*` and volumes, in the same order in Chromium and Firefox (test)
- [ ] The strongest-links layer draws filled ribbons and reads "showing X% of the edges between regions" with X from the file's totals (Playwright)
- [ ] The links of a selection are fetched one parent's matrix or one adjacency chunk at a time: the request log of a selection holds no array read in full (Playwright)
- [ ] Ribbons and the meter keep 3:1 against the canvas in both themes (the outline probe of {{#m5-11-perf-accessibility}})

**Depends on** {{#m1-06-edge-rendering}}, {{#m5-05-viewer-core}}

**Design reference (decided 2026-11-25 and 2026-11-26, `design/DECISIONS.md`).** `design/preview/style/SPEC.md`, `data.html` § 4 and § 6 (links for the selection), `overview.html` (the Connections panel, the glyph, the key, the ribbons).
