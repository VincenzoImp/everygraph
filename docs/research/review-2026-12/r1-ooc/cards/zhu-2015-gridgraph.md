---
id: zhu-2015-gridgraph
title: "GridGraph: Large-Scale Graph Processing on a Single Machine Using 2-Level Hierarchical Partitioning"
authors: Xiaowei Zhu, Wentao Han, Wenguang Chen
year: 2015
venue: USENIX ATC 2015
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/atc15/technical-session/presentation/zhu
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/gridgraph-atc15.pdf sha256:45484cd1739df0b6582b2f8fe63e56262d644e88f93f5d2ac547df4bac39aec2
code: https://github.com/thu-pacman/GridGraph (licence not checked in this checkpoint)
record: S2:96f927ca20b614b3387b1187258e9a6877dbee53
read: partial
read_parts: [§ 2.1 grid format, § 3 streaming-apply and selective scheduling (text near l. 350), § 4.2–4.5 (I/O amount, page cache, scalability)]
retrieved: 2026-11-30
area: r1-ooc
cites: [roy-2013-xstream]
cited_by: [sun-2019-graphmp, yang-2024-seraph]
---
**Problem and contract.** Out-of-core processing on one machine with a 2-D grid of edge
blocks; vertex chunks of source and destination; streaming-apply updates (BSP).

**How it works.** Edges are partitioned into P×P blocks. A pass streams blocks in
column-oriented order so the destination chunk stays in memory while its sources stream.
Selective scheduling skips blocks whose source chunk has no active vertex. Memory: only a
small streaming buffer, "so that other free memory can be used by page cache to hold edge
data, which is very useful when active edge data becomes small enough to fit into memory"
(§ 3).

**Results, with their conditions.** I/O amount falls with convergence; once the active edges
fit in memory, "the page cache could buffer almost all of the edges … thus complete the
following computations very fast", more on web graphs than social graphs (§ 4.2–4.3). With
direct I/O on i2 instances, performance "scales almost linearly with disk bandwidth"
(§ 4.5). Their machines: AWS i2 and d2 instances.

**Limits.** Raw 4-byte edges; partial residency is left to the kernel; no budget control.

**Takeaways for Everygraph.**
- Block skipping is built (task skip on `main`, PR #254). Nothing new to take.
- GridGraph's partial residency is the kernel page cache, as ours is today: it gives a
  smooth byte curve, with no accounting and no control (synthesis § 2.1). The explicit form
  is GraphMP's.
- The 2-D grid is the deterministic fully external form for #114 (earlier review P7).

**Safe claims and do-not-claim.**
- Safe: GridGraph needs only streaming buffers and leaves the rest of memory to the page
  cache, which holds the active edges once they fit.
- Do not claim: an explicit cache in GridGraph; numbers comparable to ours.

**Citation leads.** X-Stream; GraphChi; Mosaic; Lumos and Grafu (future values on
GridGraph-like layouts); Seraph (fully external against GridGraph).

**Decision proposed.** monitor; the grid stays the reference for #114.
