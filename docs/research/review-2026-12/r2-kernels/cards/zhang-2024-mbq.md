---
id: zhang-2024-mbq
title: Multi Bucket Queues: Efficient Concurrent Priority Scheduling
authors: Guozheng Zhang, Gilead Posluns, Mark C. Jeffrey
year: 2024
venue: SPAA 2024
doi: 10.1145/3626183.3659962
record: crossref:10.1145/3626183.3659962
fulltext: https://www.eecg.utoronto.ca/~mcj/papers/2024.mbq.spaa.pdf
local: /home/tux/graphlab/papers/r2-kernels/2024-zhang-mbq.pdf sha256:b96d9dc34b9186256139b729d6cd4bb2fa105a82c4f8be816383e3e59c50a86e
read: full
read_parts: [§1–4.3, Tables 1–5, Figs. 1–6] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [rihani-2015-multiqueues, postnikova-2022-smq, zhang-2020-ordered-graphit, nguyen-2013-galois]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** A MultiQueue of multi-level bucket queues (64 buckets + overflow), Δ coarsening, batching, prefetching.

**Results, with their conditions.** 2 × 24-core Xeon 8260, 48 threads, weights [1, 255], Table 5: LJ MBQ 0.106 s, OBIM 0.101; Twitter 1.24 / 1.69; USA 0.482 vs OBIM 0.335. Table 2: Julienne Δ-stepping on USA has all buckets below 4096 tasks (about 352 per bucket).

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Explains the barrier cost of road SSSP (tiny buckets) and why fusion or asynchrony matters.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
