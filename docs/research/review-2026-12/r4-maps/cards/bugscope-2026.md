---
id: bugscope-2026
title: "Bugscope Graph Visualizer (LadybugDB)"
authors: LadybugDB
year: 2026
venue: software
doi: none
record: GitHub LadybugDB/bugscope, last commit 2026-10-29
fulltext: https://github.com/LadybugDB/bugscope
local: none
code: https://github.com/LadybugDB/bugscope @ d4267b3d151160460469cd67cf59f0cc5cacbce4 (no LICENSE file and no licence field in Cargo.toml: all rights reserved by default; read only)
read: code
read_parts: [README.md (whole), src/backend.rs lines 1–100, 420–660 (limits and loaders), file list of src/]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A native desktop explorer (Rust, GPUI from Zed; no webview) for
LadybugDB databases: a live force layout of the edges returned by a scan or a Cypher
query, a squarified treemap and a sunburst of Leiden communities, an "insights" pane
(top 10 by PageRank, Leiden summary), substring search, 1-hop neighbourhood focus with a
breadcrumb trail, and a schema view.

**How it works.** `backend.rs` loads edges with `MATCH (a)-[r]->(b) RETURN … LIMIT n`
through three tiers (CSR, Arrow, rows). Constants: `EDGE_SCAN_LIMIT = 10_000`,
`SEARCH_SCAN_LIMIT = 50_000`, `SEARCH_RESULT_LIMIT = 50`, `NEIGHBOR_LIMIT = 120`
(lines 91–94). Analytics run in process on what is displayed (icebug PageRank and
Leiden), or through the database's `GDS_*` table functions. The view switches between
graph, treemap and sunburst; graphs with more than 64 edges open in the treemap (README).

**Results.** None published. The scale is set by the constants: 10⁴ edges on screen.

**Limits.** Not a large-graph viewer: everything shown is a bounded query result. No
licence.

**Takeaways for Everygraph.**
- *The database explorer pattern*: the view is a bounded query result plus a breadcrumb
  of drill-downs (`Root › A › B`), and the hierarchy views (treemap, sunburst) are
  computed on what is displayed. Our live mode (#74) and the local view of a selection
  (#312) are the same pattern with a map around it. The breadcrumb as navigation state is
  the same as our hierarchy path.
- *Default to the treemap above 64 edges*: the same judgment as ours — node-link only for
  small sets.
- Nothing to copy at scale; licence forbids reuse anyway.

**Safe claims and do-not-claim.** Safe: "Bugscope shows at most 10,000 edges per view
(backend.rs line 91)". Do not call it a competitor at 10⁹ edges.

**Citation leads.** bugscope-tauri (the web predecessor with "summary-space PageRank
sidecars" and a Voronoi overlay, README "out of scope"); icebug; disktree (treemap code).

**Decision proposed.** reject as a technique source; monitor as the LadybugDB ecosystem's
viewer (r6-systems shares it).
