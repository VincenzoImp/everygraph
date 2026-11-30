---
id: qie-2022-isolatesets
title: Isolate sets partition benefits community detection of parallel Louvain method
authors: Hang Qie, Shijie Li, Yong Dou, Jinwei Xu, Yunsheng Xiong, Zikai Gao
year: 2022
venue: Scientific Reports 12:8248
doi: 10.1038/s41598-022-11987-y
fulltext: https://www.nature.com/articles/s41598-022-11987-y.pdf
local: /home/tux/graphlab/papers/r3-communities/2022-isolate-sets.pdf sha256:8e1ca98bc9c38d1d4415a499fce321be7bd976b5c44eb998fb4dbe9fb6976d3e
code: none read here
read: full
read_parts: [whole paper: Results (Tables 1–3, Figs. 1–6), Discussion, Methods (Definitions 1–3, Lemmas 1–2, Theorem 1, Algorithm 1)]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-algorithms.tsv)
cites: [lu-2015-grappolo]
cited_by: []
area: r3-communities
---
**Problem and contract.** Parallel Louvain suffers stale information and community swaps; remove both.

**How it works.** Partition the vertices into "isolate sets": no two vertices of a set share a neighbour or are adjacent (a distance-2 independent set), built greedily by two-level BFS. Sets are processed one after another; inside a set all vertices move in parallel with exact, up-to-date gains — the parallel result equals a sequential visit in set order.

**Results, with their conditions.** 18 graphs up to 375 M edges, i9-9900K, 8 threads, **compiled without optimization**, Windows, 3 runs: mean speedup 2.69× over sequential Louvain (max 4.62×); highest modularity on 14 of 18 (e.g. com-lj 0.7504 vs 0.7163 sequential; com-orkut 0.6567 vs 0.6987 for the hash-table PLM). LiveJournal needs 450 isolate sets (90% of vertices in the first 17); Wikipedia 1,327 (90% in 13). Partitioning costs 3–6% of the time.

**Limits.** Unoptimized builds and 8 threads make the times weak evidence; the long tail of tiny sets means many barriers; no determinism claim, though the method is deterministic given a fixed set order and tie-break [I].

**Takeaways for Everygraph.** A distance-2 colouring is the exact way to make a parallel sub-round equal a sequential order (no conflicts at all, so no swap prevention needed); Niu et al. 2026 use the same idea and call it costly. Like colouring (option F), it scatters storage frames across sets, so it is rejected for out of core [I].

**Safe claims and do-not-claim.** Safe: "with distance-2 independent sets, parallel Louvain moves are conflict-free; 8-thread speedups of 1.2–4.6× were reported from unoptimized builds". Do not cite its times as performance evidence.

**Citation leads.** Niu, Özkaya, Sarıyüce, Çatalyürek 2026 (distance-2 community colouring and community versioning, IPDPS; text missing); Que et al. 2015 (hash-table PLM).

**Decision proposed.** reject for I/O; note as the exact-semantics bound in the schedule design.
