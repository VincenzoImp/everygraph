---
id: jun-2018-grafboost
title: "GraFBoost: Using accelerated flash storage for external graph analytics"
authors: Sang-Woo Jun, Andy Wright, Sizhuo Zhang, Shuotao Xu, Arvind
year: 2018
venue: ISCA 2018, pp. 411–424
doi: 10.1109/ISCA.2018.00042
record: crossref:10.1109/ISCA.2018.00042
fulltext: https://ics.uci.edu/~swjun/papers/isca2018-camera.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2018-jun-grafboost.pdf sha256:d0c192f9f7c0522fe6b52f852febd35c8bcba4cf46654459f6e04d301343ea67
code: none found
read: full
read_parts: [§I–III, §IV (sort-reduce for vertex programs, Alg. 2–3), §V-A–C (Table I, Figs. 12–14, Table II), §VI conclusion; hardware details §IV-E skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: [chen-2002-iopagerank]
cited_by: []
---
**Problem and contract.** Vertex programs (PageRank, BFS, betweenness) when even the
vertex data does not fit in RAM. Memory use is constant, independent of the graph. Two
forms: an FPGA accelerator in front of flash (GraFBoost) and the same method in
software (GraFSoft).

**How it works.** *Sort-reduce* (§III): every edge emits an update (destination key,
value) into a log; the log is sorted by key in RAM-sized runs and reduced with the
program's associative function while it is sorted and while runs are merged. Reduction
interleaved with sorting shrinks the data before it reaches flash. The result is a
sorted (key, value) stream that is merged with the dense vertex file in one sequential
pass (Alg. 2–3). Active vertices for the next superstep come out of the same merge. It is
the Sort-Merge scheme of Chen et al. 2002 with reduction applied at every merge level.

**Results, with their conditions.**
- Software runs: 32-core 2-socket Xeon E5-2690, 128 GB DRAM, 5 PCIe SSDs with 6 GB/s
  sequential read in total (§V-C). Hardware: FPGA board with 1 GB DRAM and 1 TB flash.
- Graphs (Table I, GraFBoost's compressed binary size): twitter 41 M/1.47 B; kron28;
  kron30 1 B/17 B; kron32 4 B/32 B (128 GB); WDC 3 B/128 B (502 GB).
- Kron32 at 128 GB: FlashGraph (semi-external) does not finish because the vertex data
  does not fit; X-Stream finishes but is slower than GraFBoost (Fig. 12a).
- WDC at 128 GB: FlashGraph is often faster than GraFBoost (Fig. 12b). When vertex data
  fits, FlashGraph is 2–4× faster than GraFSoft (§I-B).
- Fig. 13b: as memory falls below the vertex data size (32 GB = 2^32 × 8 B), FlashGraph
  degrades sharply and thrashes; GraFSoft (≤ 16 GB) and GraFBoost stay flat.
- Fig. 14 / §V-C5: on twitter and WDC, reduction removed over 80% and 90% of the update
  list **before the first write to flash**; total flash writes fell by over 90%.
- Table II (PageRank on WDC): GraFSoft uses 8 GB and 1800% CPU, 0.5–4 GB/s flash.

**Limits.** Figures give normalized speeds, not absolute times, for the key comparisons.
The hardware form is a research FPGA. No code found. Kronecker graphs have no locality;
real graphs gain more from early reduction. No thread-scaling or determinism discussion.

**Takeaways for Everygraph.**
1. *The spill cost in the m9-07 design note is an upper bound that real graphs do not
   reach.* Reduction before writing removed > 90% of updates on WDC (Fig. 14). The note's
   "8 B per entry per iteration, about 29 GB on Friendster" assumes no combining. Where:
   m9-07 design note. Test: the pair count of chen-2002-iopagerank's takeaway 1.
2. *Graceful degradation.* The sort-reduce form has the flattest time-versus-memory curve
   of the systems measured (Fig. 13b), and the semi-external form is the fastest while
   the vertex data fits. This supports a planner that keeps the semi-external regime as
   the default and switches to a reducing spill only below the state size.
3. *Determinism.* Sort-reduce with a merge tree reduces in an order that depends on run
   boundaries, that is on the budget. Under D14 it needs either exact or binned
   reproducible accumulation, or lane-carrying records as in chen-2002-iopagerank.

**Safe claims and do-not-claim.** Safe: "sort-reduce kept the time of PageRank on the WDC
graph nearly flat as memory fell below the vertex data, where a semi-external system
thrashed (Jun et al. 2018, Fig. 13b)". Do not claim absolute speedups on NVMe or that a
software sort-reduce beats a semi-external engine when the state fits (it lost by 2–4×).

**Citation leads.** BlueDBM; FlashGraph; X-Stream; GraphChi (r1-ooc cards); later
sort-reduce or log-structured update works (PartitionedVC 2019, MultiLogVC).

**Decision proposed.** experiment (only as part of a fully external design; measure the
combining ratio first).
