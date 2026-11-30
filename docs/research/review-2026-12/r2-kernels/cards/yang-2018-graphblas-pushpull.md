---
id: yang-2018-graphblas-pushpull
title: Implementing Push-Pull Efficiently in GraphBLAS
authors: Carl Yang, Aydın Buluç, John D. Owens
year: 2018
venue: ICPP 2018
doi: 10.1145/3225058.3225122
arxiv: 1804.03327
record: crossref:10.1145/3225058.3225122
local: /home/tux/graphlab/papers/kernels/2018-yang-graphblas-pushpull.pdf sha256:eefb307f4e5df257b1c14b183ab7293b28c6e29b24a521ac049c3fe31c6bfd93
read: full
read_parts: [§1–8, Tables 1–3, Figs. 2–7, Algs. 1–3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [szarnyas-2021-lagraph]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Splits direction-optimizing BFS into direction change, masking, early exit, operand reuse and structure-only.

**Results, with their conditions.** GPU (K40c) vs Ligra on a 4-core CPU. Table 2, kron_g500-logn21 cumulative: 0.874 → 3.932 (masking) → 15.83 (early exit) → 42.44 GTEPS (reuse). road_usa 7155 ms vs Ligra 978 ms.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Early exit in pull is worth about 4×, and in index order it yields the smallest parent; check our pull exits early (scan_until does).

**Safe claims and do-not-claim.** Do not cite its CPU claim: the CPU baseline is a 4-core Ligra run.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
