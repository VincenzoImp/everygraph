---
id: dasari-2014-park
title: ParK: An Efficient Algorithm for k-Core Decomposition on Multicore Processors
authors: Naga Shailaja Dasari, Desh Ranjan, Mohammad Zubair
year: 2014
venue: IEEE BigData 2014, 9–16
doi: 10.1109/BigData.2014.7004366
record: crossref:10.1109/BigData.2014.7004366
fulltext: not accessible
read: secondary
read_parts: [PKT §2; liu-2025-kcore §3.2, Table 2] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Level-synchronous parallel Batagelj–Zaversnik: per level, scan the core array, process with atomic decrements; O(n·c_max + m).

**Results, with their conditions.** Liu Table 2 (192 HT): orkut 1.38 s, TW 857 s, FS 416 s.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not covered at this read depth.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** none (not a frontier).
