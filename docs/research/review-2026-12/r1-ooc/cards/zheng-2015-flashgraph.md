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
read: full
read_parts: [the whole paper: §§ 1–7, Tables 1–2, Figs. 1–14 (bar values only where the text states them), reference list]
retrieved: 2026-11-30 (full read in checkpoint 2)
area: r1-ooc
cites: []
cited_by: [zhu-2015-gridgraph, liu-2017-graphene, chen-2025-acgraph]
---
**Problem and contract.** Semi-external graph processing: vertex state in memory, edge
lists on an SSD array, a vertex-centric programming model.

**How it works.** Built on SAFS, a user-space file system with its own scalable page cache
and an asynchronous "user-task" interface: vertex code runs on the data in the SAFS page
cache, so there is "no memory allocation and copy for asynchronous I/O" (§ 3.1). FlashGraph
merges I/O requests itself, only for the same or adjacent 4 KiB pages, which is "much more
light-weight" than relying on SAFS, the file system or the block layer (§ 3.6, § 5.5.1,
Fig. 12). It reads only the edge lists a computation needs (selective access). SAFS has
one I/O thread per SSD issuing Linux AIO (§ 3.1). The per-thread scheduler runs vertices in
id order, keeps up to about 4,000 running vertices per thread to merge requests, and
**alternates the scan direction between iterations** "so that pages accessed at the end of
the previous iteration [are] accessed at the beginning of the current iteration" (§ 3.7).
The in-memory index costs about 1.25 B per vertex (undirected) by storing degrees and one
offset per 32 lists (§ 3.5.1). PageRank is the delta-push form with at most 30 iterations;
fewer vertices are active as it converges (§ 4).

**Results, with their conditions.** 32 cores with hyper-threading, an array of SSDs giving
"around a million IOPS" (§ 5.1). Semi-external FlashGraph with a 1 GB cache keeps "up to
80%" of its in-memory version's performance; BFS and TC at least 40% (§ 5.1, Fig. 8; bar
values not in the text). "Most applications saturate CPU before saturating I/O" (§ 5.1);
triangle counting used "almost 8 CPU cores" in kernel space for its small requests
(Fig. 9). Cache size (§ 5.6, Fig. 14): with 1 GB, every application reaches at least 65% of
its performance with 32 GB; WCC and BC about 90%; PageRank gains most from a larger cache
because it runs more iterations.

Other results: 4 KiB SAFS pages beat larger pages for every application, even WCC
(§ 5.5.2, Fig. 13); random vertex order loses most of the performance of id order
(Fig. 12). Page graph (3.4 B vertices, 129 B edges, 4 GB cache): BFS 298 s with 22 GB of
memory, PageRank 2,041 s, TC 7,818 s (Table 2). Machine: 4 × Xeon E5-4620 (32 cores, HT),
512 GB, 15 OCZ Vertex 4 SSDs at about 900,000 reads/s, Linux 3.2.30, 32 threads (§ 5).

**Limits.** An SSD array, not one drive. The in-memory baseline is FlashGraph itself, not
the best in-memory code; Galois beats it on BFS and BC (direction-optimizing BFS, which
FlashGraph does not use semi-externally because it would read both edge directions,
§ 5.2). Ratios are read from bar charts. Its PageRank is a converging delta-push, not a
fixed number of dense iterations, so "PR performs the best" is not our PageRank.

**Takeaways for Everygraph.**
- The best published semi-external engine is CPU-bound with a user-space cache and
  asynchronous reads, and reaches "up to 80%" of its own in-memory version in its best
  applications (40% in the worst): our #46 goal (1.35×, i.e. 0.74) is in line, and the
  lever is CPU per byte, not bandwidth (synthesis § 1.3). P1 (exploratory) gives 1.08×
  with direct reads for our dense PageRank; the two are different kernels and machines,
  so this is a calibration, not a comparison. Where: #46.
- Alternating scan direction between iterations is FlashGraph's own technique (§ 3.7),
  the same as #46's alternating scans.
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
