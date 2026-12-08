---
title: Views: saved views, the mask-or-materialize rule from measurement, and views that skip work
milestone: 0.2 · Queries and the live map
labels: type:feature, area:query, P1, risk:medium, size:L, lab-evidence, later
---
**Goal.** Views that persist (`save()`) and that skip whole lists and blocks. The planner rule for mask against materialized, taken from a measured crossover, moved to {{#f2-42-planner-evidence}} (2026-12-06): views ship in 0.1, and ADR 0030 admits no rule before the matrix.

**Context**
- **Built** (PR #315): `edge_map::View` (mask with node and entry bitsets, rank directory, map to parent ids; or the same view copied into a `Raw` copy); `everygraph_query::ViewSpec` (predicates on node, pair and event columns, node sets, labels; built in parallel; counted by one pass); per-entry columns of a view; directed out- and in-views from one definition; the provisional rule `planner::view_form`; `bench/specs/views.toml`.
- Views in the command line and Python, with counts on first access, are in 0.1: {{#f2-07-expose-kernels}}.
- Lab: a mask never clearly beats the unfiltered scan (0.91–2.09× per PageRank iteration); a materialized view costs 47–135 ms to build on orkut and then runs PageRank at 0.09–0.17× for 1–10% selectivity (orkut, 32 threads; DESIGN D10). The "~25%" threshold was never measured (ADR 0010). Exploratory (PR #315): a 5% edge view of orkut ran PageRank 2.9–3.1× faster than the whole graph with build and materialization; the view keeps 78% of the nodes.
- A materialized view reduces like its mask (D14; `design/DECISIONS.md`, "How a mask and the materialized view give the same bits").

**Design.** graph-tool's mask views and Kùzu's semijoin filters are the precedent for skipping; DuckDB's zone maps for blocks. The rule comes from the crossover, not a constant.

**Scope**
- [ ] `save()` of a view with its node map; the materialized view as a derived representation of the graph file.
- The crossover measurement and the rule: moved to {{#f2-42-planner-evidence}} (2026-12-06).
- [ ] A node mask that skips whole lists through the per-node offsets.
- [ ] Block zone maps for time and weight predicates: per-block min/max as one optional section, specified in `docs/spec/eg-columns.md`, and the skipping.
- [ ] Roaring masks below the density where they are smaller, and for saved views.
- [ ] Branchless list filtering in the mask.
- [ ] Column types: `u8`, `u16`, `i8`, `i16`, booleans and decimals in `Values`; integer and decimal weights summed exactly in their own type.

**Acceptance criteria**
- [ ] A deterministic kernel gives identical bits on a view as a mask, materialized, and saved and reopened; tested for PageRank, components and communities at 1 and 16 threads.
- The crossover results and the rule in a result file and in ADR 0010: moved to {{#f2-42-planner-evidence}} (2026-12-06).
- [ ] Zone maps skip blocks without changing results (tests); `verify --deep` accepts the section.
- [ ] Oracle tests compare views against NetworkX subgraphs.

**Depends on** {{#f2-56-queries-and-views-exposed}}, {{#m2-34-build-columns}}
