---
id: yang-2024-grafu
title: "Grafu: Unleashing the Full Potential of Future Value Computation for Out-of-core Synchronous Graph Processing"
authors: Tsun-Yu Yang, Cale England, Yi Li, Bingzhe Li, Ming-Chang Yang
year: 2024
venue: ASPLOS 2024
doi: 10.1145/3620665.3640409
fulltext: https://dl.acm.org/doi/pdf/10.1145/3620665.3640409 (downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/yang-2024-grafu.pdf sha256:98bff54f2858b5ac1a012f5665c0ab303dbe0b3c578e06836d890ed6d80e7d31
code: none found (GitHub search "Grafu graph")
record: S2:1aed767b103863a43ec33ae5cbfeddc99fe1f374
read: full
read_parts: [all 15 pages: §§ 1–5, Algorithms 1–3, Tables 1–4, Figs. 1–10 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [vora-2019-lumos, zhu-2015-gridgraph]
cited_by: [xu-2026-survey, liao-2026-kedagraph]
---
**Problem and contract.** Future-value computation (compute part of iteration t+1 from edges
loaded in iteration t) under BSP semantics, on a GridGraph-style 2-D grid, semi-external.
Processing distance 2: the gain saturates at PD ≥ 3 (Fig. 2).

**How it works.** (1) **Elevator order:** forward over grid columns in odd iterations,
backward in even ones; after the first iteration every loaded edge is also used for the
next iteration, so each later iteration loads about half the edges; the optimum at PD = 2 is
50% (§ 3.1). (2) **Conditional barrier:** a thread waits only before a grid whose source
partition's future values are not ready (§ 3.3). (3) **Greedy colouring** reorders vertices
to shrink diagonal grids, which must be held in memory to future-compute them (§ 3.4).
PageRank's code (Algorithm 3) adds `next_sum[target] += sum[source]` in the order the grids
are processed.

**Results, with their conditions.** Xeon Platinum 8160 limited to 16 threads, one SATA SSD
(550 MB/s), memory = all vertex data + 5% of edges; PR, WPR, LP, DP, BP, 20 iterations; 5
runs. Against GridGraph: I/O −47.4%, time −42.9% on average; LUMOS: I/O −34.4%, time
−24.2%; Grafu over LUMOS: −21.4% I/O, −23.0% time (§ 4.2, Fig. 7). Fully external (2 GB,
RMAT30): Grafu-fully 46.2% faster than GridGraph (§ 4.5).

**Limits.** SATA SSD only, where the runs are I/O-bound. Summation order: future-computed
contributions are added in a different order from a plain BSP pass over the same layout, so
floating-point sums differ from the in-RAM order unless both paths share it (not discussed).
Needs a 2-D grid layout. Seraph (FAST'24, same group) found LUMOS-style future values gave
"barely any improvement" for PageRank beyond Twitter on NVMe in its setting
(`yang-2024-seraph`).

**Takeaways for Everygraph.**
- The elevator order is the alternating scan #46 already has (`Settings::alternate`), used
  there for page-cache reuse, not for future values. Confirmed from the text.
- Future values cut **bytes**, not compute. On our NVMe PageRank, bytes are not the
  bottleneck once reads are direct (P1: 1.08×, f* = 0), so the ceiling of the gain is small;
  and the changed summation order conflicts with D14's bit-identical results across regimes.
  Reject for the semi-external NVMe case; reconsider only for slow drives (f* > 0) with a
  summation order shared by the in-RAM path.

**Safe claims and do-not-claim.**
- Safe: on a SATA SSD with vertex data plus 5% of edges in memory, Grafu cut I/O by 47.4%
  and time by 42.9% against GridGraph on average over five synchronous algorithms.
- Do not claim: a gain on NVMe; that its results are bit-identical to an in-memory BSP run.

**Citation leads.** LUMOS; GraphSD; Seraph; DynamicShards; KedaGraph (relaxed barriers).

**Decision proposed.** reject for now (synthesis § 6 item 8), now on a full read.
