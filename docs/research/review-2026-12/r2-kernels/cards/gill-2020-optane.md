---
id: gill-2020-optane
title: Single Machine Graph Analytics on Massive Datasets Using Intel Optane DC Persistent Memory
authors: Gurbinder Gill, Roshan Dathathri, Loc Hoang, Ramesh Peri, Keshav Pingali
year: 2020
venue: PVLDB 13(8)
doi: PVLDB 13(8) DOI not verified (an earlier guess resolved to another work)
arxiv: 1904.07162
record: arxiv:1904.07162
local: /home/tux/graphlab/papers/kernels/2020-gill-optane-galois.pdf sha256:d79b72798bdb3ded5230729ff24f5e4ebc7320d22cbc1a543299e831c28c3e5f
read: partial
read_parts: [§1, §3 setup, Table 3, §4, §5 with Figs. 7–8 text, §6.1, §6.2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [nguyen-2013-galois, beamer-2015-gap, dhulipala-2018-gbbs, zhang-2018-graphit]
cited_by: []
---
**Problem and contract.** Galois and other frameworks on Optane DC (memory mode and app-direct) for graphs up to 128.7 B edges.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 2 × Cascade Lake (48 cores / 96 threads), 384 GB DDR4 + 6 TB Optane. Graphs (Table 3): kron30, clueweb12, uk14 (diameter 2,498), wdc12 (3.56 B nodes, 128.7 B edges, diameter 5,274). **The framework comparison (Fig. 9: Galois 3.8× over GraphIt, 1.9× over GAP, 1.6× over GBBS on average) is on Optane memory mode at 96 threads; there is no DRAM-only framework comparison.** Fig. 10: Optane costs +7.3% over DRAM on average (up to +65%). Reasons given: asynchronous sparse worklists for SSSP and CC, label propagation with shortcutting for CC, push-only sparse BFS on high-diameter crawls, explicit 2 MB pages (TLB misses −1.9× to −11.2×), NUMA policy, allocating only the edge directions needed.

**Limits.** Optane-specific, mostly web crawls, best algorithm per input for Galois, 2020 baselines.

**Takeaways for Everygraph.** Never quote the 1.6–1.9× as a DRAM result (the earlier review's sota-kernels § 2 sentence needs this qualifier). Transferable to us: 2 MB pages for CSR and state arrays (A/B: THP always vs madvise, orkut and twitter BFS/PageRank at 16 threads); not materializing in-edges for push-only kernels.

**Safe claims and do-not-claim.** Safe: "On Optane memory mode at 96 threads Galois was on average 1.6× faster than GBBS and 1.9× faster than GAP (Fig. 9)." Do not drop "Optane" from that sentence.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** experiment: a huge-page A/B in the performance pass; no algorithm change.
