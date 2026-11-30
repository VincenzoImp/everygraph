---
id: yang-2026-oasis
title: Enabling Cost-effective and Efficient All-Distance Sketching in Out-of-core Approximate Graph System
authors: Tsun-Yu Yang, Yizou Chen, Yi Li, Bingzhe Li, Ming-Chang Yang
year: 2026
venue: ACM Transactions on Storage 22(4), art. 39, 30 pages (journal version of Oasis, FAST'25)
doi: 10.1145/3813113
record: crossref:10.1145/3813113
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r1-ooc/2026-yang-oasis.pdf sha256:d7ee9056dc36f02051f8a74e43342962e4145b12955b53f45fb43e519dc4ed52
code: none found
read: full
read_parts: [§1–6, Algs. 1–11, Tables 1–3, Figs. 8–20 text]
retrieved: 2026-12-01
area: r1-ooc
cites: [yang-2024-seraph, zhu-2015-gridgraph, liu-2017-graphene]
cited_by: []
---
**Problem and contract.** All-distance sketches (ADS, k smallest ranks per distance; HIP
estimators) for neighbourhood function, distance, closeness, closeness similarity, effective
diameter, reverse rank and influence, built and queried with the sketches on SSD. Results are
approximate, with the usual ADS error bounds; ranks are random.

**How it works.** Construction (Alg. 3): the pruned Dijkstra/BFS of Cohen's "advanced" scheme
from all vertices at once, synchronous rounds over P × P partitions of the sketches (one
destination partition in RAM, active source entries streamed). Three designs: an edge layout
split by destination ranges so no locks are needed; **active data separation** (new entries
of a round go to a separate file, so a round reads only what changed: I/O O(2·V k log V)
instead of O(V k log V · P · I)); selective loading of destination sketches near the end.
Estimation (Alg. 4): queries sorted by vertex id and batched into an 8 MB buffer per thread;
pair queries grouped by partition pair.

**Results, with their conditions.** Xeon Platinum 8160, two NVMe (6 GB/s), 16 threads, 16
partitions by default. Graphs: soc-LiveJournal, Pokec, hollywood-2009, Twitter (Table 3).
- Sketch size and build, soc-LJ (527 MB graph) (Table 1): k = 32 sketches hold 14.1 GB
  (Basic scheme's memory ≈ sketch size), 27× the graph; the advanced in-RAM build needs
  33.1 GB at k = 32 and 63.4 GB at k = 64 (63–120× the graph). Advanced on Twitter, k = 32:
  3.4 days; single-threaded, k = 16: 23.9 h.
- Oasis build against in-RAM advanced: 13.8× less memory, 1.79× slower on average (§4.2.1).
  Partition sweep, soc-LJ, k = 32 (Fig. 20): P = 4 uses 8,638 MB and 676 s; P = 64 uses 668 MB
  and 1,236 s.
- Design effects (Fig. 9): active data separation 3.3–4.2× faster; lock-free layout
  1.76–2.97×; selective loading 9.5–12.8%.
- Estimation (Table 2, Twitter, k = 32, closeness of 15,000 vertices, **build excluded**):
  Graphene 9.2 h, Ligra+ 3.6 h, in-RAM ADS 0.014 s (147 GB), Oasis 0.024 s (1.4 GB), accuracy
  95.4%. soc-LJ end to end, build included: 754.6 s against 4.9 h exact for 10% of vertices
  (§4.3.1). Oasis is 3.5× slower than in-RAM ADS at 42× less memory.

**Limits.** Speed-ups against exact kernels leave out the build (days on Twitter). Accuracy
only on soc-LJ (Fig. 17). No seed or determinism discussion; the parallel build applies
updates within a round, but the final ADS set is fixed by ranks and distances (inference, if
ties are broken by rank).

**Takeaways for Everygraph.** For m3-09 (after 0.1), not for 0.1. (1) The size figure m3-09
uses for ADS against HyperBall now has its primary source: ADS at k = 32 is 27× the soc-LJ
graph (Table 1), so the "≈ 110 GB for Friendster" in m3-09 stays an extrapolation and should
say so. (2) The partition sweep prices m3-09's "HyperBall over budget" plan: on soc-LJ a 13×
smaller memory cost 1.8× the time (Fig. 20). (3) Active data separation is the out-of-core
form of HyperBall's "modified counters" rule: a round reads only counters that changed;
worth stating in m3-09's over-budget criterion. HyperBall stays the default.

**Safe claims and do-not-claim.** Safe: on soc-LiveJournal, ADS with k = 32 took 14.1 GB,
27× the graph (Table 1); Oasis built them in 676 s with 8.6 GB or in 1,236 s with 668 MB
(Fig. 20). Do not claim: that ADS answers are "orders of magnitude faster" without saying the
build is excluded.

**Citation leads.** Cohen, ADS and HIP (2015); Akiba–Yano, compact neighbourhood sketches
(KDD'16); DistanceSCAN.

**Decision proposed.** reject ADS as a kernel (HyperBall stays); adopt two notes for m3-09
(size source, active-only rounds).
