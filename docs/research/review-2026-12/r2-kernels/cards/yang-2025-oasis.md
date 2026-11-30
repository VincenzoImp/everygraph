---
id: yang-2025-oasis
title: Oasis: An Out-of-core Approximate Graph System via All-Distances Sketches
authors: Tsun-Yu Yang, Yi Li, Yizou Chen, Bingzhe Li, Ming-Chang Yang
year: 2025
venue: USENIX FAST 2025
record: none (USENIX FAST has no DOI; the TOS 2026 extension, not read, is listed in missing.md)
fulltext: https://www.usenix.org/conference/fast25/presentation/yang
local: /home/tux/graphlab/papers/approx-rust/2025-yang-oasis.pdf sha256:f7d13ded15664a335440609406962aaced0fcfd8cd650dcd8165501f3e8382ae
code: https://github.com/tsunyuyang/Oasis @ 253df1f3401fcacf137120d1e2725f752087b8bf (no licence file)
read: full
read_parts: [§1–6, Algs. 1–3, Tables 1–3, Figs. 6–12 text] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [cohen-2014-ads-hip]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Scan-and-merge ADS construction over a P×P grid: destination partition in RAM, source active entries and edge blocks streamed; disjoint destination ranges per block; active entries kept in a separate file (the largest win, 3.3–4.2×).

**Results, with their conditions.** Xeon Platinum 8160, 16 threads, 2 NVMe. soc-LJ in-memory ADS 17.5 GB (k = 16) to 63.4 GB (k = 64); Twitter k = 32 estimation 147 GB in memory vs 1.4 GB Oasis; 13.8× less memory at 1.79× the time. soc-LJ k = 32: P = 4 8.6 GB 676 s; P = 64 668 MB 1236 s.

**Limits.** ADS still 30–60× the graph on disk; largest graph Twitter; no licence.

**Takeaways for Everygraph.** Destination-block partitioning of HyperBall counters over budget transfers directly (max-union is order-free); its active-data separation maps to HyperBall's systolic changed set (inference). Ideas only.

**Safe claims and do-not-claim.** Do not claim it handles Friendster-scale graphs.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the partitioning idea for HyperBall over budget; reject full ADS.
