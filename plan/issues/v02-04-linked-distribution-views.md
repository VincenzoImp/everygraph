---
title: A measure's distribution per selection, and a ranked list, both linked to the map
milestone: 0.2 · Queries and the live map
labels: type:feature, area:viewer, P2, risk:medium, size:M, later
---
**Goal.** Beside the map, an analyst sees how a measure is spread over the current selection (a histogram or a CCDF) and the nodes ranked by it, and moves between these and the map in both directions: a brush on the histogram selects, a row of the list flies to its node, a selection on the map updates both.

**Context**
- r10 lists two gaps in the viewer (`docs/research/review-2026-12/r10-users/synthesis.md` § 2): "inspect and profile" (no distribution of a measure per region; kandel-2012-enterprise, amar-2005-lowlevel) and "statistics beside the picture" (no ranked list linked both ways to the map; perer-2008-statistics, 4 long-term case studies; bonsignore-2009-nodexl § V-A, where the two-way link drew the most praise). r10 W6 adopts the ranked list.
- r4's table of views (`r4-maps/synthesis.md` § 7) rates the histogram or CCDF of a result as small in cost, resolved from per-region pre-aggregates, with a brush that becomes an interval clause; production practice: imMens, Mosaic, Embedding Atlas.
- The design review of 2026-11-30 placed both views here, after 0.1 (`design/DECISIONS.md`, "Views beside the map that are not designed yet"). The selection is clauses joined by "or" (`design/DECISIONS.md`, "The selection: clauses joined by "or""), and an `interval` clause is one of the six kinds of {{#f4-02-selection-model}}.
- The `.egmap` reserves `layers.<name>.hist` (per-region bins) and `layers.<name>.region` (sufficient statistics) ({{#f4-01-egmap-freeze}} F4), so a union of regions has an exact count, mean and variance in static mode; bins say when a brush boundary falls inside one.

**Design**
- Production practice first: Mosaic's crossfilter of a histogram and a map through clauses; Vega-Lite's interval selection; Embedding Atlas's linked table.
- A distribution panel for one measure (a `layers.*` layer, or a result column in live mode): a histogram with log bins for heavy tails, or a CCDF on log–log axes; the selection's distribution over the whole graph's in a lighter ink; exact counts per bin on hover and focus; "approximate at the bin edge" said when a brush boundary falls inside a bin (static mode).
- A brush on the histogram adds an `interval` clause to the selection, or replaces it, by the gesture rules of {{#f4-02-selection-model}} (a brush never toggles); the clause appears in the panel's sentence and chips like any other.
- A ranked list of the selection's nodes by the measure (top 100, then paging in live mode; the per-region top-k of the file in static mode), each row a button that flies to the node; hovering a row highlights the node on the map, and hovering the map highlights the row.
- Charts follow `design/preview/style/data.html` § 8 (small charts) and the components of `components.html`; keyboard: the bins and the rows are reachable with Tab and arrows; each update is announced politely.

**Acceptance criteria**
- [ ] A brush on the histogram adds an interval clause; the URL, the panel's sentence and the Python `m.selection.clauses` show the same clause (Playwright and Python test).
- [ ] For a union of regions, the count, mean and variance shown equal the values recomputed from the node data (test against the file).
- [ ] A row of the ranked list flies to its node without changing the selection; a selection on the map updates the list and the histogram (Playwright).
- [ ] Every bin and row is reachable with the keyboard alone; axe-core and the probes of {{#m5-11-perf-accessibility}} pass on the new panel.
- [ ] A preview under `design/preview/` and a `design/DECISIONS.md` row exist before the build (CLAUDE.md § 8).

**Depends on** {{#m5-06-viewer-ux}}, {{#f4-02-selection-model}}, {{#m5-13-attribute-overlays}}, {{#m8-08-release}}

**Design reference.** Not designed yet: make a preview first. Small charts and the time strip in `design/preview/style/data.html` § 8 and `viewer.html`; the selection's clauses, chips and sentence in `viewer.html` (Shift+click two regions); `design/DECISIONS.md`, "The selection: clauses joined by "or"".
