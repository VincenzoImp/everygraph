---
id: chen-2022-corder
title: "Workload Balancing via Graph Reordering on Multicore Systems (TPDS 2022); POSTER: Corder: Cache-Aware Reordering for Optimizing Graph Analytics (PPoPP 2021)"
authors: YuAng Chen, Yeh-Ching Chung
year: 2022
venue: IEEE TPDS 33(5):1231–1245; PPoPP 2021 poster pp. 472–473
doi: 10.1109/TPDS.2021.3105323 ; 10.1145/3437801.3441606 (PPoPP 2021 poster)
record: openalex:W3194406605; crossref:10.1109/TPDS.2021.3105323; crossref:10.1145/3437801.3441606 (poster)
fulltext: owner download of the TPDS paper (IEEE Xplore, Sapienza licence), 2026-11-30; poster not read
local: /home/tux/graphlab/papers/r5-storage/2022-chen-corder.pdf sha256:536374368907b0c041023973034db1477fef3d318342186a8b842e528722c7f5
code: https://github.com/yuang-chen/Corder-TPDS-21 @ c8f712d86d89fcb368efae0431c152d791e60ea4 (no licence file: all rights reserved, read only); clone /home/tux/graphlab/scratch/competitors/Corder-TPDS-21
read: full
read_parts: [TPDS §1–5, Eqs. 1–4, Tables 1–8, Figs. 6–11 text; code: README.md, main.cpp, global.hpp, order.hpp 47–60, 220–330 (Corder, fastCorder)]
retrieved: 2026-12-01
area: r5-storage
cites: [balaji-2018-reordering, faldu-2019-dbg, wei-2016-gorder]
cited_by: [chen-2026-rebo, zhang-2025-frontorder, zhang-2025-hisorder]
---
**Problem and contract.** A lightweight order for partition-centric (GPOP) and vertex-centric
(Ligra, Polymer) frameworks. It aims at equal hot work per cache-sized partition. Results do
not change.

**How it works.** (Paper §3; code `order.hpp:270–330`.) Hot = out-degree above the average.
The id space is cut into partitions of L2 size (1 MB = 256 K vertices); each partition gets
the next ceil(hot/partitions) hot vertices, then cold vertices in input order. Inside a
partition hot vertices come first. O(n), degrees only; deterministic for a fixed partition
size. The paper's metric Locality-Skew(20%) is the share of degree sum in the heaviest 20% of
partitions (Table 6).

**Results, with their conditions.** 2× 10-core Xeon (1 thread per core, 20 threads), 1 MB L2,
13.75 MB LLC, 256 GB; GPOP with 1 MB partitions; mean of 5 runs; baseline = original order;
seven graphs (live, wiki, pld, twitter, mpi, kron, urand); kernels PR, PR-Delta, CC, SSSP,
BFS, Parallel Nibble; root = the highest-degree vertex.
- Corder: up to 2.59×, on average 1.45× over the original order on skewed graphs (abstract,
  Table 5); never slower except slightly on urand.
- **Degree orders slow down in GPOP**: average slowdowns HC 1.09×, FBC 1.37×, DBG 1.43×,
  Sort 1.54× (Finding 1). Random order sometimes beats Corder (PageRank on wiki; mpi 1.74 s
  → faster despite 3× the L2 misses) (Finding 2, Table 7).
- Regression of speed-up on critical-thread time, L2 misses and memory accesses: weights
  0.87 / 0.27 / −0.16 on PageRank, 0.92 / 0.05 / 0.08 on all kernels (Eqs. 3–4): the gain is
  load balance.
- On PCPM, Ligra, Polymer and NUMA-Ligra (PageRank, Fig. 11) Corder never slows skewed graphs
  except live on NUMA-Ligra; on Ligra HC, FBC and DBG "oftentimes deteriorate" (§4.7).
- Reorder overhead (Table 8): mapping 0.017–0.393 s, composing 0.000–0.271 s (s); 0.284
  PageRank iterations to repay on average; DBG 0.175; Gorder > 1,000 (> 1 h on 5 graphs).

**Limits.** One machine and one partition size; the slowdowns of HC, FBC and DBG come from
coarse static partitions (256 K vertices per task) and may not hold with fine dynamic
scheduling. Corder raises inter-partition edges and memory traffic (Fig. 8).

**Takeaways for Everygraph.** Confirms and sharpens the earlier card: the benefit of a
degree-class order depends on the scheduler's grain. With coarse per-thread partitions,
packing hubs together creates a critical thread and degree orders lose 1.09–1.54× on
average; spreading hubs (Corder) or even random ids can win. This is a second source against
reading Faldu's DBG gain as general (synthesis T14). For us the lever is the kernel scheduler
(work-weighted chunks), not the stored order. Cheapest test: m1-09's `dbg` arm on Friendster
PageRank with 1, 4 and 16 threads and two chunk sizes.

**Safe claims and do-not-claim.** Safe: in GPOP on a 20-core Xeon, HC, FBC, DBG and degree
sort were on average 1.09–1.54× slower than the original order, Corder 1.45× faster (Table 5,
Finding 1); a regression attributes the speed-up mainly to the critical thread's time
(Eqs. 3–4); the order costs about 0.3 PageRank iterations (Table 8). Do not claim: that degree
orders are slow in vertex-centric frameworks with dynamic scheduling.

**Citation leads.** VEBO (PPoPP'19); PCPM (IPDPS'18); Syze (TPDS 2023); Rebo (carded).

**Decision proposed.** reject the m1-09 `corder` arm; move the load-balance lever to the
kernel scheduler (thread-count check above).
