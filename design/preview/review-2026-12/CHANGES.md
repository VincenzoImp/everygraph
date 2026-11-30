# What the review of 2026-12 changes in the approved design

This page is temporary. It shows each change to `design/preview/` that follows from the
review of 2026-12 (`docs/research/review-2026-12/REPORT.md`), with a screenshot before
(branch `plan/integration`) and after (this branch). The coordinator removes this
directory once the owner has decided.

Two kinds of change:

- **Fact.** The approved page said something the review showed to be false, or that the
  owner's decisions after the review replaced. It is corrected on the page.
- **Taste — owner decides.** The review proposes a different look. The approved choice
  (★) stays the default; the proposal is shown beside it, and nothing is replaced until
  the owner decides. In `style/viewer.html`, **Preview options → "Proposed by the review
  of 2026-12"** switches each one live; every state is also in the URL.

## Summary

| # | Change | Kind | Evidence |
|---|---|---|---|
| T1 | Region colour: a hue family per top-level region | **taste — owner decides** | REPORT § 4.4, § 10 item 5; r10 § 4 M1 (fabrikant-2006-regions); egmap spec § 11 |
| T2 | Weak splits marked on the map | **taste — owner decides** | r10 § 4 M5 (soni-2018, alnaami-2024); r4 § 11; issue m5-12 |
| T3 | Selection as clauses, said in words, copied as code | **taste — owner decides** | REPORT § 4.4; r4 § 3 (Mosaic, Vega-Lite, Wills 1996); r10 W2; issue f4-02 |
| T4 | Region outlines 2 px | **taste — owner decides** | r10 § 6 A3 (wang-2024, sechayk-2026) |
| F1 | No predicted time before a run | fact | REPORT § 1 item 1, § 6.8; ux-contract P-19, § 9 item 29 |
| F2 | No storage kind ("NVMe") | fact | REPORT § 6.7; ux-contract § 9 item 30 |
| F3 | Default budget: a share of the memory the process may use | fact | REPORT § 6.8; ux-contract P-11 |
| F4 | The plan shows its read mode; after a run, the measured rates | fact | REPORT § 6.8; ux-contract P-20, § 9 item 31 |
| F5 | The notebook widget is 0.2; in 0.1 the map opens with `g.map().show()` | fact | REPORT § 9.1; api-sketch § 3.8 |
| F6 | What position means, said per level | fact | r10 § 4 M3 (montello-2003); r4 § 11; DESIGN D17 |
| F7 | "About this map": colour and label size | fact | r10 M1; r4 § 11 (auber-2013) |
| F8 | The reason against Cells (V2) corrected | fact | r10 § 4 M2 |
| F9 | Colour vision: "passes simulated floors", not "colour-blind safe" | fact | r10 § 6 (angerbauer-2022) |
| F10 | ASCII symbols also under `TERM=dumb` and `--progress=plain` | fact | r10 § 6 A4 (sampath-2021) |

