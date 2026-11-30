---
id: gleich-2015-beyondweb
title: PageRank Beyond the Web
authors: David F. Gleich
year: 2015
venue: SIAM Review 57(3)
doi: 10.1137/140976649
arxiv: 1407.5107
record: crossref:10.1137/140976649
fulltext: https://arxiv.org/abs/1407.5107
local: /home/tux/graphlab/papers/r2-kernels/2015-gleich-beyondweb.pdf sha256:a93501d8c138f2ee93a79a28340b29e855d841ed5a031a3d73c5804608d53257
read: partial
read_parts: [§2 theorems, §6] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** A survey of PageRank's uses and of its computation.

**How it works.** Thm 2.2: from x0 = 0, the Jacobi iterates are monotone and the L1 error is exactly α^k (exact arithmetic); from x0 = v it is at most 2α^k. Aside 2.3: the error is at most ‖r‖₁/(1−α). Thm 2.5: the normalized pseudo-PageRank equals PageRank when dangling mass goes to v, which is our contract S1.

**Results, with their conditions.** Section 6: "simple iterations suffice" for graphs under 100 M vertices.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our L1-change stopping rule can be stated as a bound on the true error (about α/(1−α)·‖Δ‖₁ = 5.67·‖Δ‖₁ at 0.85; inference from Aside 2.3). Documentation only; it saves no iteration.

**Safe claims and do-not-claim.** Safe: the error bounds as stated in §2.

**Citation leads.** Langville–Meyer, "Deeper Inside PageRank".

**Decision proposed.** adopt, as a statement of stopping semantics in docs/spec.
