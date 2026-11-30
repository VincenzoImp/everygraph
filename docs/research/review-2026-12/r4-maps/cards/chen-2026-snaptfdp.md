---
id: chen-2026-snaptfdp
title: "SNAP-tFDP: Massively Scalable Graph Layouts via Sparse Negative Sampling"
authors: Xin Chen, Shuowei Hou, Yifan Wang, Mingliang Xue, Zezheng Feng, Oliver Deussen, Weidong Huang, Yunhai Wang
year: 2026
venue: IEEE VIS 2026 (accepted); arXiv preprint
arxiv: 2608.01907
record: arXiv API 2608.01907v1
fulltext: https://arxiv.org/abs/2608.01907 ; supplement https://www.yunhaiwang.net/vis2026/SNAP-tFDP/files/supp-snap-tfdp.pdf
local: /home/tux/graphlab/papers/maps/2026-snap-tfdp.pdf sha256:d72b25741e8a2e8010f8d165ce43c9a062d9042426680710692e6faa33c4f20b ; /home/tux/graphlab/papers/r4-maps/2026-chen-snaptfdp-supp.pdf sha256:91383d967c605a50c2fbae429f0b0e59fc08798fedd8dc666145878822ef3c01
code: https://github.com/Ideas-Laboratory/SNAP-tFDP @ a3d1d841b7a63cce8f043bb947140b847447fe8f (MIT)
read: full
read_parts: [paper read in full on 2026-11-25 (sota-maps.md); re-read §3.3, §4, Table 3, Friendster case study; code include/graph.h, src/graph/graph.cpp, src/layout/snap_tfdp_parallel.cpp, scripts/case-study/run.sh]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A global force-directed layout (t-distribution forces, as t-FDP)
of a whole graph in O(|E|) time per epoch, with no spatial tree and no multilevel
coarsening. Repulsion comes from k random negative samples per edge. The result is
stochastic: HOGWILD-style parallel SGD with per-thread seeds.

**How it works.** `include/graph.h` holds the whole graph as
`std::vector<std::pair<int,int>> edges` plus `double* Y` (2 doubles per node) and an
`int` degree per node. `src/graph/graph.cpp` lines 23–35 store each undirected edge
twice. `snap_tfdp_parallel.cpp`: (1) a greedy partition of nodes to threads by degree
(a min-heap of thread loads); (2) a sort of the edge array by the owner thread of the
source; (3) a per-thread shuffle with `mt19937(seed + thread)`; (4) per epoch, each
thread walks its edge range once, in order: one attractive update of `u` and `v`, then
`k` negative samples with a per-thread `pcg64`. The comment at line 161 says "each edge
(u, v) only updates u to avoid cross-thread write conflicts", but the code also writes
`Y[v]` (line 202) and `Y[other_id]` (line 225): the threads do race on shared positions. The
step size decays geometrically from 1.0 to 0.01 over `n_epoch` epochs. The Friendster
case study uses `--k 3 --n-epoch 50` (`scripts/case-study/run.sh`).

**Results, with their conditions.** com-friendster (65.6 M nodes, 1.8 B edges): 4,287.3 s
with 16 CPU threads and a 29.48 GB peak, on a Threadripper 3990X (64 cores) with 220 GB
of RAM (case-study paragraph next to Table 3). com-orkut: 1,898 MB for SNAP-tFDP against
18,393 MB for DRGraph and 55,630 MB for PivotMDS (Table 3, same machine). Our arithmetic:
the edge array alone is 2 × 1,806,067,135 × 8 B = 28.9 GB, so the 29.48 GB peak is
almost all edge list. The positions are 65.6 M × 16 B = 1.05 GB.

**Limits.** Not deterministic (races and per-thread seeds); not thread-count invariant.
The whole edge list is in RAM. Quality on social graphs: NP at r = 2 is ≤ 0.04 for every
method on orkut and LJ (paper), so it does not separate methods there.

**Takeaways for Everygraph.**
- *The algorithm is semi-external by nature.* Each epoch reads the edges in one fixed
  order, sequentially, and touches positions at random. Positions (1.05 GB in f64, 0.5 GB
  in f32) fit any budget; the edges could stream from the `.eg` adjacency once per epoch.
  50 epochs × ~14.4 GB (u32 CSR) ≈ 0.7 TB of sequential reads (arithmetic, not measured).
  Where: the "global view" candidate (sota-2026-11-26 P7), not the nested-disc map.
  Cost: a deterministic variant needs a counter-based RNG keyed by (seed, edge, epoch) and
  a race-free update (Jacobi double buffer, +0.5–1 GB, or a fixed edge-block schedule);
  both change the method, so its quality must be re-measured. Licence MIT. Cheapest test:
  run the released code on lj under `MemoryMax=8G` with the edge file memory-mapped and
  compare NP@10 and Spearman with DRGraph (same metric script as `lab/m1-18`).
- *Smooth budget use.* A streamed edge order allows partial residency: keep the
  hub-heavy edge blocks resident, stream the rest; the cost model is bytes read per epoch.
- Not a reason to change ADR 0017: the map stays hierarchy-contained (G1 of
  sota-2026-11-26).

**Safe claims and do-not-claim.** Safe: "SNAP-tFDP laid out com-friendster in 4,287 s on
16 threads with a 29.5 GB peak on a 220 GB machine (paper)". Do not claim it "fits
16 GB" or "is deterministic"; do not compare its time with our layout (different
algorithm, machine and output).

**Citation leads.** t-FDP (Zhong 2023), DRGraph (Zhu 2020), HOGWILD! (Niu 2011),
Force2Vec (Rahman 2020), LargeVis; citers of 2608.01907 after VIS 2026.

**Decision proposed.** experiment (only if the global view of P7 is opened): a
deterministic streamed variant, measured against DRGraph on lj; otherwise monitor.
