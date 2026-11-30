---
id: zheng-2015-flashgraph
title: "FlashGraph: Processing Billion-Node Graphs on an Array of Commodity SSDs"
authors: Da Zheng, Disa Mhembere, Randal Burns, Joshua Vogelstein, Carey E. Priebe, Alexander S. Szalay
year: 2015
venue: FAST 2015
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/fast15/technical-sessions/presentation/zheng
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/flashgraph-fast15.pdf sha256:da1b7837bcd7460af27006b19dd9c17157cc30722ef1e3ffbca84dce417ffffa
code: https://github.com/flashxio/FlashX (Apache-2.0; not read in this checkpoint)
record: S2:23c2282d751ed5ef1bb55abf81a6451159a866f1 (arXiv 1408.0500)
read: partial
read_parts: [abstract, § 1, § 3.1 SAFS, § 3.3 execution, § 5 intro, § 5.1 and Figs. 8–9, § 5.6 and Fig. 14, § 6]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [zhu-2015-gridgraph, liu-2017-graphene, chen-2025-acgraph]
---
**Problem and contract.** Semi-external graph processing: vertex state in memory, edge
lists on an SSD array, a vertex-centric programming model.

**How it works.** Built on SAFS, a user-space file system with its own scalable page cache
and an asynchronous "user-task" interface: vertex code runs on the data in the SAFS page
cache, so there is "no memory allocation and copy for asynchronous I/O" (§ 3.1). FlashGraph
merges I/O requests itself, which is "much more light-weight" than relying on the Linux
block layer (§ 5.5). It reads only the edge lists a computation needs (selective access).

**Results, with their conditions.** 32 cores with hyper-threading, an array of SSDs giving
"around a million IOPS" (§ 5.1). Semi-external FlashGraph with a 1 GB cache keeps "up to
80%" of its in-memory version's performance; BFS and TC at least 40% (§ 5.1, Fig. 8; bar
values not in the text). "Most applications saturate CPU before saturating I/O" (§ 5.1);
triangle counting used "almost 8 CPU cores" in kernel space for its small requests
(Fig. 9). Cache size (§ 5.6, Fig. 14): with 1 GB, every application reaches at least 65% of
its performance with 32 GB; WCC and BC about 90%; PageRank gains most from a larger cache
because it runs more iterations.

**Limits.** An SSD array, not one drive. The in-memory baseline is FlashGraph itself, not
the best in-memory code. Ratios are read from bar charts.

**Takeaways for Everygraph.**
- The best published semi-external engine is CPU-bound with a user-space cache and
  asynchronous reads, and reaches about 0.8 of in-memory: our #46 goal (1.35×, i.e. 0.74)
  is in line, and the lever is CPU per byte, not bandwidth (synthesis § 1.3). Where: #46.
  Test: P1.
- Kernel-space CPU for I/O is a known cost (Fig. 9): it supports H1.
- The cache-size curve is smooth and flattens early: evidence for § 2's "use memory where
  the model says it helps".

**Safe claims and do-not-claim.**
- Safe: FlashGraph reports up to 80% of its in-memory performance with a 1 GB cache on an
  SSD array, and CPU saturation before I/O saturation for most applications.
- Do not claim: a ratio for PageRank alone (only "BC, WCC and PR perform the best"); any
  comparison with our numbers.

**Citation leads.** SAFS (Zheng et al., ICS'13 / SC'13); Graphyti (Louvain on FlashGraph,
earlier review); FlashR; later citers ACGraph, Blaze, CAVE.

**Decision proposed.** adopt as calibration and as support for H1/H2; no code to take.
