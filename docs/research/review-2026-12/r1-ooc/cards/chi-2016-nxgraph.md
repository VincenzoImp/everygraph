---
id: chi-2016-nxgraph
title: "NXgraph: An Efficient Graph Processing System on a Single Machine"
authors: Yuze Chi, Guohao Dai, Yu Wang, Guangyu Sun, Guoliang Li, Huazhong Yang
year: 2016
venue: ICDE 2016 (read as arXiv 1510.06916v1)
doi: 10.1109/ICDE.2016.7498258
arxiv: 1510.06916
fulltext: https://arxiv.org/abs/1510.06916
local: /home/tux/graphlab/papers/r8-scale/2016-chi-nxgraph.pdf sha256:a44e202c1e7c24c64d2b884bf1ae5a74b491634491449c3ce8bd15604d3e532a
code: not checked
record: S2:354e6fb778152ad9db706354a1d1d02284a62587
read: full
read_parts: [the whole arXiv v1 text: §§ I–VI, Tables I–VI, Figs. 1–12 (plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: []
---
**Problem and contract.** Synchronous vertex programs on one machine with a memory budget,
graph larger than memory; vertex intervals and destination-sorted sub-shards (DSSS) on disk.

**How it works.** P intervals, P² sub-shards; edges in a sub-shard sorted by destination,
then source, so each thread owns a range of destinations and needs no lock (§ III-D).
Three update strategies chosen **from the memory budget B_M** (§ III-B):
- SPU: two copies of all intervals in memory; "if there are still memory budget left,
  sub-shards will also be actively loaded from disk to memory". Reads per iteration
  `m·B_e + 2n·B_a − B_M` when `2n·B_a < B_M < 2n·B_a + m·B_e`, and 0 above.
- DPU: intervals on disk; per sub-shard "hubs" of partial sums written in a ToHub phase
  (by rows) and folded in a FromHub phase (by columns).
- MPU: Q = B_M ÷ (2n·B_a) × P intervals resident and handled as in SPU; only the
  (P − Q)² sub-shards between non-resident intervals go through hubs. MPU becomes SPU or
  DPU at the two ends. Table II gives the read and write bytes of each strategy.
§ III-C compares MPU with the TurboGraph/GridGraph strategy of reloading interval pairs:
for Yahoo-web (n = 720 M, m = 6.63 G) MPU moves less data at every budget up to 2n·B_a
(Fig. 6, model only).

**Results, with their conditions.** Hexa-core i7, 8 × 8 GB DDR4, two 128 GB SSDs in RAID 0;
PageRank 10 iterations unless said. Twitter PageRank time saturates at about 10 GB of
memory, "approximately the point when all intervals and sub-shards are loaded"; Yahoo-web
at about 40 GB (§ IV-C, Fig. 9). SPU always beats DPU, by about 2–3× (§ III-B, Fig. 8).
Destination-sorted fine-grained parallelism beats source-sorted coarse-grained (Table IV).
The comparison tables against VENUS, GridGraph, X-Stream, MMAP and PowerGraph (Tables V–VI)
use numbers **quoted from other papers on other machines**.

**Limits.** The authors could not stop the page cache from using free memory, so the
budget runs are not clean ("we will always specify the maximum memory budget possible",
§ IV). TurboGraph ran on Windows with a different memory setup. Fig. 9 values are read off
plots.

**Takeaways for Everygraph.**
- A 2016 system already chose its strategy **and its resident fraction** from the budget:
  SPU's read volume `m·B_e − (B_M − 2n·B_a)` is our `(1 − f)·S` with f the budget left
  after the state (synthesis § 2.3). Independent support for T5's design, from a group
  outside the LOSC/GraphSD lineage.
- MPU is the fully external analogue for #114: keep as many vertex intervals resident as
  the budget allows and send only the rest through partial-sum hubs. Hubs fold partial sums
  in a fixed column order, which can keep sums deterministic.
- Its time curve confirms only "more memory helps until everything fits"; it gives no
  shape between the ends on a clean budget.

**Safe claims and do-not-claim.**
- Safe: NXgraph picks SPU, DPU or a mix by the memory budget and loads extra sub-shards
  into leftover memory; its read model is linear in the leftover budget.
- Do not claim: its speed-ups over VENUS, GridGraph or PowerGraph as measured comparisons;
  they are quoted numbers from other machines.

**Citation leads.** VENUS (ICDE'15); TurboGraph (KDD'13); GridGraph; FPGP/ForeGraph (same
group, FPGA).

**Decision proposed.** evidence for T5 (resident fraction sized by the budget) and for
#114 (MPU as a model of partial residency in fully external runs).
