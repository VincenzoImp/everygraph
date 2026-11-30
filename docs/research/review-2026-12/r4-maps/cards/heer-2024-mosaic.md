---
id: heer-2024-mosaic
title: "Mosaic: An Architecture for Scalable & Interoperable Data Views"
authors: Jeffrey Heer, Dominik Moritz
year: 2024
venue: IEEE TVCG 30(1) (VIS 2023)
doi: 10.1109/TVCG.2023.3327189
record: crossref doi:10.1109/TVCG.2023.3327189
fulltext: https://idl.cs.washington.edu/files/2024-Mosaic-TVCG.pdf
local: /home/tux/graphlab/papers/r4-maps/2024-heer-mosaic.pdf sha256:be63498697b525735e497f679bf235cc2cd93365a986617220262d0ad0abaaf1
code: https://github.com/uwdata/mosaic (BSD-3-Clause; not cloned)
read: full
read_parts: [§1–9 (all), Figs. 1–17; appendices not read. Round 2 read §1–4, §6.2, §8, §9; round 3 (2026-11-30) read the rest]
retrieved: 2026-11-30
area: r4-maps
cites: [satyanarayan-2017-vegalite, liu-2013-immens, moritz-2019-falcon, tao-2021-kyrixs]
cited_by: [ren-2025-embeddingatlas, heer-2025-mosaicselections]
---
**Problem and contract.** Linked views over data too large for the browser. Each view (a
*client*) publishes the SQL query it needs; a *coordinator* sends queries to a data
source (DuckDB by default: server, WASM, or a Jupyter kernel), caches results and builds
indexes. Arrow is the transfer format (§3.3).

**How it works.**
- *Params and Selections (§3.4).* A Param is a reactive scalar. A Selection holds
  **clauses** (source component, set of clients, predicate such as `x BETWEEN 0 AND 1`,
  value, optional schema). A new clause from the same source replaces the old one.
  Resolution: `single`, `union`, `intersect`; each may **crossfilter** (omit the clauses
  whose client set contains the asking client). *Activate* events give an example clause
  before the first update (pointer enters a view), used to prefetch indexes.
- *Clients (§3.1, §4).* Lifecycle `fields → fieldInfo → query(filter) → queryResult`;
  `requestUpdate` is throttled (only the latest is served). The table client pages with
  `LIMIT/OFFSET` and prefetches the next batch. Two-way binding of a widget and a
  Selection only with `single` resolution (§4).
- *vgplot (§5).* Marks are clients; interactors `toggle`, `nearest`, `interval` (with a
  `pixelSize` that coarsens brush resolution), `panZoom` (an interval selection over the
  scale domain), `highlight` (queries a selection bit vector and greys the rest).
  `Fixed` scale domains avoid "jumps" across filter updates (a Vega-Lite limit, §5.1).
- *Coordinator (§6).* LRU cache keyed by SQL text; query consolidation (one query for a
  4 × 4 scatterplot matrix); prefetch at low priority; **data cube indexes**: temp tables
  binned by the plot's bins and by the brush's pixel bins, sparse, stored in the
  database, named by a hash of their query; size bound by bins, not rows (§6.2).

**Results, with their conditions** (§8). Laptop: M1 Pro, 16 GB, DuckDB 0.6.1. Remote
server: 2 × 12-core Xeon, 512 GB, over the Internet. Initial render: one or more orders of
magnitude faster than Vega, VegaFusion and Observable Plot from 10⁴ to 10⁷ rows; non-Mosaic
tools fail to draw area charts of 10⁶+ points (Fig. 16). Interactive: server-based Mosaic
(local or remote) builds indexes in < 5 s up to 200 M records and updates in ≤ 100 ms;
DuckDB-WASM runs out of memory at 1 B flights and at Gaia ≥ 10 %; Gaia raster crossfilter
slows as indexes densify (max possible 3.6 B index rows) (Fig. 17).

**Limits** (§9). Index build for 500 M+ rows (minutes; precompute instead); Observable
Plot has no incremental rendering; "graph layout and cartographic transformations can be
difficult or inefficient to implement in terms of database queries"; the database must
hold the data.

**Takeaways for Everygraph.**
- *Selection = clauses with a source, resolved per view* (single / union / intersect,
  each with or without crossfilter). Our selection model (synthesis § 3) uses this.
  Where: api-sketch § 3.8, #72/#76.
- *Predicates, not id lists, travel between components.* With node ids in hierarchy DFS
  order (F2), a region is one id interval.
- *Per-region pre-aggregates are our data cube*: sized by regions × bins, not by nodes.
  heer-2025-mosaicselections adds which statistics to store.
- *Throttle to the latest selection*; *prefetch on pointer enter*.
- *Do not use a database as the map's store*: the authors say layout is a poor fit for
  SQL, and WASM fails at 10⁹ rows.

**Safe claims and do-not-claim.** Safe: "Mosaic resolves selections into per-client SQL
predicates with single, union, intersect and crossfilter (§3.4); server-based Mosaic
keeps updates ≤ 100 ms on 10⁹-row data with data cube indexes (§8, Fig. 17)". Do not
claim Mosaic handles 10⁹ rows in the browser. Round 2 cited the selection model as "§4":
it is §3.4.

**Citation leads.** heer-2025-mosaicselections (the formal model); VegaFusion; Kyrix,
Kyrix-S; M4; DIEL; Khameleon; ForeCache; data cube (Gray et al. 1997).

**Decision proposed.** adopt the selection vocabulary (clauses, resolution, crossfilter)
and region-level pre-aggregates; do not adopt DuckDB as the viewer's store.
