---
id: yang-2024-seraph
title: "Seraph: Towards Scalable and Efficient Fully-external Graph Computation via On-demand Processing"
authors: Tsun-Yu Yang, Yizou Chen, Yuhong Liang, Ming-Chang Yang
year: 2024
venue: FAST 2024
doi: none (USENIX)
fulltext: https://www.usenix.org/system/files/fast24-yang-tsun-yu.pdf
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/seraph-fast24.pdf sha256:88e086eb517592d9baa2d7390a2eb243b6289fbb52c713aa2d80d767b56b77fc
code: not found
record: S2:0c3a3e5fccac42ef39636d676238b3f46ec4baf8
read: secondary
read_parts: [abstract and § 1 spot-read here (on-demand processing, hybrid format, vertex passing, selective pre-computation); the earlier review read it in full (ooc.md, memory-bounded-algorithms.md addendum 1)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: [yang-2025-seraph]
---
**Problem and contract.** Fully external computation: neither vertex data nor edges fit in
memory. Principle: on-demand processing (read the needed data) instead of sequential
streaming.

**How it works.** A hybrid row/grid format; vertex partitions memory-mapped one at a time;
**vertex passing** buffers updates to vertices on storage; **selective pre-computation**
reuses loaded data to save I/O (abstract, § 1).

**Results, with their conditions.** From the earlier review: RMAT with 8.6 B vertices and
112 B edges in 18 GB; 4.0–8.9× over CLIP, V-Part and GridGraph (Xeon 8160, 2 NVMe at
6 GB/s); pre-computation −16.1% time on average. Not re-checked here.

**Limits.** Vertex passing writes about 8 B per entry per iteration in our terms (earlier
review arithmetic: 29 GB per PageRank iteration on Friendster).

**Takeaways for Everygraph.** On-demand reads of active records are built (PR #254). Vertex
passing is the non-deterministic-friendly alternative to the 2-D grid for #114; the grid is
preferred for D14 (earlier review P7).

**Safe claims and do-not-claim.**
- Safe: Seraph processes graphs whose vertex data exceed memory, with on-demand reads.
- Do not claim: the speed-ups without the earlier review's table references.

**Citation leads.** Seraph TOS 2025 (yang-2025-seraph); Oasis FAST'25 (same group); V-Part;
CLIP.

**Decision proposed.** adopted in part (on-demand reads, built); the rest deferred to #114.
