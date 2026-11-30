---
id: postnikova-2022-smq
title: Multi-Queues Can Be State-of-the-Art Priority Schedulers
authors: Anastasiia Postnikova, Nikita Koval, Giorgi Nadiradze, Dan Alistarh
year: 2022
venue: PPoPP 2022
doi: 10.1145/3503221.3508432
arxiv: 2109.00657
record: crossref:10.1145/3503221.3508432
local: /home/tux/graphlab/papers/r2-kernels/2022-postnikova-multiqueues-schedulers.pdf sha256:137b1c54d0ae7ca841dbb4b8f8e2b7420351ef74a2b46e415828cdd7d6a3fa3f
read: partial
read_parts: [§1–2, §5–6, App. B Tables 2–4; proofs skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [rihani-2015-multiqueues, nguyen-2013-galois]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Stealing MultiQueue: one local heap per thread, steal with probability psteal from a random queue's buffer; batching.

**Results, with their conditions.** 2 × EPYC 7702 and 4 × Xeon 5218, Galois SSSP and BFS: top throughput in 10 of 12 benchmarks, up to 1.84× over OBIM/PMOD, mostly less wasted work.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Relevant only to an asynchronous SSSP.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
