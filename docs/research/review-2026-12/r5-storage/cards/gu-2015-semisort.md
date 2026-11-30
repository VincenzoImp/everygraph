---
id: gu-2015-semisort
title: A Top-Down Parallel Semisort
authors: Yan Gu, Julian Shun, Yihan Sun, Guy E. Blelloch
year: 2015
venue: SPAA 2015 (27th ACM Symposium on Parallelism in Algorithms and Architectures), pp. 24–34
doi: 10.1145/2755573.2755597
record: crossref:10.1145/2755573.2755597
fulltext: https://www.cs.cmu.edu/~jshun/semisort.pdf (author copy)
local: /home/tux/graphlab/papers/ingest-query/2015-gu-semisort.pdf sha256:abb2b1a43162b72ff545364474c7f3561503e16b272a202246c8dabdba5ea10e
read: partial
read_parts: [abstract, §1, Algorithm 1 outline, §5 setup lines]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [dong-2023-semisort, dong-2024-dovetailsort]
---
**Problem and contract.** Parallel semisort of hashed keys in O(n) expected work and space,
O(log n) depth (abstract, §3). Sampling separates heavy and light keys; records go to random
slots of over-allocated buckets by compare-and-swap with linear probing, then light buckets
are sorted locally and packed.

**How it works.** Top-down use of the Rajasekaran–Reif integer sort on hashed keys (abstract).

**Results, with their conditions.** 40-core 4× E7-8870 with hyper-threading, 10^7–10^9
records: 1.7–1.9× faster than a similarly tuned radix sort, up to 38× self-speedup
(abstract, §5).

**Limits.** Not stable and not deterministic (parallel hash table, random scatter), extra
space from load factor < 1, O(n) random writes, input must be pre-hashed collision-free
keys (Dong et al. 2023, §1, §2.3, §4.1). Superseded by dong-2023-semisort.

**Takeaways for Everygraph.** None beyond dong-2023-semisort. Its random CAS scatter breaks
D14 (bytes independent of thread count).

**Safe claims and do-not-claim.** Safe: "first practical parallel semisort, linear work".
Do not claim it is deterministic or faster than current sorts.

**Citation leads.** Rajasekaran & Reif 1989 (parallel integer sort); Valiant (semisort origin).

**Decision proposed.** reject (superseded; nondeterministic).
