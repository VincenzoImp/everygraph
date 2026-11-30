---
id: demmel-2015-reprosum
title: Parallel Reproducible Summation
authors: James Demmel, Hong Diep Nguyen
year: 2015
venue: IEEE Transactions on Computers 64(7)
doi: 10.1109/TC.2014.2345391
record: crossref:10.1109/TC.2014.2345391
local: /home/tux/graphlab/papers/kernels/2015-demmel-parallel-reproducible-sum.pdf sha256:dd272dd5d62d0acabdc3c1ea7b2c1ce6ce87c17aeee962c67de9bfd4f9ec2e91
read: partial
read_parts: [abstract, §1, §5 results, conclusion] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Bitwise-reproducible sums for any order or split with one reduction of 6 doubles.

**Results, with their conditions.** About 7n flops instead of n; ≥ 3× slower than a plain sum locally; 20% slower at 1024 processes where communication dominates.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Our fixed lanes and n-defined blocks are the cheaper valid choice; binned summation only where a budget would change the reduction order.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor; fallback only.
