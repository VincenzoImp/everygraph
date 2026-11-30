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

**Design.**
- In the viewer: a persistent caption (what is shown, what is omitted, what position and distance mean); distinct drawing of `aggregate` and `subcommunity` regions; weak levels and splits drawn as weak (outline style or a caption at that level, as decided with a preview); an "About this map" panel with algorithm, parameters, the per-level numbers of the `levels` array and the provenance of the `source` object (none of it in a summary map, {{#m5-15-summary-export}}).
- In the docs: "how to read an Everygraph map" with do and do-not examples; the limits of community detection (resolution limit, communities in random graphs, weak splits kept for navigation and labelled, r3 T8).
- A "questions to ask of this map" page linked from the plan card, starting from the analyst's goal.
- A reviewer checklist for showcase maps before publication.

**Acceptance criteria**
- [ ] No figure can be exported without its caption (Playwright test on PNG and SVG export).
- [ ] On a configuration-model graph every split is drawn and captioned weak; on lj the top levels are not (Playwright, with the flags of {{#f3-04-level-strength}}).
- [ ] The caption names what distance means, and the documentation page is linked from the viewer.

**Depends on** {{#m5-06-viewer-ux}}, {{#f3-04-level-strength}}, {{#f4-01-egmap-freeze}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The caption strip, the "About this map" panel and the distinct drawing of artefact regions are approved as shown in `design/preview/style/viewer.html`; exported figures always carry the caption (`export.html`). How a weak level looks on the map is new: preview it first and record it in `design/DECISIONS.md`.
