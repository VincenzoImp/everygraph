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
read: full
read_parts: [all 15 pages: §§ 1–7, Algorithms 1–3, Tables 1–7, Figs. 1–9 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: [yang-2024-grafu, liao-2026-kedagraph, yang-2024-seraph, huan-2025-gem]
---
**Problem and contract.** Out-of-core BSP processing on GridGraph that computes values of
iteration t+1 while edges of iteration t are in memory, keeping synchronous semantics.

**How it works.** Partial aggregation: in iteration t, edges with p(u) < p(v) (and, with
intra-partition propagation, p(u) = p(v) while the partition is held) add `u_t` into
`secondary_sum[v]` (Algorithm 3, `CROSSPROPAGATE` with `ATOMICADD`). A secondary layout on
disk holds only the remaining edges, read in odd iterations (§ 3.3). Propagation distance 2
only: distance 3 gives under 0.01% of edges (Table 2). Degree-based partition heuristics
(HOF, HIL, HRF) raise the share (§ 5.3).

**Results, with their conditions.** AWS h1.2xlarge: 8 vCPU, 32 GB, one HDD at 278 MB/s;
TT, FT, YH, 10 iterations of six algorithms. Cross-iteration propagation covers 67.5–93.8%
(Table 6); LUMOS 1.65–1.74× faster than GridGraph (Table 5); GridGraph spends 74–83% of its
time reading (§ 6.2). RMAT29 PageRank, 64 GB: on 1 HDD 1.8×, on 2–4 HDDs 1.3–1.4×; on 1–4
i3.8xlarge NVMe SSDs (1.2–3.9 GB/s) about 1.4× and "doesn't vary much as SSDs increase"
(§ 6.3, Fig. 7). Disk space +7–33%.

**Limits.** Atomic float adds: the summation order depends on thread timing, so results are
not bit-identical between runs, let alone to an in-RAM BSP run. The gain falls as bandwidth
rises. Seraph (FAST'24) measured LUMOS at "barely any improvement" over GridGraph for
PageRank except on Twitter, on 2 NVMe drives (`yang-2024-seraph` § 4.1).

**Takeaways for Everygraph.**
- Future values save bytes; on fast drives the saving shrinks (their own NVMe runs and
  Seraph's independent ones). Our PageRank is not byte-bound with direct reads (P1). The
  order of additions also breaks D14 unless made fixed. Reject for now, on a full read.

**Safe claims and do-not-claim.**
- Safe: LUMOS was 1.65–1.74× faster than GridGraph on one HDD, about 1.4× on NVMe SSDs, in
  its evaluation.
- Do not claim: bit-identical results to BSP; that the HDD gain holds on NVMe.

**Citation leads.** Grafu; GraphSD; KedaGraph; Seraph's independent test; DynamicShards.

**Decision proposed.** reject for now (synthesis § 6 item 8).
