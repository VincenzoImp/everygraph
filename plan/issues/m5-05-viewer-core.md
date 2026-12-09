---
title: A map file is drawn and navigated in the browser: the viewer's reader, tile loader and WebGL 2 renderer
milestone: F4 · The map
labels: type:feature, area:viewer, P0, risk:medium, size:L, lab-evidence
---
**Goal.** The viewer package: a TypeScript reader of `.egmap`, a tile loader over HTTP range requests and a WebGL 2 renderer that draws regions, nodes and labels as the tiles say, with continuous zoom, from a static file, on a GPU or on a software renderer. It is built on the fixture maps of {{#f4-03-egmap-code-to-spec}}, so it starts beside the layout and the tile builder.

**Context.**
- The lab viewer (`9f0476a5d069:lab/e-map`) shows a dependency-free WebGL 2 page is enough for regions, nodes and edges with smooth zoom. It also showed what to fix: animated zooms fetch every intermediate level (up to 146 tiles per step) and there is no usable software-rendering path. GPU in headless Chromium needed `--use-angle=gl-egl`.
- Decided: data tiles and a dependency-free WebGL 2 viewer (ADR 0018); MapLibre and deck.gl are not the core renderer (bundle size; `docs/spec/egmap.md` § 10); labels are chosen at build time with their zoom intervals, so the viewer runs no collision engine (`docs/research/sota-review-2026-11.md` S12); the payload is ours, not MapLibre Tile (§ 10).
- No TypeScript package and no browser check exists in the repository yet: `design/system/` is the only npm package, and `tools/gate.sh` runs no browser. Where the viewer lives and how it is checked is this issue's first decision.
- WebGL loses its context when GPU memory runs out (sengupta-2025-webgpu; r4 § 6).

**Design.** Production practice: deck.gl (a GPU attribute filter with a soft range; layers as pure functions of props), sigma.js (reducers: drawing as a pure function of state), cosmos.gl (per-channel typed arrays), Mapbox GL and MapLibre (tile loading by viewport with cancellation, an LRU cache, parent tiles drawn while children load, decode in workers), PMTiles' JS client (one request for the head, then directories and tiles by range).
- **The package** is `viewer/` (`@everygraph/viewer`, private until the release): TypeScript in strict mode, no runtime dependency; development dependencies (the compiler, a bundler, Playwright) pinned by a lock file and installed with `npm ci` into an ignored directory. It builds one ES module and one self-contained `viewer.html`, and needs no build step to be used. Its checks are one script that `tools/gate.sh` calls as a lane when `viewer/`, `design/system/` or the fixtures change, and one job of the hosted CI; the browsers come from Playwright's pinned download, in an ignored directory (`docs/WORKER.md` § 4).
- **The reader** of `docs/spec/egmap.md` (moved from {{#m5-02-tile-format}}): header, directories, section table, second-level tables, chunks and the tile payload as typed-array views. It is a reader of untrusted bytes: every declared size is checked against the bytes that hold it before anything is allocated, as § 9 says, and an unknown array, block or metadata key is skipped.
- **The tile loader**: range requests with coalescing of adjacent ranges, an LRU cache sized to the device, cancellation of stale requests and throttling during animation; an animated zoom fetches only the tiles of the target zoom that cover the viewport. Tile decode runs in workers (r4 § 6).
- **The renderer**: instanced discs for regions and nodes, the outlines by rank, labels drawn as the tile says and faded over their zoom intervals, cross-fade from parent to children so zooming is continuous; per-channel typed arrays per tile; a GPU attribute filter with a soft range for dimming and filters; drawing as a pure function of the view state, so that the URL, the tests and Back/Forward drive the same function.
- **One data-source interface**: a static URL and a local file through the `File` API; the live engine of {{#m5-08-live-mode}} (0.2) adds a third later.
- **Without a usable GPU**, as decided (`design/DECISIONS.md`, "The viewer without a usable GPU"): without WebGL 2 the viewer draws nothing and shows the decided text; on a software renderer it shows the decided notice, draws a frame only when something on screen changes, at half resolution while the view moves, and at most 600 edges and 600 nodes per frame, counting what the caps leave out in the caption. Frame-time-driven caps are not built.
- **GPU memory**: tile and chunk caches sized to the device; `webglcontextlost` and `webglcontextrestored` handled, with the view rebuilt from the caches. The imposter rule (draw the nearest cached ancestor) degrades the picture, never the interaction.
- Embeddable as a web component and as an ES module; hi-DPI, touch and trackpad gestures.
- Styles, fonts, icons and the mark come from `@everygraph/style` (`design/system/`, {{#m5-14-design-system}}); the canvas reads the same tokens; no literal colour in the viewer's stylesheets.

**Decisions.** A new ADR, "The viewer package and its checks": the package's place and name, the no-runtime-dependency rule and what counts as one, the pinned toolchain, the browsers and renderers the gate runs (Chromium and Firefox headless, software rendering), how the gate and the hosted CI call it, and where its results go. ADR 0018 keeps the choice of data tiles and of an own renderer. The selection, the panels and the URL are {{#m5-06-viewer-ux}}'s; edges are {{#m5-07-edge-strategy}}'s.

**Lane.** Viewer, block 1 (`docs/ROADMAP.md`, "F3's and F4's lanes"): `viewer/`; no crate. The gate's lane and the hosted job are one line of `tools/gate.sh` and one job under the `ci-yml` lock: if the lane cannot hold them, the coordinator's tools pull request adds them from this lane's script. After {{#f4-03-egmap-code-to-spec}} (the fixtures).

**Acceptance criteria**
- [ ] The ADR is written, and the package's checks run in `tools/gate.sh` and in the hosted CI on a pull request that touches `viewer/`
- [ ] The TypeScript reader gives the same values as `tools/egmap.py` on every fixture of `tools/check_egmap_readers.py` (a dump compared value by value), and skips the unknown array and family of the unknown-code fixture
- [ ] Hostile input: the reader replays the corpus of the `.egmap` fuzz targets ({{#m2-30-fuzz-ci}}) and, on each file, accepts or refuses as the Rust reader does, with its typed error and no allocation above the caps of § 1 (a differential test)
- [ ] The package has no runtime dependency (a check of `package.json` and of the built module's imports), and its bundle size is printed by the check and recorded in the pull request
- [ ] An animated zoom fetches only tiles of the target zoom that cover the viewport, never intermediate levels; a stale request is cancelled (request-log tests in Playwright)
- [ ] What is drawn is what the tile says: on each fixture, at each zoom of a scripted dive, the set of regions, nodes and labels on screen equals the set the tiles of the viewport hold at that zoom, read from the file beside the page (Playwright; the entity under each sampled pixel through the picking buffer)
- [ ] Forcing a context loss (`WEBGL_lose_context`) in Playwright: the view comes back with no reload
- [ ] With WebGL 2 disabled the decided refusal text shows and nothing is drawn; on a software renderer the decided notice shows, no frame is drawn while nothing changes, and no frame draws more than the decided caps, with the rest counted in the caption (Playwright with the GPU disabled)
- [ ] The same fixture opens from a static server that answers only range requests and from a local file through the `File` API (Playwright)
- [ ] It mounts as a web component and as an ES module in a page with no build step (Playwright)
- [ ] `design/system/tools/lint_colours.py` passes on the viewer's stylesheets
- [ ] Tier-2 review of the reader (untrusted bytes); the coordinator's read for the rest

**Depends on** {{#f4-03-egmap-code-to-spec}}, {{#m5-14-design-system}}, {{#f4-02-selection-model}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The visual target is `design/preview/style/viewer.html` (navigable) with the tokens in `design/system/tokens.css`: dark canvas by default, bubbles, region outlines by rank (2 px top-level, 1.5 px below, 1 px for leaf communities) in the hue family of the top-level region, with a tint of 12% / 5% when open / none when covering the view, weak splits dashed over half the tint, labels with the count in monospace and a canvas-colour halo, smallest map text 12 px, each clause of a selection as a double ink ring of 2 px rings with the rest dimmed to 60% (`design/DECISIONS.md`, rows of 2026-11-30). The first-view bytes, the frame times and the comparison with other viewers on built maps are {{#m5-11-perf-accessibility}}'s.
