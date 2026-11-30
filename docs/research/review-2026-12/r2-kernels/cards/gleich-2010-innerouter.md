---
id: gleich-2010-innerouter
title: An Inner-Outer Iteration for Computing PageRank
authors: David F. Gleich, Andrew P. Gray, Chen Greif, Tracy Lau
year: 2010
venue: SIAM J. Scientific Computing 32(1)
doi: 10.1137/080727397
record: crossref:10.1137/080727397
fulltext: https://www.cs.ubc.ca/~greif/Publications/gggl2010.pdf
local: /home/tux/graphlab/papers/r2-kernels/2010-gleich-innerouter.pdf sha256:9559edc84c2ef30978a9c5428659bcc21aff27b14612dcb1ca2e87313f03837f
read: partial
read_parts: [§3, §5, §6, Tables 6.1–6.4] (delegated; Tables 6.2 and 6.3 re-checked by the area author)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Accelerate the power method with an inner Richardson iteration on a smaller damping β < α; the same for Gauss–Seidel.

**How it works.** Outer splitting with β; inner iteration to tolerance η; switch to the power method when the inner loop converges in one step. A few extra vectors; deterministic.

**Results, with their conditions.** At α = 0.85, τ = 1e-7, wb-edu (9.8 M nodes, 57 M edges): 72 vs 74 matrix-vector products, marginal. Table 6.2 (α = 0.99, τ = 1e-7, MATLAB mex for the first five graphs): power method 1108 products on in-2004, 1096 on wb-edu, 896 on eu-2005. Table 6.3 (α = 0.99, τ = 1e-7, MATLAB mex): plain Gauss–Seidel 473 sweeps on in-2004, 450 on wb-edu, 439 on eu-2005, so Gauss–Seidel needs 43–59% fewer sweeps than the power method there. §5.2: Gauss–Seidel "often converges in roughly half the number of power method iterations" and "does not parallelize well".

**Limits.** Web graphs; α = 0.99 for the Gauss–Seidel numbers; sequential.

**Takeaways for Everygraph.** The best evidence found that in-order sweeps halve the iteration count. Our contract forbids schedule-dependent order, but a fixed-order sweep (sequential, or Gauss–Seidel inside fixed blocks with Jacobi between them) is deterministic, keeps the fixed point and keeps one sequential pull pass per iteration (out-of-core fit unchanged). No source measures the block form or α = 0.85 on large graphs.

**Safe claims and do-not-claim.** Safe: "At α = 0.99 and τ = 1e-7, Gauss–Seidel needed 43–59% fewer sweeps than the power method on five web graphs (Tables 6.2–6.3)." Do not claim: the same at 0.85, or for a parallel or blocked Gauss–Seidel.

**Citation leads.** Greif–Kurokawa 2011 (greif-2011-sor); Del Corso, Gullì, Romani 2005 (missing: bot wall); Arasu et al. 2002 (arasu-2002-pagerank).

**Decision proposed.** experiment: deterministic block Gauss–Seidel (P3 in synthesis.md).
