---
id: dong-2023-semisort
title: High-Performance and Flexible Parallel Algorithms for Semisort and Related Problems
authors: Xiaojun Dong, Yunshu Wu, Zhongqi Wang, Laxman Dhulipala, Yan Gu, Yihan Sun
year: 2023
venue: SPAA 2023
doi: 10.1145/3558481.3591071
arxiv: 2304.10078
record: openalex:W4366766697
fulltext: https://arxiv.org/pdf/2304.10078v1
local: /home/tux/graphlab/papers/r2-kernels/2023-dong-semisort.pdf sha256:8ac17c5f22d76ff0a233d9fa942a2ab326fd176aa2e86210b87dca8b7d723e2f
read: partial
read_parts: [§1–3, §3.5, §5 setup, collect-reduce and applications, Tables 4–5; proofs skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2020-parlaylib, dhulipala-2018-gbbs]
cited_by: []
---
**Problem and contract.** Semisort, histogram and collect-reduce for any key type.

**How it works.** Sample heavy keys; blocked distribution into fixed subarrays with a count matrix and a column-major prefix sum; light buckets recurse; collect-reduce combines heavy keys in place. Stable and race-free.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads: 10^9 64-bit records, 3.4× over GSSB and ≥ 1.35× over the best other method (Fig. 1); graph transpose on 4 graphs up to 2.04 B edges, fastest on 3 (Table 4).

**Limits.** Synthetic inputs dominate; O(n) extra space; the subarray size as a function of P is not stated.

**Takeaways for Everygraph.** The deterministic group-by of primitives.md § 2 item 4 (CDLP label counting, k-core histogram, transpose at ingest), if the blocking is fixed by n. Test: twitter transpose in our ingest vs a counting-sort transpose at 16 threads.

**Safe claims and do-not-claim.** Do not claim bit-stability for float collect-reduce across thread counts.

**Citation leads.** Parallel integer sort (PPoPP'24, 10.1145/3627535.3638483).

**Decision proposed.** monitor; experiment when CDLP is built.
