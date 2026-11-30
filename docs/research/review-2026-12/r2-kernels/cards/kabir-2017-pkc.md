---
id: kabir-2017-pkc
title: Parallel k-Core Decomposition on Multicore Platforms
authors: Humayun Kabir, Kamesh Madduri
year: 2017
venue: IPDPSW (ParSocial) 2017, 1482–1491
doi: 10.1109/IPDPSW.2017.151
record: crossref:10.1109/IPDPSW.2017.151
fulltext: not accessible (see missing.md)
read: secondary
read_parts: [abstract; SC17 poster figure labels; PKT arXiv 1707.02000 §2–4; liu-2025-kcore §3.2, §6, Table 2; jiang-2026-toggletree Table 4] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Online asynchronous peeling with atomic decrements and thread-local buffers (no subrounds within a level); a switch to a smaller induced graph for high levels; O(m + k_max·n) work.

**Results, with their conditions.** Abstract: 2.81× geomean over the authors' ParK, 17 graphs, 32 cores. Liu Table 2 (192 HT): orkut 0.810 s, TW 75.6, FS 33.1. Toggle Tree Table 4 (same machine type): orkut 0.504, TW 11.4. The two disagree (build or compiler; not stated). Our official orkut row: PKC 0.455 vs ours 0.572 (R).

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not a frontier; its idea is in Liu's local queues. Cite its numbers only with their source.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** none (historical baseline).
