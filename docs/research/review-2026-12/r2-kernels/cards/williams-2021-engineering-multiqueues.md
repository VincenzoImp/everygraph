---
id: williams-2021-engineering-multiqueues
title: Engineering MultiQueues: Fast Relaxed Concurrent Priority Queues (ESA'21); The MultiQueue: A Simple and Fast Relaxed Concurrent Priority Queue (TOPC 2025)
authors: Marvin Williams, Peter Sanders, Roman Dementiev
year: 2021 / 2025
venue: ESA 2021 (LIPIcs 204:81); ACM TOPC 12(4)
doi: 10.4230/LIPIcs.ESA.2021.81; 10.1145/3771738
arxiv: 2107.01350
record: arxiv:2107.01350
local: /home/tux/graphlab/papers/r2-kernels/2021-williams-engineering-multiqueues.pdf sha256:b6c2f2ce40cbc999c39b237d33488f9e6f0fb73a4b2115ea5e345fa4d98710f3; /home/tux/graphlab/papers/r2-kernels/2025-williams-multiqueue-topc.pdf sha256:511f116827439c550ae098f693f836d63b4dda12c3928278e4a53b52b7aa4690
read: partial
read_parts: [ESA §1, §4–6, Table 1, Figs. 5–11; TOPC abstract, §8.5.2, Table 2, Figs. 15–16] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [rihani-2015-multiqueues]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Buffers (b = 16), stickiness, NUMA layout, delay metric, termination detection.

**Results, with their conditions.** ESA, EPYC 7702P: fastest relaxed PQs on USA roads, none scales well beyond 16 threads (Fig. 10). TOPC, 128 threads: fastest relaxed-PQ Dijkstra on every graph, up to 50× over sequential Dijkstra (Fig. 15). No Δ-stepping, GAP or ρ baseline.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** A candidate only if our road SSSP falls behind with natural weights.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer.
