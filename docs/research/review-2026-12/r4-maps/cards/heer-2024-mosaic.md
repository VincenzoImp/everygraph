---
id: heer-2024-mosaic
title: "Mosaic: An Architecture for Scalable & Interoperable Data Views"
authors: Jeffrey Heer, Dominik Moritz
year: 2024
venue: IEEE TVCG (VIS 2023)
doi: 10.1109/TVCG.2023.3327189
record: crossref doi:10.1109/TVCG.2023.3327189
fulltext: https://idl.cs.washington.edu/files/2024-Mosaic-TVCG.pdf
local: /home/tux/graphlab/papers/r4-maps/2024-heer-mosaic.pdf sha256:be63498697b525735e497f679bf235cc2cd93365a986617220262d0ad0abaaf1
code: https://github.com/uwdata/mosaic (BSD-3-Clause; not cloned this pass)
read: partial
read_parts: [abstract, §1–2, §3 (architecture), §4 (Params and Selections), §6.2 (data cube indexes), §8 (benchmarks, Fig. 17), §9 (discussion, limits)]
retrieved: 2026-11-30
area: r4-maps
cites: [satyanarayan-2017-vegalite, liu-2013-immens, moritz-2019-falcon]
cited_by: [ren-2025-embeddingatlas]
---
**Problem and contract.** Linked views over data too large for the browser: each view
(a "client") publishes the query it needs; a coordinator sends queries to a database
(DuckDB by default, in a server or in WASM), caches results and builds indexes.

**How it works.** *Params* hold scalar values; a *Selection* holds **clauses**. A clause
is (source component, set of clients, predicate such as `x BETWEEN 0 AND 1`, value,
optional schema) (§4). A new clause from the same source replaces the old one. A
Selection resolves its clauses into a per-client predicate with a strategy: `single`,
`union` (OR) or `intersect` (AND); any strategy can *crossfilter*, i.e. leave out the
clauses that a client produced itself (§4). Updates are throttled: intermediate
selections are dropped and only the latest is served (§3). For brushing over aggregates,
the coordinator rewrites queries into **data cube index tables** (binned, pre-aggregated,
sparse), built when the pointer enters a view and queried on each brush move (§6.2).

**Results, with their conditions.** Index construction under 5 s up to 200 M records and
interactive updates of 100 ms or less, server mode, on a 512 GB server reached over
the Internet; WASM mode runs out of memory at 1 B flights and at Gaia samples of 10 % and
up (§8, Fig. 17). The Gaia catalogue (1.8 B rows, 34 GB Parquet) is explored with linked
rasters and histograms (Fig. 1). Latency grows as indexes for cross-filtered rasters
become dense (max 3.6 B index rows) (§8). Laptop numbers: M1 Pro, 16 GB.

**Limits.** Index build time for 500 M+ rows; dense 2D–2D crossfilter indexes; the
database must hold the data; graph topology is not a concept.

**Takeaways for Everygraph.**
- *Selection = a set of clauses with a source, resolved per view.* This gives us the
  vocabulary for the selection model: a map click, a histogram brush, a table row and a
  Python `m.highlight` are each a clause from a different source; each view asks for its
  predicate with crossfilter or not. Where: api-sketch § 3.8 and #72/#76. Cost: a small
  state model in the viewer and in Python. Test: express the ten user stories of
  api-sketch with clauses; count which need more than union/intersect.
- *Predicates, not id lists, travel between components.* A region is a predicate. If map
  node ids follow the hierarchy DFS order (#146), a region is one id interval and a set
  of regions is a list of intervals: a cheap predicate at 65.6 M nodes that also works in
  DuckDB, in Arrow and in the engine's views (D10).
- *Pre-aggregated per-region statistics are our "data cube"*: the region table already
  holds exact counts; per-region histograms of a result (quantiles, category counts) are
  the index that makes brushing over 11 M regions instant, without touching nodes.
- *Throttle to the latest selection* in the live mode.
- *WASM limit:* the same paper shows DuckDB-WASM failing at 10⁹ rows; for our static/WASM
  mode, node-level linked views must stay on chunked arrays and region aggregates.

**Safe claims and do-not-claim.** Safe: "Mosaic resolves selections from many views into
per-view SQL predicates, with union, intersect and crossfilter (§4)". Do not claim
Mosaic handles 10⁹ rows in the browser (it does not, §8).

**Citation leads.** VegaFusion; Kyrix and Kyrix-S; M4 (time-series reduction); DIEL;
Khameleon; ForeCache; Embedding Atlas (uses Mosaic); "data cube" (Gray et al. 1997).

**Decision proposed.** adopt the selection vocabulary (clauses, resolution, crossfilter)
and region-level pre-aggregates; do not adopt DuckDB as the viewer's store.
