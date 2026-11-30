---
id: yang-2024-grafu
title: "Grafu: Unleashing the Full Potential of Future Value Computation for Out-of-core Synchronous Graph Processing"
authors: Tsun-Yu Yang, Cale England, Yi Li, Bingzhe Li, Ming-Chang Yang
year: 2024
venue: ASPLOS 2024
doi: 10.1145/3620665.3640409
fulltext: none obtained (ACM DL, HTTP 403 to scripts; no copy on the first author's page)
local: none
code: none found (GitHub search "Grafu graph")
record: S2:1aed767b103863a43ec33ae5cbfeddc99fe1f374
read: abstract
read_parts: [abstract (ASPLOS 2024 abstracts page via a search engine)]
retrieved: 2026-11-30
area: r1-ooc
cites: [vora-2019-lumos]
cited_by: [xu-2026-survey]
---
**Problem and contract.** Future-value computation (as in LUMOS) under synchronous
semantics, out of core.

**How it works (abstract).** Three designs; two are named: a *conditional barrier* that
removes barriers while keeping the iteration dependency, and a *greedy coloring* reordering
to cut the extra memory that future values need.

**Results, with their conditions.** "Significantly outperforms" other systems on
billion-scale graphs. A citing work quoted by a search engine says "up to 50% lower runtime
and I/O" than GridGraph; not verified.

**Limits.** Whether the results are bit-identical to plain BSP is not stated in the abstract.

**Takeaways for Everygraph.** The elevator (alternating) scan order attributed to Grafu is
built in #46 (`Settings::alternate`). Future values change the order of floating-point
additions unless the partial sums keep a fixed order; with our fixed reduction blocks that
may be possible, but it is not worth it while the I/O hides behind compute (synthesis § 2.3).

**Safe claims and do-not-claim.**
- Safe: Grafu targets future-value computation with synchronous semantics.
- Do not claim: that #46's alternating order comes from Grafu's text (we have not read it);
  any speed-up.

**Citation leads.** LUMOS; GraphSD (cross-iteration updates); the survey.

**Decision proposed.** monitor; missing.md (priority 3).
