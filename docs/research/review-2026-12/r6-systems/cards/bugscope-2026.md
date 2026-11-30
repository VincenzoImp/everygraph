---
id: bugscope-2026
title: Bugscope, a native graph visualizer for LadybugDB
authors: LadybugDB contributors
year: 2026
venue: software
code: https://github.com/LadybugDB/bugscope @ d4267b3d151160460469cd67cf59f0cc5cacbce4 (2026-10-29; no licence file and no SPDX licence on GitHub)
read: code
read_parts: [README.md (full), src/backend.rs:1-40, 85-95, 533-700, 1982-2010, src/cli.rs:14-66, src/ui.rs:240-360 and 530-565]
retrieved: 2026-11-30
area: r6-systems
record: none (software)
cites: [ladybugdb-2026, icebug-2026]
cited_by: []
---
**Problem and contract.** A desktop viewer (Rust, GPUI) that opens a LadybugDB file,
draws a live force-directed node-link view, and shows a treemap and a sunburst of Leiden
communities sized by PageRank, an insights pane, a Cypher shell and breadcrumbs for
drill-down.

**How it works, and the edge cap.**
- `EDGE_SCAN_LIMIT = 10_000` edges (backend.rs:91); `--limit <N>` overrides it
  (cli.rs:14-66). Search scans the first 50,000 nodes; a neighbourhood shows 120
  neighbours (backend.rs:92-94).
- `collect_edges_csr` asks LadybugDB for the **whole** CSR of each rel table as Arrow
  (`MATCH (a)-[r:REL]->(b) RETURN a.rowid, r.rowid, b.rowid`), then keeps the first
  `limit` entries in source-id order and stops (backend.rs:533-580). The full scan and
  CSR are paid; the sample is a prefix of low source ids, not a random or structural
  sample.
- *Global vs local.* The treemap and insights run Icebug PageRank and Leiden in-process
  on "whatever is displayed": the 10,000-edge prefix, a Cypher result, or a neighbourhood
  (README "Graph analytics"; backend.rs:1987-1998). These are local results on a biased
  sample, shown without a label that says so. Global results exist only through
  `CALL PROJECT_GRAPH` and `GDS_*` in the shell, which the views do not use by default.
- Layout: a force simulation at 30 Hz on the sample (README).

**Memory and structure.** No budget. Backend, layout model, treemap geometry and UI are
separate files (README "Project structure"). Arrow is pinned to 55 for lbug and 56 for
Icebug through an alias: three native libraries must agree (README).

**Results.** None published.

**Limits.** 10,000 edges by default; prefix sampling; local analytics presented like
global ones; no licence file (so no reuse of code is possible).

**Takeaways for Everygraph.**
1. *The honest-map argument has a live counter-example:* a viewer that computes
   communities and PageRank on a prefix of 10,000 edges and draws them as the graph's
   structure. Our map computes globally and must say so; when we show a local view, the
   view must be labelled "local" and say what it was cut from (r4-maps and r10-users).
2. *The workflow is the same as ours* (store → query → analyse → communities → view)
   but every stage between the store and the view caps or copies. Comparison in the
   synthesis § 4.
3. Treemap and sunburst of communities as alternatives to the map: r4-maps already lists
   treemaps; Bugscope is one more reference.

**Safe claims and do-not-claim.** Safe: "Bugscope loads 10,000 edges by default, as a prefix in source-id order, and runs PageRank and Leiden on that sample (backend.rs:91, 533-580)". Do not claim: anything about its rendering speed (none published).

**Citation leads.** bugscope-tauri (the web predecessor); disktree (its treemap source); GPUI.

**Decision proposed.** monitor. It is a competitor in the workflow, not in scale.
