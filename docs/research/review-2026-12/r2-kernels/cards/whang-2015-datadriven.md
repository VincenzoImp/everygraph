---
id: whang-2015-datadriven
title: Scalable Data-driven PageRank: Algorithms, System Issues, and Lessons Learned
authors: Joyce Jiyoung Whang, Andrew Lenharth, Inderjit S. Dhillon, Keshav Pingali
year: 2015
venue: Euro-Par 2015
doi: 10.1007/978-3-662-48096-0_34
record: crossref:10.1007/978-3-662-48096-0_34
fulltext: author PDF via the Wayback Machine
local: /home/tux/graphlab/papers/r2-kernels/2015-whang-datadriven.pdf sha256:07b172bfd2abed971f5bf4d592f236d7fb0d423e46c6235d5dc1b65891c09f5c
read: partial
read_parts: [method, Tables 4–5] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Residual push with a worklist (Galois); a vertex is processed when its residual exceeds ε.

**Results, with their conditions.** α = 0.85, ε = 0.01 on the per-vertex residual, 4 × Xeon E7-4860 (40 cores). Table 4, tasks (millions) at 1 thread, power iteration → data-driven push: friendster 3104 → 476; twitter 4297 → 393. Table 5, pld at 40 threads: 132 s → 17 s.

**Limits.** Approximate (residual left behind, ∞-norm bound, loose ε); task counts vary with threads; random writes.

**Takeaways for Everygraph.** Not compatible with the exact contract; a candidate for a labelled approximate mode only.

**Safe claims and do-not-claim.** Do not compare its times with fixed-iteration PageRank.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject for the exact contract; monitor for an approximate mode.