`design/DECISIONS.md` has two new rows of 2026-11-30 (F1–F5 as the owner's decisions;
F6–F10 as Claude's corrections). Older rows were brought to the present: row "All
remaining preview choices" (default budget; repository public during development) and
the two rows that cited #247 for the command line's planner (now `f1-08-cli-planner`).
The rows that approve the five reused colours are not touched: T1 is the owner's.

---

## T1 · Region colour: a hue family per top-level region — taste, owner decides

**What.** Approved (★): five colours, reused where regions do not touch; colour carries
no meaning. Proposed: each top-level region gets its own hue; every region inside it keeps
that hue, shifted a little per sibling, lighter or darker with depth. The viewer derives
it from `regions.parent`: the file format does not change. A third option, the old
alternative "one hue per region" (nine hues, then a neutral), stays in the switch.

**Why.** Readers take the same colour to mean "related": in the one study found, a point
in a same-hue region was rated 6.8 on a 9-point relatedness scale at equal distance
(5 is neutral; t(47) = 8.51; fabrikant-2006-regions, Exp. 2, 48 people). The study is
from 2006, so the evidence is labelled dated (REPORT § 11 item 11). Under the approved
rule two unrelated regions share a colour (below: Bridges and Gaming are both violet).
Under the proposal one colour means one top-level region, which is true. The REPORT
recommends the proposal (§ 10 item 5) and asks for this preview first.

**What it costs.** Past about ten top-level regions some hues get close (lj has 71). The
proposal spreads hues and three lightness steps so that touching regions stay apart,
also under simulated protanopia and deuteranopia: on the sample map of `data.html` the
weakest touching pair is ΔE 11.6 (light) and 11.2 (dark) under simulation, against 11.6
and 9.7 for the approved rule; with normal vision 11.9 and 13.6, against 16.0 and 15.3
(table below). Names and outlines must still carry identity.

| Approved (before) | Proposed (after) |
|---|---|
| ![](v03-colour-dark-before.png) | ![](v03-colour-dark-after.png) |
| ![](v04-colour-light-before.png) | ![](v04-colour-light-after.png) |
| ![](v05-colour-deep-before.png) | ![](v05-colour-deep-after.png) |
| ![](v06-colour-cells-before.png) | ![](v06-colour-cells-after.png) |

`style/data.html` § 2 shows (a), (b) and (c) side by side and measures them:

| Before | After |
|---|---|
| ![](d01-colouring-c-before.png) | ![](d01-colouring-c-after.png) |
| ![](d02-colouring-table-before.png) | ![](d02-colouring-table-after.png) |

The Preview options popover, with the four proposals beside the approved choices:

| Before | After |
|---|---|
| ![](v07-options-before.png) | ![](v07-options-after.png) |

## T2 · Weak splits marked on the map — taste, owner decides

**What.** Approved (★): every split is drawn with the same crisp outline; weakness is
not shown on the map. Proposed: the parts of a split barely better than chance are drawn
dotted, the caption says "dotted = a weak split", the panel says so for the region and
its parts, and "About this map" lists a fourth kind of area. In the mockup the weak
splits are those of the three unlabelled clusters (invented).

**Why.** Crisp outlines read as strong structure; people need clustering differences of
about 0.25–0.38 to tell structures apart, and count clusters with 67–80 % accuracy
(soni-2018-perception, alnaami-2024-saliency; r10 M5). Issue m5-12 asks for weak levels
"on the map itself, not only in About this map", with a preview first.

| Before | After |
|---|---|
| ![](v08-weak-bubbles-before.png) | ![](v08-weak-bubbles-after.png) |
| ![](v09-weak-cells-before.png) | ![](v09-weak-cells-after.png) |
| ![](v10-weak-panel-before.png) | ![](v10-weak-panel-after.png) |
| ![](v15-about-proposed-before.png) | ![](v15-about-proposed-after.png) |

(The last pair also shows T1's wording in "About this map".)

## T3 · Selection as clauses — taste, owner decides

**What.** Approved (★): one thing is selected; a click replaces it. Proposed: a
selection is a list of clauses and a resolution. A click still replaces; Shift+click
adds or removes one. The panel says the selection in words ("Every address in Bridges,
Mixers or Gaming"), lists the clauses (each removable), gives the exact union count, and
copies the selection as Python code. One selected thing gets a line that says how it was
selected. The URL holds the clauses (`select=5&also=10,7`). The Python names in the code
are illustrative: f4-02 fixes them.

**Why.** The production model of selections is clauses plus a resolution (Mosaic
Selections, Vega-Lite; Wills 1996 as an independent source: click replaces, a modifier
toggles; r4 § 3). The panel caption of the resolved clause is also its accessible
description. "Copy as code" lets a path through the viewer be replayed in a notebook
(r10 W2, dunne-2012-graphtrail). The selection model is specified in F4 (f4-02) and the
widget that returns it to Python is 0.2.

| Before | After |
|---|---|
| ![](v11-select-map-before.png) | ![](v11-select-map-after.png) |
| ![](v12-select-panel-before.png) | ![](v12-select-panel-after.png) |
| ![](v13-select-one-before.png) | ![](v13-select-one-after.png) |

## T4 · Region outlines 2 px — taste, owner decides

**What.** Approved (★): region outlines and selection rings at 1.5 px. Proposed: 2 px.

**Why.** Magnifier users lose thin light lines (wang-2024-lowvision, n = 11;
sechayk-2026-oncursor, n = 22); r10 A3 asks for outlines of at least 3 : 1 and 2 px. Only
the width changes here. Thicker outlines also read as stronger structure (T2), which is
why this is left to taste.

| Before | After |
|---|---|
| ![](v16-outline-before.png) | ![](v16-outline-after.png) |

---

## F1 · No predicted time before a run — fact

**What.** The plan block's fourth line was `estimate 3 min 40 s · …`; it is now
`needs peak 5.9 GB · 61 GB scratch · result 9.3 GB`. The viewer's plan card had "Time:
about 41 min" and "about N min" per step; it now says how the edges are read and the
counted work of each step. While it runs, the time left is for the running step only;
later steps show their counted work. The `--dry-run` help, the docs guide and glossary,
the plan diff, a confirmation dialog and the gzip warning no longer promise a duration.
Also changed in `cli.md` (Choices 2 and 3), `api.md` (§ 1, Choice 2) and the README (V1).

**Why.** The time model was off by up to 7.8× out of sample; production planners
(Neo4j GDS, DuckDB, Spark's adaptive execution) state memory and adapt from measured
rates (REPORT § 1 item 1, § 6.7, § 6.8). The owner decided: no predicted time anywhere
before a run (ux-contract P-19, G-6).

| Before | After |
|---|---|
| ![](t01-ingest-before.png) | ![](t01-ingest-after.png) |
| ![](t06-dry-run-before.png) | ![](t06-dry-run-after.png) |
| ![](t04-help-before.png) | ![](t04-help-after.png) |
| ![](t03-gzip-before.png) | ![](t03-gzip-after.png) |
| ![](n01-progress-card-before.png) | ![](n01-progress-card-after.png) |
| ![](n07-text-ingest-before.png) | ![](n07-text-ingest-after.png) |
| ![](n03-ingest-card-before.png) | ![](n03-ingest-card-after.png) |
| ![](v17-preflight-before.png) | ![](v17-preflight-after.png) |
| ![](v18-progress-before.png) | ![](v18-progress-after.png) |
| ![](v19-first-open-before.png) | ![](v19-first-open-after.png) |
| ![](w03-reading-plan-before.png) | ![](w03-reading-plan-after.png) |
| ![](w04-terms-before.png) | ![](w04-terms-after.png) |
| ![](w06-landing-steps-before.png) | ![](w06-landing-steps-after.png) |
| ![](c01-dialog-before.png) | ![](c01-dialog-after.png) |
| ![](c02-phases-before.png) | ![](c02-phases-after.png) |

## F2 · No storage kind — fact

**What.** The `machine` line said `NVMe, 1.4 TB free`; it now says `1.4 TB free on disk`.
`everygraph doctor` no longer prints `storage NVMe · 5.4 GB/s sequential read ✓ out-of-core
work will be fast`; it says that read rates are measured during each run.

**Why.** The kind was guessed from the device name: on one GitHub runner it was NVMe in
one run and HDD in the next, and one estimate moved 23× (REPORT § 6.7; ux-contract § 9
item 30). The rate is measured in the first pass instead. Shown in F1's `t01`, and:

| Before | After |
|---|---|
| ![](t02-doctor-before.png) | ![](t02-doctor-after.png) |

## F3 · Default budget — fact

**What.** "Half of free RAM" (`cli.md` Choice 4 ★, `choices.md` A5 ★, the docs guide, the
changelog example) and "a fifth of free RAM, at least 2 GB" (`terminal.html`) become: a
share of the memory the process may use — the container's or job's limit when one is
set, otherwise the physical memory — less room for the system. The `budget` line says
`(default)`. The viewer's plan card says the 48 GB limit is that default.

**Why.** A safe share of the memory available to the process, as DuckDB's default memory
limit (REPORT § 6.8; ux-contract P-11). Free memory changes from minute to minute and
says nothing about a container's limit.

| Before | After |
|---|---|
| ![](w01-default-budget-before.png) | ![](w01-default-budget-after.png) |
| ![](w05-changelog-before.png) | ![](w05-changelog-after.png) |

## F4 · The plan's read mode, and the measured rates after a run — fact

**What.** `explain` ends with `reads direct · what to hold in memory is decided after
pass 1`. After a run it adds what was measured: passes, bytes read, read rate, compute per
byte, elapsed time, and changes made at a pass boundary. New: a notebook card for the
plan after a run, and its text form. The docs guide names this fourth decision of the
planner.

**Why.** REPORT § 6.8: the planner chooses the read mode and adapts the resident share
from rates measured in the first pass; `explain` shows them after a run (ux-contract
P-20, § 9 item 31).

| Before | After |
|---|---|
| ![](n04-plan-card-before.png) | ![](n04-plan-card-after.png) |
| ![](n08-text-plan-before.png) | ![](n08-text-plan-after.png) |
| (new card) | ![](n02-plan-after-run-after.png) |
| ![](w02-planner-before.png) | ![](w02-planner-after.png) |
| ![](c03-plan-diff-before.png) | ![](c03-plan-diff-after.png) |

## F5 · The widget is 0.2; in 0.1 the map opens with `g.map().show()` — fact

**What.** The notebook's cell 10 is now `m = g.map()` then `m.show()`, which opens the
viewer in the browser. The widget follows, marked "From 0.2". The text form says
`see it m.show(), or: everygraph open transfers.eg`. `api.md` § 7 and the README (N1) say
the same.

**Why.** REPORT § 9.1 moved the widget to 0.2; the owner's 0.1 ends in `g.map().show()`
(api-sketch § 3.8).

| Before | After |
|---|---|
| ![](n05-map-cells-before.png) | ![](n05-map-cells-after.png) |
| ![](n09-text-map-before.png) | ![](n09-text-map-after.png) |

## F6 · What position means, said per level — fact

**What.** The caption said "position groups related communities — distance is not a
measurement" at every level. It now says, at the top levels: "between top-level regions
position means nothing; inside one, sub-regions that exchange more tend to sit closer";
deeper: "inside a region, sub-regions that exchange more tend to sit closer"; always
followed by "distance is not a measurement". The same correction is made in the
notebook map caption, the shared page, the embed and the paper figure, the landing
figure, the components' caption strips, the Connections page and `data.html`'s
specimens. The approved statement "distance is not a measurement" stays.

**Why.** Readers take near as related by default (montello-2003-firstlaw, r = .43–.70
untrained; r10 M3). Our own layout places edges between top-level regions as long as
random pairs (DESIGN D17: Spearman of layout and hop distance 0.03 on lj), so "position
groups related communities" was false at the top; inside a parent the stress placement
does keep coupled siblings closer (D17: local structure 16–50× ahead).

| Before | After |
|---|---|
| ![](v01-caption-top-before.png) | ![](v01-caption-top-after.png) |
| ![](v02-caption-deep-before.png) | ![](v02-caption-deep-after.png) |
| ![](n06-map-caption-before.png) | ![](n06-map-caption-after.png) |
| ![](e01-shared-howto-before.png) | ![](e01-shared-howto-after.png) |
| ![](e02-embed-caption-before.png) | ![](e02-embed-caption-after.png) |
| ![](e03-figure-caption-before.png) | ![](e03-figure-caption-after.png) |
| ![](w07-landing-caption-before.png) | ![](w07-landing-caption-after.png) |
| ![](c04-caption-strips-before.png) | ![](c04-caption-strips-after.png) |
| ![](o01-overview-caption-before.png) | ![](o01-overview-caption-after.png) |

## F7 · "About this map": colour and label size — fact

**What.** "How to read it" gains two lines: under the approved rule, "The same colour
does not mean related. Colours only tell neighbouring regions apart"; and "A larger label
is not more important: label size follows the number of addresses only". The distance
line says that position between top-level regions means nothing.

**Why.** Same colour reads as related (r10 M1: state it in the legend under the approved
rule). Readers are drawn to the largest labels "regardless of their node characteristics"
(auber-2013, § 5.2; r4 § 11).

| Before | After |
|---|---|
| ![](v14-about-before.png) | ![](v14-about-after.png) |

## F8, F9 · Wording in the README — fact

- **V2, the reason against Cells.** "A shared border looks like 'related'" is not
  supported: the one test found was not significant, on two trials (fabrikant-2006-regions
  Exp. 1; r10 M2). The page now gives the reasons that stand (approximate area; map-like
  views invite the rules of real maps). The choice (★ Bubbles) does not change.
- **Colour vision.** "Distinguishable for the two common forms of colour blindness"
  becomes "apart under simulated protanopia and deuteranopia … a measured floor, not a
  claim to be colour-blind safe" (angerbauer-2022-cvd; r10 § 6).

No screenshot: `design/preview/README.md` is text.

## F10 · ASCII symbols under `TERM=dumb` and `--progress=plain` — fact

**What.** The table of renderings says the ASCII symbol set is also used under
`TERM=dumb` and `--progress=plain`.

**Why.** Screen readers speak `✓ ✗ · → … —` as noise (sampath-2021-cli, 11 people; r10
A4, adopted for 0.1). `docs/ux-contract.md` § 2.2 does not say this yet; m8-01 carries it.

| Before | After |
|---|---|
| ![](t05-renderings-before.png) | ![](t05-renderings-after.png) |

---

## Not changed here

- **Scope, not design.** Paths, the time strip and overlays move to 0.2 (REPORT § 9.1).
  The previews keep them: they show the design, not the release.
- **Review findings that add elements not yet previewed:** Back and Forward over view
  states (W1), search hits with their context size (W7), the focused region's name and
  count next to the focus for magnifier users (A3, second half). Issue m5-06 previews them
  before they are built. W6 (a ranked list per selection) is already in the approved
  panel ("Most active addresses").
- **Ribbons by coupling** (r10 M4): the strongest-links layer is an option, decided in
  `design/DECISIONS.md` ("Connections with nothing selected"); issue m5-07 owns it.
