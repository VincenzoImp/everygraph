---
id: moritz-2019-falcon
title: "Falcon: Balancing Interactive Latency and Resolution Sensitivity for Scalable Linked Visualizations"
authors: Dominik Moritz, Bill Howe, Jeffrey Heer
year: 2019
venue: CHI 2019
doi: 10.1145/3290605.3300924
record: crossref doi:10.1145/3290605.3300924
fulltext: https://idl.cs.washington.edu/files/2019-Falcon-CHI.pdf
local: /home/tux/graphlab/papers/r4-maps/2019-moritz-falcon.pdf sha256:dd813a43f37e4390ae7396e73447d505bac8422a1bf0de72993a95a30eddbc3f
code: https://github.com/vega/falcon (not cloned)
read: partial
read_parts: [abstract, §1 (introduction and contributions)]
retrieved: 2026-11-30
area: r4-maps
cites: [liu-2013-immens]
cited_by: [heer-2024-mosaic]
---
**Problem and contract.** Cold-start brushing across linked views over 10⁹ records,
without precomputing a full data cube.

**How it works.** Only one view is brushed at a time: the **active view**. When the
pointer enters a view, Falcon builds an index for that view only (prefetching), so that
every brush position in it maps to precomputed counts for all other views; brush
resolution is decoupled from bin resolution (pixels of the active view) (§1). Switching
the active view costs a re-index, which users tolerate better than brush latency.

**Results.** Interactive brushing over billions of records with a database backend
(abstract; tables not read).

**Limits.** One active view; re-index delays on view switch.

**Takeaways for Everygraph.**
- *Latency-sensitive vs latency-tolerant actions:* brushing must be instant; switching
  views may take a second. For our viewer: hovering and brushing use precomputed region
  aggregates; opening a new view (a matrix, a local layout) may wait on the engine (live)
  or on chunk fetches (static).
- *Index on pointer enter* is a cheap prefetch rule for our static mode: fetch the
  chunks of the region table and of `attributes.*` for the hovered panel before the click.

**Safe claims and do-not-claim.** Safe: the active-view principle. Do not cite numbers
not read.

**Citation leads.** Mosaic; imMens; "Latency in visual analytics" (Liu & Heer 2014).

**Decision proposed.** adopt the latency classes as viewer acceptance criteria.
