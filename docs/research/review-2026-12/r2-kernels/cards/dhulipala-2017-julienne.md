---
id: dhulipala-2017-julienne
title: Julienne: A Framework for Parallel Graph Algorithms using Work-efficient Bucketing
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2017
venue: SPAA 2017
doi: 10.1145/3087556.3087580
record: openalex:W2739409954
local: /home/tux/graphlab/papers/kernels/2017-dhulipala-julienne.pdf sha256:f2eeba7dda4fc8e44dd549c8b08de3d607784f956bfc4432d134557fdbfcd64e
code: ligra @ 8763202, ligra/bucket.h and apps/bucketing/ (MIT)
read: full
read_parts: [all] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Lazy buckets (makeBuckets, nextBucket, getBucket, updateBuckets): 128 open buckets plus an overflow bucket; updateBuckets by per-block histograms; edgeMapReduce.

**Results, with their conditions.** 4 × 18-core, 144 threads: orkut k-core 1.30 s; Δ-stepping 0.167 s vs GAP 0.294 s.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our `Buckets::decreased` is getBucket. Open question for the budget: the stale copies held in open NodeLists; test by counting moves and held copies on orkut and twitter-sym k-core. The window plus overflow is the known answer for f64 SSSP bucket indices. The paper says blocks of 2048, the code 4096.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject as a replacement; monitor; experiment: the stale-copy count.
