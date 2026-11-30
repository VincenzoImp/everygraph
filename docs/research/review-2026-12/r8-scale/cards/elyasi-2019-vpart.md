---
id: elyasi-2019-vpart
title: "Large-scale graph processing on emerging storage devices"
authors: Nima Elyasi, Changho Choi, Anand Sivasubramaniam
year: 2019
venue: USENIX FAST 2019, pp. 309–316
doi: none (USENIX open access)
record: OpenAlex record "Large-scale graph processing on emerging storage devices" in /home/tux/graphlab/review-2026-12/citegraph/r8-scale-seeds.tsv (row 71); publisher page https://www.usenix.org/conference/fast19/presentation/elyasi
fulltext: https://www.usenix.org/system/files/fast19-elyasi.pdf
local: /home/tux/graphlab/papers/r8-scale/2019-elyasi-largescale.pdf sha256:71790865c3d12024ac44d1ed5731bec2a27af9a6bd857d361a88706b7bb5d9e8
code: none found
read: full
read_parts: [§1–5, Table 1 (text), Figs. 1–9]
retrieved: 2026-11-30
area: r8-scale
cites: [jun-2018-grafboost]
cited_by: []
---
**Problem and contract.** Fully external push-style vertex programs (PageRank, BFS) with
vertex and edge data on NVMe SSDs and only one partition of vertex state in RAM. Seraph
calls this system V-Part.

**How it works.**
- Destination vertices are cut into partitions that fit the RAM given to them (2 GB in the
  runs). Each partition has a *source vertex table*: a mirror of every source with an
  edge into the partition, with its value and the offset of its out-edges. A greedy pass
  assigns each destination to one partition and keeps the mirror count low (§3.1).
- Per partition: load its destination state; stream its source table in 32 MB chunks;
  read the active sources' edges on demand; push updates through per-range buffers
  (§3.2). Then write the new values to the mirrors of the other partitions, in id order,
  sequentially (Fig. 6; O(|V|) per iteration).
- No sort: the point against GraFBoost's sort-reduce, whose sort phase took about 61% of
  PageRank time on the web graph and grows with the edge factor (Figs. 1–2).

**Results, with their conditions.** 32 of 48 Xeon cores, 128 GB RAM, two Samsung NVMe SSDs
(6.4 GB/s read), the same setting as GraFBoost; graphs: WDC 2012 page graph, Twitter,
Kronecker 30–32 (§4).
- *Replication factor (mirrors per vertex) at 8 partitions:* about 4.5 on Twitter, 12%
  space overhead; 3.07 on average for the other graphs (§3.1, Fig. 4, Table 1). It grows
  sub-linearly with the partition count.
- Against GraFBoost in software: 1.8× (PageRank) and 1.6× (BFS) on average, up to 2.2×
  (PageRank, kron32); near the hardware GraFBoost for PageRank on web (Figs. 7–8).
- Mirror updates are < 15% of the time; memory work, not I/O, is often the largest part
  (Fig. 9).
- Seraph's reimplementation found V-Part 37% faster than GridGraph but 5.7% slower than
  CLIP on average (`yang-2024-seraph`, r1-ooc, §4.1).

**Limits.** A short paper: one comparison (GraFBoost), one machine, no table of absolute
times in the text. Partitioning is offline and its time is not counted. Mirrors carry the
source value, not combined destination partials.

**Takeaways for Everygraph.**
1. *A measured pair count for the m9-07 comparison.* The mirror count per vertex is the
   source-side pair count p/n of synthesis § 2: about 4.5 on Twitter and 3.07 on the
   other graphs at 8 partitions. With 4-byte values and ids, the 2-D form reads
   `8·n·4 = 32n` bytes of source state per iteration (one lane), the mirror form writes
   and reads `2·4.5·n·8 = 72n` bytes. On Twitter at d = 8 the 2-D form moves fewer bytes;
   on more local graphs (r ≈ 3) the gap narrows (48n). Arithmetic from the paper's
   factors, not a measurement of either form on our codec.
2. *A third shape between 2-D and spill:* replicate the source values per destination
   partition, written once per iteration. Its cost depends on the replication factor, which
   a derived artifact can measure at build time and the planner can use.

**Safe claims and do-not-claim.** Safe: "with 8 partitions, the source-mirror replication
factor was about 4.5 on Twitter and 3.07 on average on the other graphs (Elyasi et al.
2019, §3.1)". Do not claim its speedups for our engine.

**Citation leads.** GraFBoost (jun-2018-grafboost); Seraph (r1-ooc), which reimplemented
it; Addisie et al. IISWC 2018 (heterogeneous memory).

**Decision proposed.** experiment: compute the replication factor of our graphs in E3; it
decides between the 2-D and the replicated-source forms.
