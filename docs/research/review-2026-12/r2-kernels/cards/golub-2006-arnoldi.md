---
id: golub-2006-arnoldi
title: An Arnoldi-type Algorithm for Computing PageRank
authors: Gene H. Golub, Chen Greif
year: 2006
venue: BIT Numerical Mathematics 46(4)
doi: 10.1007/s10543-006-0091-y
record: crossref:10.1007/s10543-006-0091-y
fulltext: https://www.cs.ubc.ca/~greif/Publications/gg_BIT.pdf
local: /home/tux/graphlab/papers/r2-kernels/2006-golub-arnoldi.pdf sha256:34354c7442d482bb7f43a8b0d4ad34e1ea06aa1be5f6ff42e89434d837713fa6
read: partial
read_parts: [§4, Tables 4.1–4.3] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Restarted Arnoldi with k steps and a refined Ritz vector from a small SVD.

**Results, with their conditions.** L1 residual < 1e-7. Table 4.2 (Stanford, 282 k nodes), c = 0.85: power 77 products, k = 8: 64. Table 4.3 (edu, 2.0 M nodes), c = 0.85: power 84, k = 8: 64 (−24%). At 0.99: 2–3.3×. The text says at 0.85 "there is no improvement over the power method", stricter than its own k = 8 numbers.

**Limits.** k+1 vectors of n (9 at k = 8: 72 GB at n = 1e9 in f64); orthogonalization cost.

**Takeaways for Everygraph.** −17 to −24% of edge passes at 0.85 for 9× the vector memory: a poor trade under a budget.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer.
