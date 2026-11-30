---
id: zhou-2024-gograph
title: "Fast Iterative Graph Computing with Updated Neighbor States (GoGraph)"
authors: Yijie Zhou, Shufeng Gong, Feng Yao, Hanzhang Chen, Song Yu, Pengxi Liu, Yanfeng Zhang, Ge Yu, Jeffrey Xu Yu
year: 2024
venue: IEEE ICDE 2024, pp. 2449–2462 (journal extension "GoGraph: Accelerating Graph Processing Through Incremental Reordering", IEEE TKDE 38:366–379, 2026, 10.1109/TKDE.2025.3623928, not read)
doi: 10.1109/ICDE60146.2024.00193
arxiv: 2407.14544
record: crossref:10.1109/icde60146.2024.00193; arxiv:2407.14544v1; crossref:10.1109/tkde.2025.3623928 (extension)
fulltext: https://arxiv.org/abs/2407.14544v1
local: /home/tux/graphlab/sota-2026-11-26/papers/compression/2024-gograph.pdf sha256:a50c08227eb02986cbcc6c94892a70def659f3cb2a57c5ffdec6e2f60a605212
code: https://github.com/iDC-NEU/GoGraph @ d1a6f7320f21aff29cbaaf496472f662496a89bb (no licence file: all rights reserved, read only); clone /home/tux/graphlab/scratch/competitors/GoGraph
read: full
read_parts: [§I–VII of arXiv v1, Eqs. 1–3, metric M(·), Algorithm (divide and conquer), Table II, Figs. 1–13 captions and text; README.md and code/ file list]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, arai-2016-rabbitorder, balaji-2018-reordering]
cited_by: []
---
**Problem and contract.** Choose a vertex *processing* order that cuts the number of
rounds of asynchronous (Gauss–Seidel style) iterative algorithms: PageRank, PHP, SSSP,
BFS (§I). Objective M(O) = number of "positive" edges, whose source precedes the
destination (§III); maximising it is NP-hard. Results converge to the same fixed point
(monotone update functions, §III); intermediate iterates and round counts depend on the
order. PageRank and PHP stop at a per-vertex change below 1e-6 (§V).

**How it works.** Divide and conquer (§IV): (1) take out high-degree vertices; (2)
partition the rest (Rabbit's partition by default; Metis, Louvain, Fennel tried, Fig. 13);
(3) inside each part, insert each vertex at the position near its neighbours that maximises
M, starting from a randomly selected vertex; (4) order parts as super-vertices by the same
rule; (5) re-insert hubs and isolated vertices. The result is used as the new id order, so
it also changes cache locality.

**Results, with their conditions.** Xeon Gold 6248R, 98 GB, GCC 7.5; thread count not
stated in the text read (§V). Six graphs: indochina-2004, sk-2005, web-Google,
wikipedia-2009, cit-Patents, soc-LiveJournal (Table I). **Baseline "Default" is the
original ids** (§V, competitors). Against Default, end-to-end runtime of the kernels (not
counting reorder time): 2.10× average, up to 3.33×; rounds −52% average, up to −71%.
Against Gorder 1.62×, Rabbit 1.80×, degree sort 1.66×, hub sort 1.85×, hub clustering 1.93×
(Fig. 5, §V-B). Async + GoGraph vs Sync + Default: 1.56–6.30× (3.04× average) (Fig. 8).
On web-Google PageRank, rounds barely drop: its default order is already good (§V-B).
Cache misses −30% on average against competitors (Fig. 9). Memory: same as Async +
Default (Fig. 11). **No reorder time and no break-even are reported in the parts read**;
so the runtime gains exclude the cost of computing the order. No compression results.

**Limits.** Authors: partitioner choice matters; synthetic BA graphs gain less because
their generated order is already good (Fig. 12). Ours: (a) reorder cost missing, so no
break-even. (b) The gain comes from asynchronous updates; Everygraph's kernels are
synchronous (Jacobi) and deterministic (D14). Parallel asynchronous updates are not
deterministic; a sequential Gauss–Seidel sweep is, but is single-threaded. (c) Random
start vertex and Rabbit-based partition make the order itself non-deterministic unless
seeded and made sequential. (d) Results for SSSP/BFS rounds mix in the source choice.

**Takeaways for Everygraph.**
- Storage order: no use. GoGraph's objective (forward edges) is not a gap objective, and its
  gains need asynchronous kernels that D14 rules out for the default path.
- One idea to keep for kernels: a deterministic sequential Gauss–Seidel PageRank (or a
  block-Jacobi with in-block Gauss–Seidel, fixed block order) converges in fewer rounds
  when blocks follow a good order. That is a kernel question for the PageRank issue, not
  r5-storage. Cheapest test: count rounds to 1e-6 for Jacobi vs per-block Gauss–Seidel
  (blocks of 64K nodes, fixed order) on lj in input and `hier` order; rounds are a count, so
  the test is valid on a loaded machine.
- Licence: none; read only.

**Safe claims and do-not-claim.** Safe: ordering vertices to maximise edges whose source
comes first cut asynchronous iteration rounds by 52% on average against the original ids
on six graphs (§V-B, Fig. 6). Do not claim: end-to-end speed-ups including reorder time
(not reported); any effect on synchronous kernels or on compression; determinism.

**Citation leads.** TKDE 2026 extension (incremental reordering for evolving graphs;
10.1109/TKDE.2025.3623928): pending. FBSGraph (forward/backward sweeps), PathGraph, Maiter
(asynchronous delta iteration), PriorIter.

**Decision proposed.** reject for storage; monitor the Gauss–Seidel idea for the PageRank
kernel issue.
