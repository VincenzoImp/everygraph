---
id: chen-2026-rebo
title: "Rebo: Locality-Aware Graph Processing via Reordering and Blocking"
authors: YuAng Chen, Yeh-Ching Chung
year: 2026
venue: IPDPS 2026 (pp. 1037–1049)
doi: 10.1109/IPDPS65963.2026.00088
record: openalex:W7166723191; crossref:10.1109/IPDPS65963.2026.00088
fulltext: owner download (IEEE Xplore, Sapienza licence), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2026-chen-rebo.pdf sha256:b33bfe221939d0a6d664c6ba48382fb83f07f7c90191c37e4fe251f60d6879ef
code: https://github.com/yuang-chen/Rebo-IPDPS26 @ 2103a47194a44ce145ecc3f81e3a627d79641616 (2024-12-23; no licence file: read only); clone /home/tux/graphlab/scratch/competitors/Rebo-IPDPS26
read: full
read_parts: [§I–VII, Algs. 1–4, Tables I–IV, Figs. 1–8 text, artifact appendix; code: README.md, rebo/reorder.hpp 1–208, rebo/divide.hpp 1–60, app/mix.cpp]
retrieved: 2026-12-01
area: r5-storage
cites: [balaji-2018-reordering, chen-2022-corder, faldu-2019-dbg, wei-2016-gorder, arai-2016-rabbitorder]
cited_by: []
---
**Problem and contract.** Pull PageRank, SpMV, BFS and CC on power-law graphs on a multicore
CPU. A degree-class order splits the matrix into dense, sparse and empty regions; the dense
region is cache-blocked. Results are those of the kernels (PageRank in float or double).

**How it works.** (§IV; the paper matches the code read earlier.) Hot: in-degree above the
average (factor ε = 1 is best, Fig. 8b). Cold: not hot, with an out-edge to a hot vertex.
Frozen: the rest. Ids hot, cold, frozen; input order kept inside each class. The dense
submatrix (hot+cold rows × hot columns) holds 85% of non-zeros on average on power-law graphs
in 2–11% of the matrix area (§V-B, C); it is split into 256 KB blocks, and a block-column
with more than twice the average non-zeros is halved until it is not (§IV-B). The sparse part
is a "flattened" CSC: each column's pointer and row ids packed into cache lines, the top bit
marking a pointer (§IV-C). Dense part: scatter–gather with bins and dynamic scheduling; sparse
part: static vertex-centric pull (§IV-D).

**Results, with their conditions.** 2× Xeon Silver 4210 (20 cores, no HT), 256 GB, g++-13,
`u32` ids. Graphs: live, orkut, track, wiki, pld, twitter, mpi, kron, host, road, urand.
- Motivation (Fig. 1, PageRank with blocking, against unordered blocking): most reorderings
  are slower; Hub Clustering is the best at 1.17× average and slows only orkut. Blocking
  beats plain pull by 1.14× on average, but not on live and wiki, which are already well
  ordered. "Some open-sourced graph datasets are already reordered" (§III).
- Reorder cost: degree orders repay in 5–7 PageRank iterations, Rabbit in > 58, Gorder in
  ~16 K (Fig. 1). Rebo's own preprocessing costs 4.9–18.1 pull iterations (average 11.7; the
  reorder alone 8.8) (Table IV).
- Against other frameworks (Table II, per iteration for PageRank and SpMV): 1.67× over GPOP
  on PageRank, 1.48× on BFS, 1.60× on CC; 1.94× over CSR5 on SpMV. GPOP wins on road and
  urand, where the order hurts (§V-D).

**Limits.** No run isolates the order from the blocking and the flattened format: there is
no "Rebo order, plain pull" against "input order, plain pull". Ligra numbers in Table II are
implausible as per-iteration PageRank times (live 2.085 s against 0.029 s for Rebo) and the
Ligra BFS on orkut is 0.013 s: the framework comparison is not usable. Neighbour lists of
non-hot rows are not re-sorted in the code (earlier read).

**Takeaways for Everygraph.** The full text does not meet the condition the earlier card set
for an m1-09 `hcf` arm (gains against the input order on plain pull PageRank). Two findings
that support existing takeaways: (1) a reorder can slow a blocked kernel on graphs whose
input order is already good (Fig. 1), so the order gate must be measured per graph (T9, T14);
(2) blocking belongs to the PageRank kernel (#218), and its gain depends on the input order
(live, wiki). The "frozen" class (no edge into a hub) is a cheap count that tells how much of
a pull pass can skip the hub block; not needed now.

**Safe claims and do-not-claim.** Safe: in Rebo's PageRank-with-blocking runs, Hub
Clustering was the best reorder at 1.17× over unordered blocking and most others were slower
(Fig. 1, 2× Xeon Silver 4210); Rebo's preprocessing repays after 4.9–18.1 pull iterations
(Table IV). Do not claim: Rebo's speed-ups over Ligra or GraphIt; any gain of the order alone.

**Citation leads.** Syze (TPDS 2023, 10.1109/TPDS.2022.3218885); LAV (dense/sparse split with
SIMD); GPOP (TOPC 2020); CoroGraph.

**Decision proposed.** reject the m1-09 `hcf` arm; keep blocking as a #218 kernel option.
