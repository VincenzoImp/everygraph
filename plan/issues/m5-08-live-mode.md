---
title: Live mode: the viewer talks to a local engine
milestone: 0.2 · Queries and the live map
labels: type:feature, area:viewer, P1, risk:medium, size:M, later
---
**Why.** A static file answers what was precomputed. Investigation needs arbitrary follow-ups: full neighbourhoods, shortest paths between two selected nodes, filters by attribute or time.

**Scope**
- [ ] `everygraph open graph.eg` (the command is {{#f4-04-map-entry-points}}'s; this issue adds the live endpoints to it) starts a server bound to **127.0.0.1 only** by default (binding elsewhere requires an explicit flag and prints a warning) and opens the viewer
- [ ] Endpoints: tiles, search, neighbours with paging, k-hop with a `limit`, shortest path, node/edge properties, view definition (filter) → recomputed overlays
- [ ] Requests carry `limit` and `timeout`, and the session a `memory` budget ("budget" means memory only, `docs/api-sketch.md` § 2.4, § 7); responses carry "truncated" flags
- [ ] Same viewer code as static mode, different data source; the engine resolves selection clauses exactly ({{#f4-02-selection-model}}) and streams layers for the tile's node ids; requests are throttled to the latest selection (Mosaic § 3; r4 § 6)
- [ ] Authentication token in the URL for multi-user machines
- [ ] A map whose `source.graph` (`docs/spec/egmap.md` § 2.2) is not the identity of the open `.eg` is refused before it is served, naming both files and the way forward (build the map again with `everygraph map`); a summary map, which has no graph identity, is served static only (2026-12-06; the check is tested in {{#f4-03-egmap-code-to-spec}})
- [ ] Results that arrive during a session follow Stolper's progressive-analytics rules (`stolper-2014-pva` design goals 4–6, read in full; r4 § 5; one case study): new results do not move what the user is looking at; a cue says newer results exist and where; the user refreshes. Partial results are exact prefixes or carry a stated error bound

**Acceptance**
- Shortest path between two clicked nodes on twitter-2010, in RAM: latency from click to drawn path recorded, beside the latency classes of r4 § 3 (hover and brush from pre-aggregates, a new view, a recomputation)
- A port scan confirms no listener on non-loopback interfaces by default
- A request without the token is refused (test)

**Depends on** {{#m5-05-viewer-core}}, {{#m7-01-point-queries}}, {{#m7-02-shortest-paths}}, {{#f4-02-selection-model}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`; the viewer's rows of 2026-11-30).** Same screens as the static viewer (`design/preview/style/viewer.html`), with its selection as clauses joined by "or", region colours by top-level region, outlines by rank and one-line caption; live mode adds answers the file cannot hold (full neighbourhoods, arbitrary paths, filters), and resolves a multi-clause selection exactly where static mode reads the region table. The server prints the line shown in `cli.md` ("Serving on http://127.0.0.1:… (this computer only)").
