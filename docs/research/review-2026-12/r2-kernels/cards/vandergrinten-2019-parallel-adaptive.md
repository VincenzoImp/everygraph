---
id: vandergrinten-2019-parallel-adaptive
title: Parallel Adaptive Sampling with Almost No Synchronization
authors: Alexander van der Grinten, Eugenio Angriman, Henning Meyerhenke
year: 2019
venue: Euro-Par 2019
doi: 10.1007/978-3-030-29400-7_31
arxiv: 1903.09422
record: crossref:10.1007/978-3-030-29400-7_31
local: /home/tux/graphlab/papers/r2-kernels/2019-vandergrinten-parallel-adaptive.pdf sha256:a60d491d480177b80d859d0597201a06cf0e730cfdd90ec02f33859cb968ca31
code: NetworKit KadabraBetweenness (icebug @ 3299989)
read: full
read_parts: [§1–6, App. A–F, Tables 1–3, Figs. 2–5] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [borassi-2016-kadabra, brandes-2001-betweenness]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Epochs and per-thread state frames for a consistent stop test; epoch-stamped visited marks.

**Results, with their conditions.** 2 × Gold 6154 (36 cores), ε = 0.01: 15.9–18.1× at 32 cores; 65× over the original KADABRA code; orkut-links adaptive phase about 10 s at 16 cores (App. F Table 3).

**Limits.** Its "deterministic" mode depends on the thread count (seed index, check points); Θ(T·n) memory.

**Takeaways for Everygraph.** Adopt the epoch idea with batches keyed by sample index (fixed batch size), never by thread. NetworKit is the timing reference, not an oracle.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt, modified.
