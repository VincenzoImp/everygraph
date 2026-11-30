---
id: nguyen-2013-galois
title: A Lightweight Infrastructure for Graph Analytics
authors: Donald Nguyen, Andrew Lenharth, Keshav Pingali
year: 2013
venue: SOSP 2013
doi: 10.1145/2517349.2522739
record: crossref:10.1145/2517349.2522739
local: /home/tux/graphlab/papers/kernels/2013-nguyen-galois-sosp.pdf sha256:5a7410e7056807b9b589ea07addb4c2691c2b61998067698b05291e51583708f
read: partial
read_parts: [§2, §4.1–4.2, §5.1–5.4, Figs. 4–6, 9–10; §3, §4.3, §5.5 skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [meyer-1998-delta-stepping]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** OBIM soft-priority scheduler: one bag per priority floor(d/Δ), per-core chunks of 8–64 tasks, a global map as a log with lazy caches, back-scan prevention; about 140 instructions per SSSP task.

**Results, with their conditions.** 4 × 10-core E7-4860, 40 threads (Fig. 10): SSSP rmat24 1.9 s, twitter50 8.6 s, road 0.6 s; Ligra 2.3 / 17.8 / 219.4 s. Without back-scan prevention speed-up ≤ 2.5, with it about 12.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Historical context: the asynchronous Δ baseline later work measures against; nondeterministic in work, not in distances.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
