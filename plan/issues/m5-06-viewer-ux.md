---
title: An analyst inspects, searches, colours, shares and goes back in the viewer, with every number from the file
milestone: F4 · The map
labels: type:feature, area:viewer, P0, risk:medium, size:L
---
**Goal.** The viewer an analyst uses: inspect a region or node with exact numbers, search, colour by region or by a result, go back and forward, share a view, export a figure with its caption. Every number shown traces to a value in the file.

**Context.**
- Approved design: `design/preview/style/viewer.html` and its 21 captured states (Design reference below).
- r10 (`docs/research/review-2026-12/r10-users/synthesis.md` § 3, § 4, § 6, § 7, § 9) adds, for 0.1:
  - **W1**: Back and Forward as undo and redo over view states (heer-2008-collaborative; Trrack's URL sharing is a stub in its v2 code). Evidence for elaborate history views is thin or negative (block-2022-provenance; narechania-2025).
  - **W2**: "copy as code" for the current selection (dunne-2012-graphtrail), so a viewer path can be replayed in the notebook.
  - **W6**: a ranked "top nodes by measure" list per selection, linked both ways with the map (perer-2008-statistics; bonsignore-2009-nodexl), is 0.2, with the distribution of a measure: {{#v02-04-linked-distribution-views}}.
  - **W7**: search hits show their context size ({{#m5-04-search-index}}).
  - **A3**: the focused region's name and count next to the focus, for magnifier users (wang-2024-lowvision n = 11; sechayk-2026-oncursor n = 22).
  - **M1**: region colour must not suggest a false "related" (fabrikant-2006-regions; dated, one study). Decided: a hue family per top-level region (`design/DECISIONS.md`, "Region colours: a hue family per top-level region"); {{#f4-01-egmap-freeze}} writes it into the spec (F10).
- The design review of 2026-11-30 drove the viewer preview with Playwright and decided its open choices; its rows in `design/DECISIONS.md` (all dated 2026-11-30) are the brief for the selection, the colours, the outlines, the caption and the smaller rules below.
- Agent sessions find a different and smaller set of problems than people and inflate success: GPT-4 heuristic evaluation recall 0.38 at precision 0.60 (duan-2024-uifeedback Table 2); agent success 77.8% against a 451-person baseline of 63.6% (zhou-2026-sim2real). "≥ 4 of 5 sessions succeed" passes with probability 0.53 when the true rate is 0.7 (r10 S1). So agent sessions are problem finders, never a success rate (r10 E1–E4).

**Design.** Production practice: Graphistry and Cosmograph (a panel of exact figures beside the canvas, filters and a legend that drive the GPU's filter), Gephi Lite and sigma.js (search with fly-to, state in the URL), kepler.gl and deck.gl (the view state as one serializable object, which is what the URL and the history hold), Mosaic and Vega-Lite for selections ({{#f4-02-selection-model}}).
- Selection panel for a region or node: exact counts, strongest neighbours with weights, path in the hierarchy, node properties; "shown X of Y" wherever something is omitted. Selection, highlight and filter follow {{#f4-02-selection-model}}.
- **The selection is clauses joined by "or"** (`design/DECISIONS.md`, "The selection: clauses joined by "or""): a click replaces it, Shift+click adds or removes a clause, Shift+click on empty space does nothing, Shift+Enter in search adds the result. The URL keeps each clause once. The view fits every clause, and a clause outside the view gets a marker at the map's edge. The panel says the selection in words, counts the union exactly (addresses, transfers inside, transfers to or from outside), lists the clauses as rows that are buttons and fly without changing the selection, gives each clause a "Remove *name* from the selection" button with a 24 px target, and copies the selection as code with each clause's name as a comment (W2). It says that connections and paths are for one thing.
- Opening the panel from a click keeps what was in view, scaled into the free area beside it. A name drawn beside its region selects the region.
- Search box with exact and prefix search, keyboard navigation, fly-to; hits with context (W7).
- Breadcrumb and "zoom to parent / siblings".
- Colour modes: by region (a hue family per top-level region: the anchors `--d1`…`--d9` reused only by regions that do not touch, grey `--d10` for aggregates and for regions whose most common label is "none"; `design/preview/style/viewer-assets/region-family.js` is the reference algorithm, which the viewer runs until {{#f4-01-egmap-freeze}} F10 says what the file's `colour` field holds; every pair of top-level regions that touch keeps the floors of `data.html` § 1), by any level, by a node property or a result through `layers.*` ({{#f4-01-egmap-freeze}} F4); legend; palettes that pass the simulated colour-vision-deficiency floors (claim that, not "colour-blind safe"; angerbauer-2022-cvd).
- Outlines by rank (`design/DECISIONS.md`, "Outlines by rank"): 2 px for top-level regions and the selection rings, 1.5 px below, 1 px for leaf communities, aggregates and circles under 9 px; 3:1 against the canvas.
- W1: a browser history entry for each meaningful view change (selection, fly-to, colour mode, level), replaced for pan and zoom; a short map identifier in the URL, so a link opened on another map says so.
- A3 focus context: the focused region's name and count beside the focus, as `design/preview/style/map-states.html` § V1 draws it, after its row.
- URL state: position, zoom, selection clauses (`select=` and `also=`) and colour mode.
- PNG and SVG export with caption and scale ({{#m5-12-honest-map}}).
- Empty and error states: a slow network, a file that is not a map or is damaged, a later format version, a link made on another map, an unsupported browser (the decided WebGL 2 text). Their words and look are `design/preview/style/map-states.html` § V3, after its row.
- Keyboard model as decided (`design/DECISIONS.md`, "The map's keyboard model"): arrows move through the structure (`foundations.html` § 9), Shift+arrows pan, `/ + - 0` act only while the map has focus. The preview `viewer.html` follows this model; Enter zooms into the selection.
- Agent-session protocol, written as a `design/DECISIONS.md` row (r10 E1–E4): the agent acts in the viewer and reads the accessibility tree and panels for every count and identity, screenshots only for the overall look; success is checked by a script against the expected end state (selected region id, panel text), never by the agent; two independent judge runs with their agreement reported; Nielsen's ten plus Chartability (elavsky-2022-chartability); the model and version recorded; a failure is first checked by a person; keystroke-level-model time is a path cost only, never a novice time.
- Calibrate the sessions once (r10 E3): plant known defects in a copy of the viewer (a missing focus ring, an off-by-one caption count, an Esc trap) and count how many the sessions find.

**Decisions.** No ADR changes. Rows of `design/DECISIONS.md`, each before its box is built: the agent-session protocol (below); A3's focus context (`map-states.html` § V1); the error states (§ V3). The rest is decided (the rows of 2026-11-30 and 2026-12-01).

**Lane.** Viewer, block 3 (`docs/ROADMAP.md`, "F3's and F4's lanes"): `viewer/`. After {{#m5-05-viewer-core}} and, for the search box and the sessions on built maps, {{#m5-04-search-index}}. "Copy as code" is tested against Python's selection API when {{#f5-01-python-core}} has it: until then that box stays open and the lane's next block takes it.

**Acceptance criteria**
- [ ] Every number in the panel, the caption and the legend traces to a value in the file (Playwright test reading the file beside the page).
- [ ] Back and Forward restore the previous selection, colour mode and level; Shift+click on empty space leaves the selection unchanged (Playwright).
- [ ] A URL with a repeated clause counts it once; the view of a multi-clause URL contains every clause (Playwright).
- [ ] A clause can be added, removed and flown to with the keyboard alone (Shift+Enter in search, Tab to the rows and the remove buttons) (Playwright).
- [ ] Every pair of top-level regions that touch keeps ΔE 15 for normal vision and 8 under simulated protanopia, deuteranopia and tritanopia on the lj and orkut maps, and every outline 3:1 against the canvas (test reading the drawn colours).
- [ ] The tasks "find a node", "describe its community", "find what connects two regions", and the edge tasks of {{#m1-06-edge-rendering}} ("which regions does X bridge", "what are the strongest ties of this community", "is this node a hub", "which regions are most tightly coupled"), are run on the lj and orkut maps by 5 agent sessions under the protocol above; each failure is filed as a box of {{#f4-71-viewer-findings}} or as polish; no success rate is published. A session with people is advisable after 0.1, not a gate
- [ ] The seeded-defect calibration is recorded: defects found and missed.
- [ ] axe-core and the probes of {{#m5-11-perf-accessibility}} run on every state the tasks reach.
- [ ] Each error state shows its decided words and a way forward, and none leaves a blank canvas: a truncated file, a file of a later major version, a server without range requests, a link whose map identifier is another map's (Playwright, with seeded files)
- [ ] The focus context shows the focused region's name and exact count beside the focus at 200 % and 400 % browser zoom (Playwright)
- [ ] "More like this" (`docs/api-sketch.md` § 3.8): from a selected node, each step replaces the `point` clause with one on the next larger region, up to the top, and the panel captions the resolved clause in words, never only the step (Playwright) (2026-12-06)
- [ ] "Copy as code" writes `m.select(...)` with one argument per clause, a region as `m.region("5")` (§ 3.8, the `point` row), and the copied code runs against the same map in Python (test with {{#f5-01-python-core}}'s selection API) (2026-12-06)

**Depends on** {{#m5-05-viewer-core}}, {{#f4-03-egmap-code-to-spec}}, {{#m5-04-search-index}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** Approved as shown in `design/preview/style/viewer.html` and its 21 captured states: plan card before starting, breadcrumb and level indicator, inspection panel (kind, exact counts, ranked strongest connections with exact weights, actions), search with fly-to, path with an "avoid hubs" toggle off by default, colour by region / attribute / metric with a legend, share dialog, compact density as a preference, and the caption strip always visible. Components and their states are in `components.html`. Decided after the design review and shown in `viewer.html`: the selection as clauses with copy as code (W2), Back as undo (W1), the region colours, the outlines by rank, the one-line caption and the panel that keeps the view (`design/DECISIONS.md`, rows of 2026-11-30); try `viewer.html#select=5&also=10,7`. A3 and the error states add visible elements: `design/preview/style/map-states.html` § V1 and § V3 draw them for the owner's choice, and each is recorded in `design/DECISIONS.md` before it is built (CLAUDE.md § 8). The time strip is 0.2 ({{#m5-13-attribute-overlays}}).
