---
id: shun-2014-phasehash
title: Phase-Concurrent Hash Tables for Determinism
authors: Julian Shun, Guy E. Blelloch
year: 2014
venue: SPAA 2014
doi: 10.1145/2612669.2612687
record: crossref:10.1145/2612669.2612687
local: /home/tux/graphlab/papers/kernels/2014-shun-phase-concurrent-hash.pdf sha256:0465bcb58dd4ea6a23f0356c628ff58de849b545905e990077e53f3eca0a2b6c
read: partial
read_parts: [abstract, introduction, related work] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2012-internaldet]
cited_by: [wang-2023-scc]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** History-independent linear probing with separate insert, delete and find phases.

**Results, with their conditions.** 40 cores: 1.3–4.1× faster than hopscotch and chained tables; deterministic only slightly slower.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Used by BGSS for reachability pairs; a deterministic state gives a deterministic iteration order.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
