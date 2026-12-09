---
title: Every region of the map is reached and described with the keyboard and the accessibility tree
milestone: F4 · The map
labels: type:feature, area:viewer, P1, risk:medium, size:M
---
**Goal.** A keyboard and screen-reader user can reach and understand every region of the map through a navigable structure, with the table kept beside it, and the docs claim only what was checked.

**Context.**
- The viewer today exposes one `<canvas aria-label>` and an `aria-live` panel (`design/preview/style/viewer.html`).
- Corrected citation (r10 N0; sharif-2021-screenreader § 6.1–6.2, Tables 4–5): the "211% more time, 61% lower accuracy" figure pools charts with a title only, with nothing, and with a hidden table; no condition had descriptive alt text plus a table. With a table, screen-reader users reached 73% against 86%. zong-2022-screenreader § 6.1 calls alt text plus tables "a good baseline". Do not cite the 211%/61% as "alt text plus a table fails".
- What holds across the studies read (r10 § 5): a structure to navigate, the table kept beside it, the position spoken ("3 of 64"), summary first, the level spoken only on change. The tree is guidance, not a measured gain: in Zong's 13-person study the tree prototypes were harder to learn than the table and better on no item. Zong's prototypes speak through `aria-live`, not an ARIA tree, because nested ARIA structures are poorly supported. Data Navigator renders only the focused node and was measured up to 20,300 points; "suits millions of marks" is an extrapolation.
- Our hierarchy has the right shape: with a fan-out cap of 64, a root-to-node path on Friendster is about 5–6 steps (64^4 = 16.7 M, 64^5 = 1.07 B; arithmetic).
- Nobody has studied blind or low-vision access to a large zoomable network map.

**Design.** Production practice: Data Navigator (a navigable structure beside the drawing, only the focused node rendered), Chart Reader and VoxLens (position, summary first, computed answers), the WAI-ARIA tree and grid patterns; Highcharts' and Observable Plot's accessible tables beside a chart.
- A structure layer that renders only the focused region and its siblings into the DOM. Choose ARIA tree or a live region on purpose, with a small Playwright comparison of what each announces in Chromium and Firefox, and record the choice in `design/DECISIONS.md`.
- Keys by the keyboard model (`design/DECISIONS.md`, "The map's keyboard model"): arrows down and up through levels, sideways between siblings ordered by size; targeted moves through search and the breadcrumb. **N7**: the model sends Home to the root, the WAI-ARIA tree pattern and Chart Reader send it to the first sibling (w3c-2026-apg); decide in a DECISIONS row.
- **N1** a verbosity toggle and a re-read key ("where am I"); Home/End/Page keys; a cue at the ends of a list (thompson-2023-chartreader, srinivasan-2023-azimuth).
- **N2** computed answer keys: largest child, strongest link, total (sharif-2022-voxlens: question and answer was 71.9% of mode use).
- **N3** "jump to the most connected sibling" (elavsky-2023-datanavigator § 3.1.2; biggs-2022-audiom: 6 of 13 asked for it).
- **N4** an optional computed level-3 sentence (a trend or shape) in the description template; never level 4 (lundgard-2022-fourlevel).
- **N5** a short delta on each move, the full description on request, and "zooming in shows …" (li-2024-altgeoviz).
- **N6** a sortable children table for every region; local questions answered by lists, global ones by the tree and computed answers (yang-2020-tactilenetwork).
- **N8** interface feedback (focus moved, level changed) distinct in wording from data feedback (chundury-2022-sensory D4).
- Description template: kind, exact count, position among siblings, strongest connection with its weight, "shown X of Y"; the caption of the selection model is the accessible description of a selection ({{#f4-02-selection-model}}).
- The canvas highlights the focused region, so a sighted helper and a screen-reader user see the same place.
- Build the structure layer so that a drawn icicle of the same tree can use its DOM and keys later ({{#x-ui-02-coupling-matrix-icicle}}, after 0.1).
- Sonification is deferred: no evidence on maps.

**Decisions.** Rows of `design/DECISIONS.md`, each before its box is built: ARIA tree or live region, from the Playwright comparison (non-visual: Claude's choice, recorded with its reason); what Home does (N7); the visible parts — the focused region's highlight, the children table, the verbosity toggle — and the words that are announced, as `design/preview/style/map-states.html` § V2 draws and lists them for the owner. No ADR changes.

**Lane.** Viewer (`docs/ROADMAP.md`, "F3's and F4's lanes"): `viewer/`. The structure layer, its keys and its announcements are built in block 2 with {{#m5-07-edge-strategy}}, on the fixtures, so that the renderer and the panels grow around it; the sessions on the lj map and the docs' wording close the issue in block 4, after {{#m5-06-viewer-ux}}'s protocol exists.

**Acceptance criteria**
- [ ] Every region of the fixture maps, and of the lj map can be reached and described with the keyboard alone (Playwright): at every step the accessibility tree or the live region gives the position ("3 of 64") and the counts; axe-core reports no violation.
- [ ] N1–N8 each have a Playwright test of what is announced.
- [ ] Agent sessions with only the keyboard, the accessibility tree and the announced text run the tasks of {{#m5-06-viewer-ux}} under its protocol on the lj map; each failure is a box of {{#f4-71-viewer-findings}} or polish; no success rate claimed.
- [ ] The description of a region and of a selection is built from the file's values by the same function as the panel's sentence: a test compares the announced counts with the file on every region of the fixtures
- [ ] The docs say "navigable with the keyboard and the accessibility tree", and "usable with a screen reader" only after a session with screen-reader users (advisable after 0.1; owner's hands for the people).
- [ ] The 211%/61% citation is corrected wherever it appears (`rg 211%`).

**Depends on** {{#m5-05-viewer-core}}, {{#m4-07-map-hierarchy}}, {{#f4-02-selection-model}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The keyboard model row; `design/preview/style/foundations.html` § 9 (arrows move between regions, Enter opens one, Esc goes up). Anything visible this adds (the structure layer's focus, the table, the toggle) follows `components.html` and is drawn in `design/preview/style/map-states.html` § V2 for the owner's choice; it is built after its row.
