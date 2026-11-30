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
read: full
read_parts: [all 16 pages: §§ 1–6, Tables 1–3, Figs. 1–12 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zhu-2015-gridgraph, vora-2019-lumos, liu-2017-graphene]
cited_by: [yang-2025-seraph]
---
**Problem and contract.** Fully external computation: vertex data and edges both larger
than memory; memory O(c) independent of graph size.

**How it works.** On-demand reads of active edge lists instead of grid streaming (§ 2.3:
GridGraph-ODP beat GridGraph and CLIP by 59.0% and 36.3% on SSDs, lost 24.1% on HDD).
**Hybrid format:** grids with many edges stay in grid format; sparse ones and diagonal ones
in row format (Twitter: 14 of 64 grids in grid format; Eu2015 all row format) (§ 3.2).
**Vertex passing:** updates to vertices not in memory go to 1 MB per-partition buffers spilled
to log files and merged when the partition is loaded (§ 3.3). **Selective pre-computation:**
future active vertices within an id gap of 32 of current ones are processed now, to reuse
loaded pages (§ 3.4). Vertex and index data through `mmap`; edges through Linux AIO with
direct I/O (§ 3.5).

**Results, with their conditions.** Xeon Platinum 8160, 16 threads by taskset, cgroups,
2 Samsung NVMe at 6 GB/s total. Memory: 130 MB (Twitter) to 18 GB (RMAT, 112 B edges)
(Table 3). Over GridGraph, V-Part, CLIP: 8.9×, 4.9×, 4.0× time on asynchronous kernels;
**V-Part and CLIP are the authors' own re-implementations** (§ 4). PageRank: "all systems
perform similarly"; LUMOS "improves GridGraph by 39.8% on Twitter, but barely any improvement
on the other evaluated graphs" (§ 4.1). Pre-computation −16.1% time on average, not usable
for PageRank (§ 4.2.2). Memory sweep on Gsh2015 (900 MB, 2.4, 4.8, 16 GB): every
fully-external system gets faster with memory; Seraph at 4.2 GB is within 10.6% of Graphene
at 16 GB; Ligra+ with 7.2× the memory is 1.83× faster on average, 2.87× on PageRank
(§ 4.3, Fig. 12).

**Limits.** Re-implemented baselines; vertex passing writes per-update logs (earlier review:
about 29 GB per PageRank iteration on Friendster, arithmetic). Pre-computation changes
evaluation order (asynchronous kernels only).

**Takeaways for Everygraph.**
- On-demand reads of active records: built (PR #254).
- An **independent test of future values on NVMe**: barely any gain for PageRank. Supports
  rejecting LUMOS/Grafu-style future values for us (§ 6 item 8).
- A smooth time-against-memory curve for a fully external design, and a memory-to-speed
  exchange rate against semi-external (Graphene) and in-memory (Ligra+): context for #114.
- For #114, vertex passing is the non-deterministic-friendly alternative to a 2-D grid; the
  grid stays preferred for D14 (earlier review P7).

**Safe claims and do-not-claim.**
- Safe: in Seraph's PageRank runs on NVMe, LUMOS improved GridGraph by 39.8% on Twitter and
  barely at all on the other graphs.
- Do not claim: Seraph's speed-ups over CLIP or V-Part as comparisons with the original
  systems (re-implementations).

**Citation leads.** Seraph TOS 2025; Oasis (FAST'25); V-Part; CLIP; GridGraph-ODP.

**Decision proposed.** adopted in part (on-demand reads, built); the rest deferred to #114.
