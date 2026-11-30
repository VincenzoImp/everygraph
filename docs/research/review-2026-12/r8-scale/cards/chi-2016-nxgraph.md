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
read: partial
read_parts: [abstract, §I, §II (DSSS structure, Table I), §III-B (SPU, DPU, MPU with I/O formulas and Alg. 6–7); §IV results skimmed]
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

**Results, with their conditions.** §III-B states DPU is about 2–3× slower than SPU
(§IV-B3). PageRank on Twitter (1.5 B edges) in 2.05 s per the abstract (machine and
iterations in §IV, not re-checked).

**Limits.** Hub size depends on in-sub-shard degree, which falls as P grows. Results on
graphs that fit in memory dominate the evaluation. Not deterministic by design (not
discussed).

**Takeaways for Everygraph.**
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

**Safe claims and do-not-claim.** Safe: "NXgraph's MPU spills only the sub-shards whose
source and destination intervals are both on disk (Chi et al. 2016, §III-B3)". Do not
claim its speed figures for our hardware or codec.

**Citation leads.** GraphChi, VENUS, GridGraph (r1-ooc); later grid systems (Lumos,
Seraph); FPGA follow-ups by the same group (ForeGraph, FPGP).

**Decision proposed.** adopt (the MPU idea as the shape of any fully external regime);
build nothing now.
