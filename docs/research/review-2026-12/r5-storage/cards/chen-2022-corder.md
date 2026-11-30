---
id: chen-2022-corder
title: "Workload Balancing via Graph Reordering on Multicore Systems (TPDS 2022); POSTER: Corder: Cache-Aware Reordering for Optimizing Graph Analytics (PPoPP 2021)"
authors: YuAng Chen, Yeh-Ching Chung
year: 2022
venue: IEEE TPDS 33(5):1231–1245; PPoPP 2021 poster pp. 472–473
doi: 10.1109/TPDS.2021.3105323 ; 10.1145/3437801.3441606 (PPoPP 2021 poster, found in Crossref 2026-11-30)
record: openalex:W3194406605; crossref:10.1109/TPDS.2021.3105323; crossref:10.1145/3437801.3441606 (poster)
fulltext: none (https://www.cs.nthu.edu.tw/~ychung/Journal/2022-IEEE-TPDS.pdf answers 403 to curl and WebFetch on 2026-11-30)
local: none
code: https://github.com/yuang-chen/Corder-TPDS-21 @ c8f712d86d89fcb368efae0431c152d791e60ea4 (no licence file: all rights reserved, read only); clone /home/tux/graphlab/scratch/competitors/Corder-TPDS-21
read: code
read_parts: [README.md, main.cpp, global.hpp, order.hpp 47–60, 220–330 (Corder, fastCorder)]
retrieved: 2026-11-30
area: r5-storage
cites: [balaji-2018-reordering]
cited_by: [chen-2026-rebo, zhang-2025-frontorder]
---
**Problem and contract.** A lightweight order for multicore, partition-centric (GPOP) and
vertex-centric (Ligra) frameworks. It aims at equal "hot" work per cache-sized partition, so
that threads that take partitions get equal cache pressure. Results do not change.

**How it works.** (`order.hpp:270–330`, `fastCorder`.) Hot = out-degree above the average
degree; cold = the rest. One stable pass (OpenMP `schedule(static)`, per-thread lists joined
in thread order) keeps the input order inside each class. The id space is cut into
partitions of `-s` KB / 4 bytes vertices (default 1,024 KB, "L2 size", `main.cpp:57`). Each
partition gets the next `ceil(hot/partitions)` hot vertices, then the next cold vertices to
fill it. So cold vertices keep their input order and consecutive ids inside a partition;
hubs are spread evenly, one stride per partition. O(n) time, two n-sized arrays, needs only
degrees (not the adjacency) to compute the permutation; the rebuild needs the graph in RAM.

**Results, with their conditions.** Paper closed. Open material: search snippet of the
poster ("up to 2.59×, on average 1.47× over original graphs") and the README (Xeon Silver
4210, 1 MB L2). FrontOrder's README measures Corder as the best prior order on Ligra BFS:
5,807 MTEPS against 5,210 for the input order (+11%), 2× Xeon 8163, 6 graphs
(`FrontOrder/README.md`, evaluation table). Per-kernel gains, reorder time and thread counts:
not read. Break-even: not computable from open material; the order itself is one O(n) pass,
so its cost is close to one permute-and-rebuild.

**Limits.** Paper not read; the baseline is "original graphs" per the snippet, which is the
right baseline. The permutation is the same for any thread count (static chunks joined in
order; `fastRandom` uses a fixed-seed engine), but it depends on `-s`, a machine parameter.
The README says a non-stable variant (`schedule(static,1024)`) gives "speedup > 4×" on skewed
graphs: unverified. Effect on gaps: hubs move by up to one partition stride; cold vertices
keep relative order, so gap coding should change little (inference, not measured).

**Takeaways for Everygraph.** Corder is a degree-class order (like DBG) with a cache-sized
interleave. m1-09 already measured DBG: −3.1% bits on twitter-sym, −8.6% on Friendster, and
kernel ratios 0.54–0.82 on Friendster (`m1-09 results/README.md`, size and kernel tables).
A Corder arm would cost ~30 lines in `lab/m1-09-hierarchy-order/src`; it is deterministic
for a fixed partition size. Our planner's scheduling, not the stored order, is the better
place for hot-work balance (pure Rust, no ordering change, wasm-safe). Cheapest test: add a
`corder` arm (partition = 256 K vertices) to m1-09 and compare with `dbg` on Friendster
PageRank and on bits.

**Safe claims and do-not-claim.** Citable from the code only: Corder spreads hot
vertices (degree above average) evenly over cache-sized partitions and keeps cold vertices
in input order (`order.hpp:270–330`); the permutation depends on the partition size, a
machine parameter. Do not claim: the "up to 2.59×, average 1.47×" figures (search snippet
of the poster, not read), or any per-kernel gain or reorder time.

**Citation leads.** PPoPP 2021 poster, 10.1145/3437801.3441606 (now
found). Same authors: "An Unequal Caching Strategy for Shared-Memory Graph Analytics" (Syze,
TPDS 2023, 10.1109/TPDS.2022.3218885). Citers here: chen-2026-rebo, zhang-2025-frontorder.

**Decision proposed.** defer: an m1-09 arm at most; no ADR change. Retry the TPDS PDF from a
browser by the owner if its per-kernel tables are wanted.
