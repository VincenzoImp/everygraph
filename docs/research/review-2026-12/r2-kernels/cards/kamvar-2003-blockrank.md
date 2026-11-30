---
id: kamvar-2003-blockrank
title: Exploiting the Block Structure of the Web for Computing PageRank
authors: Sepandar Kamvar, Taher Haveliwala, Christopher Manning, Gene Golub
year: 2003
venue: Stanford technical report
record: none found by API (technical report)
fulltext: Stanford report via the Wayback Machine
local: /home/tux/graphlab/papers/r2-kernels/2003-kamvar-blockrank.pdf sha256:c8c31ebda0a5bcde36ddfc2b7b831be05579dff1aa79f8329e9d1525903ffa19
read: partial
read_parts: [§4–6, Tables 5–7] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Local PageRank per host, then PageRank on the host graph; their combination is the start vector of a normal power iteration (same fixed point).

**Results, with their conditions.** Table 7: iterations 28 → 18 on LargeWeb, 50 → 27 on Stanford/Berkeley. Table 6 wall time on LargeWeb: standard 180 min, URL-sorted 88 min, BlockRank 81 min including 25 min of setup: almost all of the 2× comes from the sorted order, 7% from BlockRank.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** A good start vector is the useful part; a previous result (warm start) is the cheap deterministic form.

**Safe claims and do-not-claim.** Do not claim BlockRank halves PageRank time: the order does.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject.
