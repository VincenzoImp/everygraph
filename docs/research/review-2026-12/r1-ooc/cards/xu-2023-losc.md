---
id: xu-2023-losc
title: "LOSC: A locality-optimized subgraph construction scheme for out-of-core graph processing"
authors: Xianghao Xu, Fang Wang, Hong Jiang, Yongli Cheng, Yu Hua, Dan Feng, Yongxuan Zhang
year: 2023
venue: Journal of Parallel and Distributed Computing 172, 51–68
doi: 10.1016/j.jpdc.2022.10.005
fulltext: authors' version (earlier review, helper)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/losc-jpdc22.pdf sha256:290cc00b018a81f28af6a1653fabfcd84723d26ab93842018406ae8cb7c82144
code: none found
record: S2:0d4b47651e28110facb1aa56147e5f58d787ca80
read: partial
read_parts: [abstract, § 3.5 I/O cost analysis, the bitmap and "I/O-based benefit evaluation model" passage; the earlier review read method and evaluation (helper)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph, zhu-2015-gridgraph]
cited_by: [xu-2026-survey]
---
**Problem and contract.** Out-of-core vertex-centric processing with a compact edge format
and selective loading of active edges.

**How it works.** Two bitmaps (vertex state, interval) to skip intervals with no active
vertex. Each iteration compares two predicted I/O costs: a sequential load of all edges
(C_LOSC, total bytes over the sequential bandwidth) and a random load of the active
vertices' out-edges through an out-index (bytes over the random read bandwidth, plus the
vertex records over the sequential read and write bandwidths). It loads only the active
edges when the second is smaller. The four bandwidths are measured once with fio.

**Results, with their conditions.** Up to 9.4× and 5.1× faster than GraphChi and GridGraph,
up to 6.9× faster than FlashGraph (abstract); their machine, HDD-era settings per the
earlier review. Not re-checked.

**Limits.** I/O-only model: no compute term, so it cannot tell when I/O hides behind
compute. Bandwidths measured outside the system.

**Takeaways for Everygraph.**
- The shape of a per-iteration choice between "read all" and "read active" from measured
  device rates. `CompressedStream` uses a fixed rule (at most half of a block passes);
  a device probe and this comparison would replace it (earlier review P4). Where: #45,
  #46. Test: A/B of the rule against the model on PR #254's filtered scans.
- Add the missing compute term (synthesis § 2.3) before adopting it.

**Safe claims and do-not-claim.**
- Safe: LOSC chooses per iteration between sequential loading of all edges and random
  loading of active edges by comparing predicted I/O costs from measured bandwidths.
- Do not claim: that the model predicts time on NVMe; its speed-ups against modern systems.

**Citation leads.** GraphSD and HUS-Graph (same group); G-Store; NXGraph; GraphZ.

**Decision proposed.** experiment (with a compute term), inside P4 of the earlier review.
