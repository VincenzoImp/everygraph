---
id: vora-2019-lumos
title: "Lumos: Dependency-Driven Disk-based Graph Processing"
authors: Keval Vora
year: 2019
venue: USENIX ATC 2019
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/atc19/presentation/vora
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/lumos-atc19.pdf sha256:a82d2b48aa391f695719d77245518f85de7d155fe6b15696ad20447a35dc3534
code: https://github.com/pdclab/lumos (licence not checked)
record: S2:ccd688b7d659c1773d29c6c4d3c651e62f4f6c37
read: partial
read_parts: [abstract, § 1 (contributions and headline result), § 3 cross-iteration propagation (partial aggregation) spot-read; the earlier review read it in full (helper)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: [yang-2024-grafu, liao-2026-kedagraph]
---
**Problem and contract.** Out-of-core BSP processing that computes future values while it
holds data, keeping synchronous semantics.

**How it works.** Built on GridGraph. While partition data are loaded in iteration t, values
of iteration t+1 are computed for vertices whose dependencies are satisfied, through
*partial aggregations* that collect contributions as they become available (§ 1, § 3).
Selective scheduling and light partitioning are added.

**Results, with their conditions.** Future values computed across "71-97% of edges", which
"eliminates the corresponding amount of disk I/O", and LUMOS is "1.8× faster than GridGraph"
(§ 1). The earlier review read § 6.3: about 1.4× on SSDs for RMAT29, from 1.8× on one HDD.

**Limits.** Partial aggregations add terms in the order partitions are loaded: the order is
fixed by the layout, but it differs from plain BSP's order, so float results differ from a
BSP run in RAM.

**Takeaways for Everygraph.** Not worth it now: our PageRank's I/O can hide behind its
compute on NVMe (synthesis § 2.3), and future values would need a fixed partial-sum order
to keep D14.

**Safe claims and do-not-claim.**
- Safe: LUMOS computes future values across 71–97% of edges and is 1.8× faster than
  GridGraph in its evaluation.
- Do not claim: bit-identical results to BSP; the SSD figure without the earlier review's
  reference.

**Citation leads.** Grafu; GraphSD; KedaGraph (uses LUMOS as baseline); Wonderland.

**Decision proposed.** reject for now (synthesis § 6 item 8).
