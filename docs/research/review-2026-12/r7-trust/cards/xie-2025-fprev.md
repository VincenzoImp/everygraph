---
id: xie-2025-fprev
title: Revealing Floating-Point Accumulation Orders in Software/Hardware Implementations
authors: Peichen Xie, Yanjie Gao, Yang Wang, Jilong Xue
year: 2025
venue: 2025 USENIX Annual Technical Conference (USENIX ATC '25), 1425–1440 (pages from the PDF footers)
doi: none (USENIX open proceedings)
record: s2:63a8bad61a68430527444f9b38aa60376bd44b88 (DBLP conf/usenix/XieGWX25; arXiv 2411.00442)
fulltext: https://www.usenix.org/conference/atc25/presentation/xie
local: /home/tux/graphlab/papers/numerics/2025-xie-fprev.pdf sha256:f037983610150703496b9dce33454f2939b7a3a504e7561027601ac87c305399
code: https://github.com/peichenxie/FPRev (not read)
read: full
read_parts: [§1–8, Alg. 1–4, Fig. 1–7, Table 1]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** Given a black-box accumulation (sum, dot, GEMV, GEMM), recover
its summation tree, so two implementations can be compared and one can be reproduced.

**How it works.** Input of all ones with one +M and one −M at positions i and j, M large
enough that (n−2)+M = M. The output counts the ones not absorbed by ±M, which equals n
minus the leaf count of the subtree rooted at the lowest common ancestor of i and j
(§4, Table 1). From all l_{i,j} the tree is rebuilt by merging subtrees in order of l
(BasicFPRev, Θ(n²·t(n))). FPRev (§5) solves subproblems recursively, Ω(n·t(n)) to
O(n²·t(n)), and models multi-term fused adders (Tensor Cores) as multiway nodes.

**Results, with their conditions.**
- NumPy 1.26 sum (float32) has the same tree on Xeon E5-2690 v4, EPYC 7V13, Xeon Silver
  4210: sequential for n < 8, 8-way strided + pairwise for 8 ≤ n ≤ 128 (§6.1, Fig. 1).
  NumPy GEMV differs by CPU: 2-way on the first two, sequential on the 40-core one (Fig. 3).
- PyTorch 2.3 sum is identical on V100/A100/H100; fp16 GEMM on Tensor Cores is a 5-, 9-,
  17-way tree on V100, A100, H100 (§6.2, Fig. 4).
- Time (Xeon E5-2690 v4, Python driver): FPRev about 1 s at n = 8,192 for NumPy sum,
  BasicFPRev > 100 s; at n = 256, 13×, 32×, 82× faster than BasicFPRev for dot, GEMV,
  GEMM (§7.2–7.3).
- Limits (§8.1): float32 accumulators cap n at 2^24 + 1; low-range formats need scaled
  inputs.

**Limits.** Only trees, not FMA contraction or compensated sums; assumes a deterministic
implementation per call (a schedule-dependent sum gives a different tree per run, which
the tool can detect but not describe).

**Takeaways for Everygraph.**
1. Already built: `order_probes_reveal_the_specified_summation_tree`
   (crates/everygraph-determinism/tests/suite.rs l. 378) applies the ±M probe to the edge
   map's scan at every grid configuration and compares to the specified tree. That covers
   R15b for `scan`. Gap to check: the probe uses a path graph with unit weights; per-node
   pull sums over a hub's list crossing decode-batch and I/O-buffer boundaries (the
   sota-numerics challenge 7 case) need a probe on a star or a heavy hub, in the
   streamed regime at two budgets.
2. Cost guidance: O(n²) probe calls; n = 300–1,000 in CI is fine (FPRev: ~1 s at 8,192
   for a cheap sum).
3. Their finding that GEMV order changes with core count is the same failure mode as a
   chunk-dependent reduction: cite it when explaining why R4 forbids thread-dependent
   reduction trees.

**Safe claims and do-not-claim.** Safe: "the ±M masked-input method recovers the exact
summation tree of a black-box sum (Xie et al. 2025)". Do not claim FPRev proves
determinism: it reveals one run's tree.

**Citation leads.** Fasi et al. and Li et al. on Tensor Core arithmetic (their [9, 18]);
Villa et al. CUG 2009; FPRev repository.

**Decision proposed.** adopt (done for scan); experiment: add a hub-list probe in the
streamed regime at two budgets.
