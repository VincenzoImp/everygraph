---
id: graphistry-2026
title: "Graphistry and PyGraphistry (GPU server visualization, GFQL)"
authors: Graphistry Inc.
year: 2026
venue: software (documentation)
doi: none
record: GitHub graphistry/pygraphistry README (read 2026-11-30)
fulltext: https://github.com/graphistry/pygraphistry
local: none
code: pygraphistry (BSD-3-Clause; not cloned); the visualization server is proprietary (earlier review; licence not re-checked)
read: secondary
read_parts: [pygraphistry README opening: visualization, GFQL, engines]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** GPU-accelerated visual exploration "with millions of edges",
with "drilldowns, timebars, and filtering" built in, customizable through Python,
JavaScript and REST (README); GFQL queries graphs in dataframes with Cypher syntax or
Python chains, on pandas, Polars (`engine='polars'`, Rust on CPU) or GPU (README).

**How it works.** Not read in code. The rendering and layout run on a Graphistry server
(hosted or self-hosted); the Python client uploads dataframes and receives a URL.

**Results.** Vendor claims only.

**Limits.** Server-side GPU; not a static artefact; the whole graph is uploaded.

**Takeaways for Everygraph.**
- *Dataframe-native graph queries feeding the view* (GFQL) are the closest analogue of
  our "Python result → map layer" loop; the difference is that ours must work on a static
  file and on 10⁹ edges without a GPU server.
- *Timebar + filters + drilldown* is the expected trio of linked views for analysts; our
  design has the time strip and drilldown, not attribute filters in the static mode.

**Safe claims and do-not-claim.** Safe: the features as documented. Do not quote scale.

**Citation leads.** Graphistry's "visual playground" docs; GFQL benchmarks (r6-systems).

**Decision proposed.** monitor.
