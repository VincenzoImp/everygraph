---
id: heer-2025-mosaicselections
title: "Mosaic Selections: Managing and Optimizing User Selections for Scalable Data Visualization Systems"
authors: Jeffrey Heer, Dominik Moritz, Ron Pechuk
year: 2025
venue: IEEE TVCG (VIS 2025); arXiv 2507.19690
doi: 10.1109/tvcg.2025.3634649
record: openalex (citegraph r4-maps-seeds-layout.tsv row 123; also row 206 of the first graph); arXiv 2507.19690v1
fulltext: https://arxiv.org/pdf/2507.19690
local: /home/tux/graphlab/papers/r4-maps/round3/2025-mosaicselections.pdf sha256:ccc562c6ba6cbffe820d9db4077274a07d4dd335ccd06ead1fc0f978a8811149
code: https://github.com/uwdata/mosaic ; benchmarks github.com/uwdata/mosaic-selection-benchmarks (not cloned)
read: full
read_parts: [§1–9, Appendix A (sorting and prefetching), Tables 1–4, Figs. 1–14; Appendix B (view sizes) skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: [heer-2024-mosaic, satyanarayan-2017-vegalite, heer-2008-generalizedselection, liu-2013-immens, moritz-2019-falcon, tao-2021-kyrixs]
cited_by: []
---
**Problem and contract.** A formal model of user selections across many views and
widgets, and automatic pre-aggregation that keeps selection updates ≤ 100 ms on 10⁶–10⁹
records.

**How it works.**
- *Model (§4).* Views consume data through a query `q_v`; **interactors** generate
  predicate clauses. A selection `S = ⟨C, R⟩`: a clause set and a resolution operator
  `R(C, v) → p` that depends on the view. Basic operators: `LAST` (only the active
  clause), `INTERSECT`, `UNION`; a `cross` flag omits clauses whose `views` set contains
  `v`. A clause has `predicate`, `source`, `views`, `meta` (Table 1). A new clause from a
  source replaces that source's previous clause; it becomes the *active* clause.
- *Clause metadata (Table 2).* `type` is **point** (a disjunction of equalities),
  **interval** (a range) or **match** (text prefix/suffix/contains/regexp); intervals
  carry `pixelSize`, `bin` (FLOOR/CEIL/ROUND) and scale descriptors (linear, log, pow,
  symlog; Table 3) so that the database can bin brush ends at pixel resolution.
- *Selection options (§6.1).* `empty`: does an empty selection select **all** (default)
  or **none**; `includes`: a selection can take the clauses of upstream selections
  (composition). One selection per view. A dispatcher drops superseded updates
  (throttling).
- *Pre-aggregation (§5).* One sparse materialized view per (active clause, view query):
  group-by = the view's bins + the clause's pixel bins (or point values); measures =
  **sufficient statistics** (Table 4: count, sum, min, max, product, logical; avg via
  sum+count; var/stddev via mean-centred sums of squares; covariance, correlation,
  regression). Conditions: resolution `INTERSECT` or `LAST` (**not `UNION`**); clause
  type point or interval (not match); a fixed binning domain (`filterStable`); one source
  table; no `DISTINCT` aggregates (sketches would be needed). Table name = hash of its
  query, so it is reused across sessions and users.
- *Appendix A.* Sorting the table along the panning dimension and prefetching adjacent
  tiles, on 4.1 B neuron samples.

**Results, with their conditions.** Node.js, DuckDB 1.0 and DuckDB-WASM 1.29 (4 GB
limit, single thread), M1 Pro 16 GB laptop (§7). Pre-aggregated updates 1–10 ms typical,
under 100 ms at all sizes; unoptimized queries cross 100 ms as data grows. View
creation ≤ 1 s up to 100 M rows (DuckDB) and ≤ 1 s up to 10 M (WASM); 1–2 min at 1 B
rows. WASM runs out of memory at 1 B rows and at 100 M for Gaia and NYC taxi. Flight
example: a view of at most 14,400 cells, 5,996 non-empty, replaces 44.8 M rows (§5).
Appendix A: sorting by the pan dimension cuts mean latency 2–3×; prefetching adjacent
tiles cuts the median by almost 10×; jumps to unvisited regions stay ~50 ms with sorting,
> 100 ms without.

**Limits** (§8). Static data (views are rebuilt on change); one source relation —
"network data, where edges might be filtered based on the attributes of connected
nodes" needs a join materialized first; dynamic binning disables pre-aggregation; no
sketches in SQL; WASM does not scale past 100 M records.

**Takeaways for Everygraph.**
- *Add `match` and `empty` to our selection model.* Label search is a `match` clause;
  "empty selects all or none" must be stated per view (a filter: all; a highlight: none).
- *Per-region layer aggregates should be sufficient statistics*, not means: store count,
  sum, sum of squares (mean-centred), min, max per region (and per bin for histograms).
  Then any union of regions gives exact count, mean and variance in the static viewer.
  Quantiles and distinct counts need mergeable sketches (t-digest, HyperLogLog) or must
  say they are approximate. Where: F4 (`layers.<name>.region`) of the freeze checklist.
- *Pre-aggregates work for INTERSECT and LAST, not UNION.* For us: crossfilter across
  map, histogram and table stays exact from region aggregates when clauses intersect;
  a union of value intervals in static mode falls back to the region approximation and
  must say so.
- *Sort by the access path, prefetch neighbours.* Same lesson as F2 (map order) and the
  viewer's tile prefetch.
- *Graphs are the stated gap*: edge filters by node attributes are joins. Our adjacency
  chunks in map order are that join, precomputed.

**Safe claims and do-not-claim.** Safe: "pre-aggregated selection updates stayed under
100 ms up to 10⁹ rows on a 16 GB laptop with server DuckDB; view creation took 1–2 min at
10⁹ rows (§7)". Do not claim it handles graph topology, or 10⁹ rows in WASM.

**Citation leads.** Battle & Scheidegger 2020 (data management for visualization, row
228); ForeCache; Khameleon (continuous prefetch, row 230); Harinarayan et al. (data cube
lattice); VegaPlus (Yang et al.).

**Decision proposed.** adopt: clause types point / interval / match, `empty` semantics,
composition; per-region sufficient statistics in `.egmap` layers (F4).
