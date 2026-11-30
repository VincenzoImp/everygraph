---
id: liu-2024-kcore-batched
title: Parallel k-Core Decomposition with Batched Updates and Asynchronous Reads
authors: Quanquan C. Liu, Julian Shun, Igor Zablotchi
year: 2024
venue: PPoPP 2024
doi: 10.1145/3627535.3638508
arxiv: 2401.08015
record: s2:78d0e031294c5905e925b1831fa86f3eb1f773a4
local: /home/tux/graphlab/papers/kernels/2024-liu-kcore-batched.pdf sha256:1cdc9ab9f798fd1f973112dc825671097439dfed7c2211cf2c0506f28cf34449
read: partial
read_parts: [abstract, introduction, setup, result summaries] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** (2+ε)-approximate dynamic k-core with linearizable concurrent reads.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** 30 cores: read latency up to 4.05×10^5 lower than synchronous batch-dynamic; at most 3.21× slower than unsynchronized reads.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not exact, not static.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject (scope); hand to r9-dynamic.
