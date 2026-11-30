---
id: chi-2016-nxgraph
title: "NXgraph: An efficient graph processing system on a single machine"
authors: Yuze Chi, Guohao Dai, Yu Wang, Guangyu Sun, Guoliang Li, Huazhong Yang
year: 2016
venue: ICDE 2016, pp. 409–420
doi: 10.1109/ICDE.2016.7498258
arxiv: 1510.06916
record: arXiv:1510.06916
fulltext: https://arxiv.org/abs/1510.06916
local: /home/tux/graphlab/papers/r8-scale/2016-chi-nxgraph.pdf sha256:a44e202c1e7c24c64d2b884bf1ae5a74b491634491449c3ce8bd15604d3e532a
code: none checked
read: full
read_parts: [abstract, §I–VI, Tables I–VI, Figs. 1–12, Alg. 1–7; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Synchronous vertex programs (PageRank, BFS, WCC, SCC) on one
machine when the graph, and possibly the vertex attributes, exceed memory.

**How it works.** *Destination-Sorted Sub-Shards (DSSS)*: vertices are cut into P
intervals; edges into P² sub-shards by (source interval, destination interval); inside a
sub-shard edges are sorted by destination (§II). Three update strategies, chosen by the
memory budget B_M (§III-B):
- *SPU* (all attributes fit, two copies "ping-pong"): read per iteration
  `m·B_e + 2n·B_a − B_M`, zero when everything fits.
- *DPU* (nothing fits): a per-sub-shard *hub* holds, for each destination of the
  sub-shard, the combined increment from its source interval. ToHub phase by rows, then
  FromHub phase by columns. Read `m·(B_e + (B_a+B_v)/d) + n·B_a`, write
  `m·(B_a+B_v)/d + n·B_a`, where d is the average in-degree of destinations inside a
  sub-shard (10–20 on Yahoo-web). The cost does not depend on P or on B_M.
- *MPU*: Q of the P intervals stay in memory. Sub-shards with both ends resident use SPU;
  only the (P−Q)² sub-shards whose both ends are on disk go through hubs (Alg. 7).

*TurboGraph-like 2-D update* (§III-C; this is the block nested-loop form of m9-07):
load as many source and destination intervals as fit, then replace them. With Q = 0 and
the best P = 2nB_a/B_M, I/O per iteration is `m·B_e + 2(n·B_a)²/B_M + n·B_a`: the state
term grows as 1/B_M. MPU with Q = B_M·P/(2nB_a) moves
`m·B_e + 2m(1 − B_M/2nB_a)²(B_a+B_v)/d + 2(1 − B_M/2nB_a)·n·B_a` (§III-C, Table II).

**Results, with their conditions.**
- *MPU against the 2-D form is an I/O model, not a measurement.* Fig. 6 plots the ratio
  of the two formulas on Yahoo-web (n = 7.2·10^8, m = 6.63·10^9) with d = 15, B_v = 4,
  B_a = 8, B_e ≈ 4, for B_M from 0 to 2nB_a: MPU moves fewer bytes at every budget
  (§III-C). d = 10–20 is "from experimental results" on Yahoo-web, with no table.
- *No run had state larger than memory.* All runs: i7 6-core, 12 threads, 16 GB unless
  stated, two SATA SSDs in RAID-0, PageRank 10 iterations (§IV-A). Yahoo-web state
  (2 × 720 M × 8 B ≈ 11.5 GB) fits the 16 GB budget, so SPU ran. The only DPU numbers are
  the forced SPU-vs-DPU runs of Fig. 8: DPU 2–3× slower. MPU itself is never measured.
- Destination-sorted sub-shards with fine-grained parallelism beat source-sorted and
  unsorted layouts on all three graphs (Table IV, up to 3.5×). P = 12–48 intervals were
  good (Fig. 7).
- Twitter PageRank 2.05 s per iteration (8 threads, 16 GB, SSD, Table VI) against numbers
  cited from other papers on other machines (Tables V–VI): not like for like.
- TurboGraph beat NXgraph on WCC of Yahoo-web: NXgraph cannot open the millions of
  sub-shard files that small intervals need (§IV-D, Fig. 12).
- The OS page cache was not disabled; the authors say budgets below physical memory are
  not controlled (§IV-A).

**Limits.** Hub size depends on in-sub-shard degree, which falls as P grows. The fully
external claims (DPU, MPU, Fig. 6) rest on the I/O model and an assumed d; no run had state
larger than memory. One file per sub-shard limits P. Determinism is not discussed; the
FromHub phase reads hubs by column in source-interval order (Alg. 6–7), so a sequential
accumulation per destination has a fixed order.

**Takeaways for Everygraph.**
0. *The m9-07 comparison must use combined spill, not raw spill.* Against the 2-D form,
   the hub spill costs about `2m(B_a+B_v)/d` per iteration, not `2m(B_a+B_v)`. With
   d = 10–20 this model favours MPU at every budget below the state size. This
   contradicts our checkpoint-1 reading of the m9-07 note (synthesis § 2) and makes the
   pair count of experiment E3 the deciding number. Test: E3 on Friendster and
   twitter-2010 gives d per block count directly.
1. *MPU is the partial-residency form the owner asks for.* Keep as many state intervals
   resident as the budget allows; only the cross pairs of non-resident intervals pay the
   spill. Bytes moved fall smoothly as the budget grows, with no step at "state fits".
   Where: the m9-07 design note and r11-architecture's planner note (smooth use of the
   budget). Conditions: only when the O(n) state exceeds the budget. Cost: a derived
   grid artifact (P² sub-shards) plus hubs. Test: arithmetic of DPU and MPU bytes on
   Friendster and the WDC host graph from the pair counts.
2. *The hub is the combined packet of Split-Accumulate* (chen-2002-iopagerank), and the
   FromHub phase visits source intervals in order, so the term order per destination can
   be the in-RAM order (with lane partials, see that card).

**Safe claims and do-not-claim.** Safe: "NXgraph's I/O model favours combined hub spill with partial residency over the 2-D replacement form at every budget below the state size, for d = 15 (§III-C, Fig. 6)". Do not claim that this was measured. Also safe: "NXgraph's MPU spills only the sub-shards whose
source and destination intervals are both on disk (Chi et al. 2016, §III-B3)". Do not
claim its speed figures for our hardware or codec.

**Citation leads.** GraphChi, VENUS, GridGraph (r1-ooc); later grid systems (Lumos,
Seraph); FPGA follow-ups by the same group (ForeGraph, FPGP).

**Decision proposed.** adopt (the MPU idea as the shape of any fully external regime);
build nothing now.
