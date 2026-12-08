---
title: Viewer core: WebGL2 renderer and tile loader
milestone: F4 · The map
labels: type:feature, area:viewer, P0, risk:medium, size:L, lab-evidence, later
---
**Why.** The lab viewer shows a dependency-free WebGL2 page is enough for regions, nodes and edges with smooth zoom. It also showed what to fix: animated zooms fetch every intermediate level (up to 146 tiles per step) and there is no usable software-rendering path.

**Scope**
- [ ] TypeScript package with no runtime dependencies in the core; instanced rendering of regions, nodes and edges; text labels drawn as the tile says: the tile format ({{#m5-02-tile-format}}) stores labels chosen at build time with their zoom intervals, so the viewer only fades them in and out and runs no collision engine (decided 2026-11-26, `docs/research/sota-review-2026-11.md` S12)
- [ ] The TypeScript reader of `docs/spec/egmap.md` (moved from {{#m5-02-tile-format}}): header, directories, section table, chunks and the tile payload as typed-array views; checked against `tools/egmap.py` on the samples of `tools/check_egmap_readers.py`. The payload is ours, not MapLibre Tile: the question is closed (`docs/spec/egmap.md` § 10)
- [ ] Tile loader over HTTP range requests with request coalescing, an LRU cache, cancellation of stale requests and throttling during animation
- [ ] Level-of-detail transitions (cross-fade parent → children) so zooming feels continuous
- [ ] Pluggable data source: static file and local file via `File` API, behind one interface that the live engine of {{#m5-08-live-mode}} (0.2) adds to later
- [ ] Without WebGL 2 the viewer draws nothing and shows the text of `design/DECISIONS.md` ("The viewer without a usable GPU", 2026-11-26); on a software renderer it shows the notice "Drawing without graphics acceleration: the map shows fewer links and nodes to stay responsive.", draws a frame only when something on screen changes, draws at half resolution while the view moves and at full resolution once it stops, and draws at most 600 edges and 600 nodes per frame, counting what the caps leave out in the caption. Frame-time-driven caps are not built: the decision rejected them (they oscillated and left 20 edges on screen)
- [ ] GPU memory: tile and chunk caches sized to the device; `webglcontextlost` and `webglcontextrestored` handled, with the view rebuilt from the caches (sengupta-2025-webgpu: WebGL loses its context when GPU memory runs out; r4 § 6). The imposter rule (draw the nearest cached ancestor) degrades the picture, never the interaction
- [ ] Tile decode off the main thread, in workers (r4 § 6: still unplanned)
- [ ] Three techniques taken from production renderers (r4 § 6): a GPU attribute filter with a soft range (deck.gl's data filter), drawing as a pure function of state (sigma.js reducers), per-channel typed arrays per tile (cosmos.gl). MapLibre and deck.gl are not the core renderer (bundle size; `docs/spec/egmap.md` § 10)
- [ ] Embeddable as a web component and as an ES module; no build step required to use it
- [ ] Hi-DPI, touch and trackpad gestures
- [ ] Styles, fonts, icons and the mark come from `@everygraph/style` (`design/system/`, {{#m5-14-design-system}}); the canvas reads the same tokens; no literal colour in the viewer's stylesheets (`design/system/tools/lint_colours.py` passes)

**Acceptance**
- Bytes and requests of the first view on lj and on the Friendster map recorded, against the lab viewer's 152 KB in 18 requests on lj
- An animated zoom fetches only tiles of the target zoom that cover the viewport, never intermediate levels (request-log test in Playwright)
- Forcing a context loss (`WEBGL_lose_context`) in Playwright: the view comes back with no reload
- The TypeScript reader gives the same values as `tools/egmap.py` on every sample of `tools/check_egmap_readers.py`
- Frame times are measured by {{#m5-11-perf-accessibility}}

**Pointers.** `9f0476a5d069:lab/e-map` viewer; GPU in headless Chromium needed `--use-angle=gl-egl`.

**Depends on** {{#m5-03-tile-builder}}, {{#m5-14-design-system}}, {{#f4-02-selection-model}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The visual target is `design/preview/style/viewer.html` (navigable) with the tokens in `design/system/tokens.css`: dark canvas by default, bubbles, region outlines by rank (2 px top-level, 1.5 px below, 1 px for leaf communities) in the hue family of the top-level region, with a tint of 12% / 5% when open / none when covering the view, weak splits dashed over half the tint, labels with the count in monospace and a canvas-colour halo, smallest map text 12 px, each clause of a selection as a double ink ring of 2 px rings with the rest dimmed to 60% (`design/DECISIONS.md`, rows of 2026-11-30).
