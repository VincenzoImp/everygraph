---
title: How strong is each level: description length per level and a weak flag per split
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P0, risk:medium, size:M
---
**Goal.** Every stored hierarchy says, per level and per region split, whether it is supported structure or only a subdivision for navigation. The map then draws and captions weak splits as weak ({{#m5-12-honest-map}}), and the `.egmap` levels array carries the flag ({{#f4-01-egmap-freeze}}, item F3).

**Context.**
- A map is descriptive: it may keep a split that a significance test rejects, because the user still needs to zoom, but it may not present that split as a finding (r3 T8; schaub-2017-facets § VI; park-2024-wellconnected).
- Modularity-based flags are blind on spatial graphs: roads are highly modular from geometry alone (guimera-2004-fluctuations Eq. 4–6). Traag's random baseline ⟨S⟩ ≈ n log n is a conjecture from simulations with n ≤ 10^4 (traag-2013 § II-D). So neither can be the flag alone (r3 T7).
- Description length per level comes free from the quotients the hierarchy already stores: the microcanonical degree-corrected SBM description length (peixoto-2017-microcanonical Eq. 13) costs O(quotient entries). A level whose description length is not shorter than its parent's adds no supported structure (r3 T12; `r3-communities/synthesis.md` § 4, step 0). Independent support: iNDL separated structure from no structure on 23 graphs where modularity stayed positive (dey-2025-landscape).
- Production practice: clust-libreville-rs computes these scores from the quotient graph (`src/assess.rs`, code read, r3); graph-tool's nested SBM inference minimizes the same description length.
- m5-12 asked for "modularity against the same graph with edges shuffled at fixed degrees". That calibration is step 2 below; it moves here.

**Design.**
1. **Experiment first, r3 E5** (`r3-communities/synthesis.md` § 5): on lj, orkut, roadNet-CA and web-google, and on degree-preserving rewired copies (one seeded double-edge-swap pass) and a configuration-model graph: description length and label surprise per level (Poisson tail of internal edges under the configuration model), the ER bound (guimera-2004 Eq. 19) and Traag significance. The method is kept if rewired copies are flagged at every level and the real graphs are not flagged at the top levels; otherwise write what fails and choose from the result.
2. **Product.** Computed at hierarchy write time from the stored quotients: description length per level, label surprise per region, and a `weak` flag per split (the rule chosen in step 1). Stored in the hierarchy result (`docs/spec/eg-communities.md` gains the fields).
3. **Calibration** by a rewired copy is an option of the map build, not the default: it costs one extra solve per region.
4. ADR 0016 amendment: weak splits are kept and labelled, never drawn as communities.

**Decisions.** ADR 0016 is amended (step 4) with the rule chosen from E5 and its table. `docs/spec/eg-communities.md` gains the per-level and per-split fields (the `eg-format` lock by that path); {{#f4-01-egmap-freeze}} copies them into the map file. The rule's constants (a tail probability, a length difference) are accepted only where the E5 outcome is the same on every family of the validation matrix, else the rule is stated in counts (`CONTRIBUTING.md`, "The validation-matrix rule"). How a weak split looks is decided (`design/DECISIONS.md`, "Weak splits on the map").

**Lane.** Community, block 3 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with {{#m4-18-weighted-hierarchy}}: `everygraph-community`, the `eg-format` lock by the path `docs/spec/eg-communities.md`. E5 runs in the long-run queue first. It is on F4's path: {{#f4-01-egmap-freeze}} and {{#m5-12-honest-map}} wait for it.

**Acceptance criteria**
- [ ] The E5 table is in FINDINGS with its result file.
- [ ] The description length of each level is recomputed independently in a test from the quotient (oracle) and matches bit for bit (integer counts, `lgamma` through `everygraph_core::math`).
- [ ] On a configuration-model graph every split is flagged weak; on planted nested SBM graphs the planted levels are not (test).
- [ ] The flag and the per-level numbers are identical at 1, 4 and 16 threads and in and out of core.
- [ ] `verify --deep` recomputes the stored numbers; a seeded change of one stored length is caught.
- [ ] Tier-2 review (a stored result)
- [ ] The flag and its numbers are stored per split, not only per level: for every region that has children, the description length with and without its split and the `weak` flag, as `design/DECISIONS.md` ("Weak splits on the map", 2026-11-30) has the panel show them; `docs/spec/eg-communities.md` gains the per-region fields (2026-12-06)

**Depends on** {{#m4-07-map-hierarchy}}, {{#m1-10-graph-families}}

**Design reference.** `design/preview/style/SPEC.md` ("The map": found community solid, subdivision dashed, aggregate hatched) and `data.html` § 4; how a weak level is shown on the map is {{#m5-12-honest-map}}'s.
