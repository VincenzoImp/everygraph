---
id: cosmograph-2026
title: "Cosmograph application and library (DuckDB-backed graph explorer)"
authors: Cosmograph (Nikita Rokotyan, Olya Stukova and team)
year: 2026
venue: software (documentation)
doi: none
record: https://cosmograph.app/docs-lib/ (navigation and front page read 2026-11-30)
fulltext: https://cosmograph.app/ ; https://cosmograph.app/docs-lib/
local: none
code: library source not read; engine is cosmosgl-2026
read: secondary
read_parts: [cosmograph.app front page text; docs-lib navigation (Histogram, Timeline, Range/Color/Size legends, External DuckDB connection, WasmDuckDBConnection type)]
retrieved: 2026-11-30
area: r4-maps
cites: [cosmosgl-2026]
cited_by: []
---
**Problem and contract.** A graph explorer for the browser and Jupyter built on cosmos.gl,
"built on top of DuckDB", with filtering "through histograms", a timeline, search and
legends (front page; docs navigation).

**How it works.** Not verified in code. The docs list an external DuckDB connection and a
`WasmDuckDBConnection` type, histogram and timeline components, and colour/size/range
legends. That points to the Mosaic-like pattern (heer-2024-mosaic): data in DuckDB,
charts as filters, the graph view as one client. Whether Cosmograph uses Mosaic itself
was not confirmed (pages are rendered by script; not fetched).

**Results.** Vendor claims only.

**Limits.** Whole graph in GPU memory (cosmos.gl).

**Takeaways for Everygraph.** The market's current answer to "linked views for a graph"
is: a table engine (DuckDB) + histogram and timeline filters + a graph view. Ours can be
the same with the `.eg` engine (live) or region aggregates (static) as the table engine.

**Safe claims and do-not-claim.** Safe: "Cosmograph documents histogram and timeline
filters and a DuckDB connection". Do not claim it uses Mosaic or crossfilter until read.

**Citation leads.** Cosmograph library source (npm `@cosmograph/cosmograph`); its
changelog for DuckDB/Mosaic.

**Decision proposed.** monitor; read the library code in the next pass.
