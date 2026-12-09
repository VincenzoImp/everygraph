---
title: Map hierarchy: hard child bound, hub-heavy graphs, layout comparison
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P0, risk:high, size:M, lab-evidence, later
---
**Goal.** The map tree that the layout reads has a hard bound on children per parent on every graph, hub-heavy ones included, and every derived region carries its kind. The remaining open questions of the built shaping are answered.

**Context.**
- Built by PR #285: shaping as chosen by {{#m1-05-hierarchy-shaping}} (`rec`), storage as a tree with a sibling graph, `verify --deep` on it, acceptance runs on lj, orkut, web-google and roadNet-CA. Each region is solved alone ({{#m4-10-per-region-jobs}}).
- The child bound is load-bearing, now with a measurement: without one, Uncharted's layout of a 2.3 M-node Amazon graph took 29,300 s, 50–100× its synthetic graphs of the same size, because a few hubs (degree up to 237,489) made one leaf community of hundreds of thousands of nodes, and per-community layout is quadratic in the children (jonker-2017-graphmapping Table 1; r4 § 1.2 item 8). Their fix, delaying hubs, changed the partition (modularity 0.617 → 0.598); our post-hoc split does not.
- On Friendster the plain Louvain hierarchy had a parent with 18.7 M children and killed the lab layout even at 56 GiB (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` rows 20–21).
- Layout on lj with the new tree: median edge-length ratio 0.01239 against 0.01152 with the lab's capped hierarchy (7.6% worse); mean 0.2181 against 0.2486 (better). On orkut both are better (0.06799 / 0.3028 against 0.08045 / 0.3647). Same `gmap` build, 8 threads, exploratory (PR #285). The cause is not shown.

**Design.**
- The child bound is a hard rule of the shaping: when a region still has more children than the bound after re-clustering, the excess is grouped into `aggregate` or split by {{#m4-11-labelled-binning}}; never left over the bound.
- A hub-heavy test graph (a few nodes of degree ≥ 10^5 attached to a sparse body) joins the shaping tests and the validation matrix ({{#m1-10-graph-families}}).
- Measure the lj median against the lab tree on the edges between leaves of both trees, and with ADR 0017's four measures, on the same two trees, to find the cause.

**Acceptance criteria**
- [ ] On every graph of the shaping tests and the hub-heavy graph, no parent exceeds the bound (test); every derived region has its kind (`community`, `subcommunity`, `aggregate`).
- [ ] The achieved fan-out distribution and the top-level modularity loss against the uncapped partition are reported for lj, orkut, web-google, roadNet-CA and the hub-heavy graph.
- [ ] The lj layout comparison is recorded in FINDINGS with its cause, or an issue names the open cause.
- [ ] The hierarchy hash is identical at 1, 4 and 16 threads.
- [ ] Friendster: {{#m4-17-friendster-hierarchy}}.
- [ ] The missed mutants of `everygraph-community/src/table.rs` in the queue's `mutants diff` at 4b2d094a1 (2026-12-09), each killed or explained: `slots` `*`→`+` (25), `SumTable::begin` `>`→`>=` (68) and `-`→`+` (69)

**Depends on** {{#m4-10-per-region-jobs}}, {{#m4-11-labelled-binning}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The three kinds of region and how each is drawn are fixed in `design/preview/style/SPEC.md` ("The map") and `data.html` § 4: found community (solid outline), subdivision for readability (dashed), many small communities shown as one (hatched). The artifact carries the kind of every tree node.
