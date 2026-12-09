---
title: Per-region summaries of node properties, for the map's names and labels
milestone: F4 · The map
labels: type:feature, area:community, P0, risk:low, size:M
---
**Goal.** Every region of a stored map tree can be named by what is in it: the most common categories of its nodes and its most central nodes, with exact counts. The tile builder reads them for the map's labels and `Hierarchy.table()` for its `name` column.

**Context.**
- {{#m4-06-hierarchy-artifact}} stores the exact counts of every community at every level, and the map tree its regions (`docs/spec/eg-communities.md` § 6), but not these summaries. The build stores the property columns they read ({{#m2-34-build-columns}}).
- The approved choice is `design/preview/choices.md` B3: names are automatic, from the most central members ("around 0x28c6…1d60 and 2 others") or from a column the user chooses, with "Region 1842" as the fallback. `docs/api-sketch.md` § 7 lists who fills `Hierarchy.table()`'s `name` as open. How the user names the column, and what the automatic name reads like, is a visible choice: `design/preview/map.md` § M1.
- The viewer's region colours use "the most common label" of a region (a region whose most common label is "none" is grey; {{#m5-06-viewer-ux}}), and the unnamed region's key (`#3`: third largest in its parent) is decided (`design/DECISIONS.md`, "Connections with nothing selected").

**Design.** Production practice: a group-by with a bounded top-k per group (DuckDB's and Polars' `top_k` by group; Gephi's and Graphistry's label-by-attribute read one column).
- For each region of a stored map tree: counts by category of a categorical node column (the top k categories and an "other" count, ties by category value), and the top k nodes by a score column (PageRank by default, ties in graph order). Counts are exact; k is a parameter of the result's key.
- Computed in one pass over the membership and the columns, bottom-up over the tree (a parent's counts are the sum of its children's, so the top k of a parent is exact only from the children's full counts: a region keeps the full counts while its subtree is open, then its top k and "other"), in memory linear in the regions times k plus the distinct categories of the open path.
- Stored as a result of its own, keyed by the map tree's key, the columns and k (ADR 0033: one stored key per result, its own version), so that another column or k never rewrites the tree; `verify --deep` checks it against the tree and the columns.
- An operation of the registry (ADR 0032): its entry declares its parameters, its schema (a group per region) and its counted work (one pass, memory linear in regions × k).

**Decisions.** `docs/spec/eg-communities.md` gets the result's layout (a new section; the `eg-format` lock by that path). ADR 0016 is not changed. The names a user sees, and the option that chooses the column, are a row of `design/DECISIONS.md` after the owner's choice in `design/preview/map.md` § M1; this issue stores the summaries and builds no name text before that row.

**Lane.** Community, block 1 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with {{#m4-07-map-hierarchy}}: `everygraph-community`; the `eg-format` lock by the path `docs/spec/eg-communities.md`.

**Acceptance criteria**
- [ ] On a graph with a categorical column, the counts of every region add up to the counts of its parent and of the whole column, "other" included, and an independent recount in the test (the oracle's Python) agrees on every oracle graph
- [ ] The top k nodes of every region equal a full sort of its members by the score, ties in graph order (test against the oracle's recount)
- [ ] `everygraph verify --deep` checks the stored summaries against the tree and the columns; a seeded wrong count is caught
- [ ] The same bytes at 1, 4 and 16 threads and at two budgets; under a budget below its declared memory the run is refused with the smallest budget named, and that budget runs (the no-OOM suite's rule)
- [ ] The entry declares its counted work, and the plan's peak is not below the ledger's measured peak on lj and orkut with a string column of high cardinality
- [ ] `Hierarchy.table()`'s `name` and the tile builder ({{#m5-03-tile-builder}}) can read the result by the tree's key (a reader function with a test); the name text itself waits for the row of `design/preview/map.md` § M1

**Depends on** {{#m4-06-hierarchy-artifact}}, {{#m2-34-build-columns}}, {{#f0-02-one-node-array}}, {{#f0-08-leiden-variants}}

**Design reference.** `design/preview/choices.md` B3 (approved 2026-11-25); `design/preview/map.md` § M1 (for the owner's eye: the option's name and the automatic name's text).
