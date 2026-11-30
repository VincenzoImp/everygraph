---
id: rihani-2015-multiqueues
title: MultiQueues: Simple Relaxed Concurrent Priority Queues
authors: Hamza Rihani, Peter Sanders, Roman Dementiev
year: 2015
venue: SPAA 2015 (brief announcement); arXiv full
doi: 10.1145/2755573.2755616
arxiv: 1411.1209
record: crossref:10.1145/2755573.2755616
local: /home/tux/graphlab/papers/r2-kernels/2015-rihani-multiqueues.pdf sha256:955a7bbebe03b2b7d2f5756b3c457a0e579f0353b095b973ac2be07e7921dfa1
read: full
read_parts: [§1–7, App. A–B, Table 1, Figs. 1–9] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [williams-2021-engineering-multiqueues, postnikova-2022-smq, zhang-2024-mbq, dantonio-2025-adamw]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** c·p locked 8-ary heaps; insert into a random queue; deleteMin compares two random queues; expected rank error about c·p/2.

**Results, with their conditions.** 2 × 14-core Haswell, 56 HT: up to 1.9× (c = 2) and 2.5× (c = 4) SprayList's throughput. No SSSP experiment.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Background for an asynchronous SSSP option; not deterministic in work.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
