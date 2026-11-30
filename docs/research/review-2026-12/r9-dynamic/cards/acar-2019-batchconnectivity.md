---
id: acar-2019-batchconnectivity
title: "Parallel Batch-Dynamic Graph Connectivity"
authors: Umut A. Acar, Daniel Anderson, Guy E. Blelloch, Laxman Dhulipala
year: 2019
venue: SPAA 2019 (arXiv 1903.08794)
doi: 10.1145/3323165.3323196
arxiv: 1903.08794
record: s2 citegraph row (DOI 10.1145/3323165.3323196); arxiv:1903.08794
fulltext: https://arxiv.org/abs/1903.08794
local: /home/tux/graphlab/papers/dynamic/2019-acar-batch-dynamic-connectivity.pdf sha256:594cf4d6042f5b782cc05cf490b56996b89482fda444ecaefd1cfcec768d3d5c
code: none
read: partial
read_parts: [abstract, §1, model and result statements]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [zhang-2024-slidingcc]
---
**Problem and contract.** Connectivity under batches of edge insertions and deletions,
in parallel, work-efficient against the sequential HDT algorithm.

**How it works.** A parallel batch version of Holm–de Lichtenberg–Thorup levels over
batch-parallel Euler-tour trees; randomized (abstract).

**Results, with their conditions.** O(lg n lg(1 + n/Δ)) expected amortized work per
update (Δ the average deletion batch size) and O(lg³ n) depth w.h.p.; k queries in
O(k lg(1 + n/k)) expected work (abstract). Theory; no implementation measured in the
parts read.

**Limits.** Complex, randomized; needed only for deletions.

**Takeaways for Everygraph.** Under appends only, connectivity needs nothing of this:
union-find over the appended edges is exact, linear and deterministic (with min-id
labels the labels equal a fresh run). Fully dynamic structures become relevant only if
retractions are built, and even then sliding windows can avoid deletions
(`zhang-2024-slidingcc`).

**Safe claims and do-not-claim.** Safe: "Parallel batch-dynamic connectivity is
work-efficient against HDT (Acar et al. 2019)." Do not imply it is needed for appends.

**Citation leads.** "Towards Scalable and Practical Batch-Dynamic Connectivity" (PVLDB
2024, pending); HDT; GraphZeppelin.

**Decision proposed.** reject (not needed for appends).
