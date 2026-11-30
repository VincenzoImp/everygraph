---
id: papon-2024-cave
title: "CAVE: Concurrency-Aware Graph Processing on SSDs"
authors: Tarikul Islam Papon, Taishan Chen, Shuo Zhang, Manos Athanassoulis
year: 2024
venue: PACMMOD 2(3), art. 125 (SIGMOD 2024)
doi: 10.1145/3654928
fulltext: authors' copy (earlier review)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/cave-sigmod24.pdf sha256:5493197cc7fd4d3c04564d5ba5454bafc4d695ab7196937dbda03762641f6319
code: https://github.com/BU-DiSC/CAVE (Apache-2.0 per the earlier review; `Serializer.cpp`, `BlockCache.hpp` read there)
record: S2:b481c322e39717537b6ca15e9406a5319ebfe01a
read: full
read_parts: [all 26 pages: §§ 1–8, Algorithms 1–6, Tables 1–2, Figs. 1–14 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zheng-2015-flashgraph, zhu-2015-gridgraph, maass-2017-mosaic, liu-2017-graphene]
cited_by: [chen-2025-acgraph, papon-2024-phdsym]
---
**Problem and contract.** Graph traversals on SSDs that issue as many independent I/Os as the
device's measured concurrency k.

**How it works.** 4 KiB vertex blocks (degree, edge-block address) and 4 KiB edge blocks
(up to 1,024 4-byte ids; small lists bin-packed first-fit, large ones span blocks) (§ 4.1).
`ProcessQueue` gives each frontier vertex to a thread; `ProcessQueueBlock` groups the
frontier by edge block so each block is read once per iteration (§ 4.2). Concurrency comes
from **threads issuing blocking `pread` with `O_DIRECT`**, the thread count set to k (§ 5).
A CLOCK cache pool with one global lock held briefly (1.3% lock wait at 64 concurrent I/Os,
Fig. 6). BFS with CAS on `visited`; WCC by repeated parallel BFS; PageRank by pull over
all vertices.

**Results, with their conditions.** 2 × 20-core Xeon Gold 6230, 384 GB; Optane P4800X
(k_r = 6), PCIe P4510 (k_r = 60), SATA S4610 (k_r = 25); 3 runs. BFS speed-ups at a 3% cache:
7–984× GraphChi, 1.1–22× GridGraph, 0.1–5.2× Mosaic (Fig. 10(A)). Friendster: the blocked
variant is flat in cache size; the non-blocked one gains with cache (Fig. 7(A)). CPU below
5% while the disk is near 100%: I/O-bound (Fig. 10(B)). Time falls with concurrent I/Os
until saturation (16–32 on SATA), then rises from thread overhead (Fig. 9). **PageRank was
run only on YouTube, RoadNet and LiveJournal (≤ 1 GB)** (Fig. 13); dense SD graph: GridGraph
1.6× faster on WCC (Fig. 11(B)).

**Limits.** Speed-ups compare a frontier-selective engine with full-scan engines on default
settings; no PageRank on a graph larger than memory. ACGraph measured CAVE at ≤ 800 MB/s and
"prolonged zero I/O" at each iteration start, from single-threaded task distribution
(`chen-2025-acgraph` § 3.2). 4-byte offsets limit graph size.

**Takeaways for Everygraph.**
- Concurrency from **threads blocking in direct `pread`**, more threads than cores
  (60 on 40 cores for the P4510): the same mechanism as P2 and as Pearce'10. Where: P2, #46.
- A per-device k from a probe (#263's probe measured 64–256 readers here); k differs by
  device by 10×, so it must be measured (also `papon-2024-phdsym`: 60 or 80 for the same
  model in two texts).
- Reading each block once per iteration makes cache size irrelevant for that kernel, as our
  scans do (§ 2.3, f* = 0 when I/O hides).

**Safe claims and do-not-claim.**
- Safe: CAVE sets I/O concurrency to a measured per-device optimum; its BFS was I/O-bound
  with CPU below 5%.
- Do not claim: CAVE's PageRank or WCC numbers for large graphs (none on PageRank above
  1 GB); its speed-ups as technique-only gains.

**Citation leads.** ACE and the PIO model (`papon-2024-phdsym`); ACGraph; Blaze; Haas and
Leis (modern NVMe).

**Decision proposed.** adopted in #178 (queue depth from a probe); evidence for P2.
