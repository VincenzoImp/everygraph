---
id: chen-2026-rebo
title: "Rebo: Locality-Aware Graph Processing via Reordering and Blocking"
authors: YuAng Chen, Yeh-Ching Chung
year: 2026
venue: IPDPS 2026 (pp. 1037–1049; best paper nomination per the first author's home page)
doi: 10.1109/IPDPS65963.2026.00088
record: openalex:W7166723191; crossref:10.1109/IPDPS65963.2026.00088
fulltext: none (IEEE closed; no arXiv; not on the authors' pages)
local: none
code: https://github.com/yuang-chen/Rebo-IPDPS26 @ 2103a47194a44ce145ecc3f81e3a627d79641616 (2024-12-23; no licence file: read only); clone /home/tux/graphlab/scratch/competitors/Rebo-IPDPS26
read: code
read_parts: [README.md, rebo/reorder.hpp 1–208, rebo/divide.hpp 1–60, app/mix.cpp]
retrieved: 2026-11-30
area: r5-storage
cites: [balaji-2018-reordering, chen-2022-corder]
cited_by: []
---
**Problem and contract.** SpMV / pull PageRank on power-law graphs on a multicore CPU. An
order that puts high-degree vertices together, plus cache blocking of the dense sub-matrix
they form. The code commit predates the paper by 17 months; the paper may differ.

**How it works.** (`reorder.hpp:28–125`.) Three classes. Hot: degree above the average
(in- or out-degree by option). Cold: in-neighbours of hot vertices that are not hot (one
pass over the CSC lists of hot vertices). Frozen: the rest. Ids: hot first, then cold,
then frozen; inside each class the input id order is kept (`std::sort` of ids,
`reorder.hpp:107–112`). The rebuild (`build_new_graph`, 131–196) needs CSR and CSC in RAM
and sorts only the lists of hot rows (177–181): other rows keep their old neighbour order
under new ids, so they are not sorted. Blocking (`divide.hpp`, "unequal caching" from their
Syze, TPDS 2023) splits column blocks whose edge sum exceeds 2× the average.

**Results, with their conditions.** None read: the paper is closed and the README has no
numbers. Kernels in the code: SpMV/PageRank pull only (`app/mix.cpp`, `pull.cpp`,
`block.cpp`). No BFS, WCC, SSSP or triangles.

**Limits.** Paper unread, so no gain, baseline or reordering time. From the code: the order
is deterministic for any thread count (stable degree sort, then id sort per class). It is
O(n log n + edges of hot vertices). Effect on gaps: inside each class the relative input
order survives, so gap coding should lose little except at class boundaries (inference).
The unsorted neighbour lists would have to be re-sorted before any gap codec.

**Takeaways for Everygraph.** Hot/cold/frozen is a three-bucket DBG keyed on "points to a
hub". It is cheap and deterministic, and it fits D14. It is a kernel-layout idea for pull
PageRank, not a storage order. Where it could go: an m1-09 arm (`hcf`) next to `dbg`, ~40
lines; test on Friendster and twitter-sym PageRank, where m1-09 saw DBG at 0.54 and BP at
0.62 of the input time. Blocking belongs to the PageRank kernel (#218), not to the format.

**Safe claims and do-not-claim.** Citable from the code only (a commit 17 months
before the paper): a hot/cold/frozen order where cold means "in-neighbour of a hot vertex",
input order kept inside each class, plus column blocking for pull SpMV
(`reorder.hpp:28–125`). Do not claim: any speed-up, baseline or reorder time; the paper
was not read and may differ from the code.

**Citation leads.** Syze (TPDS 2023, 10.1109/TPDS.2022.3218885) for the
blocking; Corder (carded). Full text: IEEE closed; check the authors' pages again in 2027.

**Decision proposed.** monitor: read the paper when an open copy appears; an m1-09 arm only
if the paper shows gains against the input order on PageRank.
