---
title: Honest maps: captions, weak levels on the map, what distance means
milestone: F4 · The map
labels: type:docs, area:map, P0, risk:low, size:S, lab-evidence
---
**Goal.** The map says what it shows, what it omits, what position and distance mean, and which levels and splits are weak, on the map itself and in every exported figure.

**Context.**
- The lab listed how the map can mislead: distances between top-level regions mean little (the top quotient graph is nearly complete); derived regions look like communities; discs cover a small share of the plane (an estimate; DESIGN D17); edges not drawn are not absent.
- Readers take near as related by default (montello-2003-firstlaw: r = .43 to .70 untrained; grouping overrides distance); the caption must say what distance means in the bubble layout (r10 M3).
- Structure strength is hard to see (soni-2018-perception; alnaami-2024-saliency): show a weak level as weak on the map itself, not only in "About this map" (r10 M5).
- Beauty raises trust regardless of correctness (mayr-2019-trust; pandey-2023-trust): aim for calibrated trust; claim no gain in recall or trust from the map style (saket-2015 against borner-2018, r10 M6).
- Modularity-based weak flags are blind on spatial graphs; the strength of each level and split comes from {{#f3-04-level-strength}} (description length per level, weak flag per split), stored in the `.egmap` `levels` array ({{#f4-01-egmap-freeze}} F3). The old "modularity against a shuffled copy" item moved there as its calibration.
- Ribbons by coupling are {{#m5-07-edge-strategy}}'s (r10 M4).

**Design.** Production practice: data journalism's maps carry their legend, source and method in the figure (Datawrapper's and Flourish's exports keep the caption); statistical offices publish "how to read" pages beside each map; no graph viewer found says what its distances mean.
- In the viewer: a persistent caption (what is shown, what is omitted, what position and distance mean), one line of fixed height with "Distance is not a measurement" first and the rest behind the (i) (`design/DECISIONS.md`, "The caption strip: one line"); distinct drawing of `aggregate` and `subcommunity` regions; weak splits drawn as decided (`design/DECISIONS.md`, "Weak splits on the map": the parts dashed 4 on 3 off over half the tint, a dashed line inside a parent whose parts are not drawn yet, the caption key whenever one is on screen, the panel naming the stored statistic with both lengths); an "About this map" panel with algorithm, parameters, the per-level numbers of the `levels` array and the provenance of the `source` object (none of it in a summary map, {{#m5-15-summary-export}}).
- In the docs: "how to read an Everygraph map" with do and do-not examples; the limits of community detection (resolution limit, communities in random graphs, weak splits kept for navigation and labelled, r3 T8).
- A "questions to ask of this map" page linked from the plan card, starting from the analyst's goal.
- A reviewer checklist for showcase maps before publication.

**Decisions.** None new: the caption's line, the weak splits and the words are decided (`design/DECISIONS.md`, rows of 2026-11-30: "The caption strip: one line", "Weak splits on the map", "What the map's words say"). The docs pages follow the claim rules of `docs/research/README.md` H4.

**Lane.** Viewer, block 4 (`docs/ROADMAP.md`, "F3's and F4's lanes"): `viewer/` and the docs pages. After {{#m5-06-viewer-ux}} (the panel and the figure export), {{#f4-01-egmap-freeze}} (the weak flag per split in the file) and F3's {{#f3-04-level-strength}}.

**Acceptance criteria**
- [ ] No figure can be exported without its caption (Playwright test on PNG and SVG export).
- [ ] On a configuration-model graph every split is drawn and captioned weak, also before its parts are drawn; on lj the top levels are not (Playwright, with the flags of {{#f3-04-level-strength}}).
- [ ] At 900 px and at 1920 px the caption stays one line, its first part is the distance warning, and the (i) lists every part (Playwright).
- [ ] The caption names what distance means, and the documentation page is linked from the viewer.
- [ ] Every figure of "About this map" (the method, the parameters, the per-level numbers, the provenance) equals the file's `source` and `levels`, and a summary map shows none of the provenance (Playwright, reading the file beside the page)
- [ ] The docs pages exist: "how to read an Everygraph map" with do and do-not examples, "questions to ask of this map", and the reviewer checklist for showcase maps; each claim in them names its source or is marked as not evaluated

**Depends on** {{#m5-06-viewer-ux}}, {{#f3-04-level-strength}}, {{#f4-01-egmap-freeze}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The caption strip, the "About this map" panel and the distinct drawing of artefact regions are approved as shown in `design/preview/style/viewer.html`; exported figures always carry the caption (`export.html`). How a weak split looks and how the caption fits one line are decided and shown in `viewer.html` (open "Unlabelled cluster B": `#select=6`) and `data.html` § 4, "A weak split" (`design/DECISIONS.md`, rows of 2026-11-30).
