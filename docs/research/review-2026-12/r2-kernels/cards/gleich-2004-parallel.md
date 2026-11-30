---
id: gleich-2004-parallel
title: Fast Parallel PageRank: A Linear System Approach
authors: David Gleich, Leonid Zhukov, Pavel Berkhin
year: 2004
venue: Yahoo! Research technical report YRL-2004-038
record: none found by API (technical report)
fulltext: https://www.cs.purdue.edu/homes/dgleich/publications/gleich2004-parallel.pdf
local: /home/tux/graphlab/papers/r2-kernels/2004-gleich-parallel.pdf sha256:68dab5dea10f48ce9e6c2329b592aedd5e57fbbecd89ab6d91173d01d919cfe0
read: partial
read_parts: [§2–3, Table 3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** Table 3, iterations to absolute residual 1e-7, PETSc on 20–140 processors: db (70 M nodes, 1 B edges) power 62, Jacobi 58, GMRES 29, BiCGSTAB 15 (each ≥ 2 products); av (1.4 B nodes, 6.6 B edges) power 72, BiCGSTAB 26. Wall time is not much better: av 2128 s power vs 1690 s BiCGSTAB. "Convergence of Krylov methods strongly depends on the graph and is non-monotonic."

**Limits.** 7–8 vectors; iterates can go negative; breakdown risk.

**Takeaways for Everygraph.** Krylov methods do not buy enough under a memory budget.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer.
