---
id: dasari-2014-park
title: ParK: An Efficient Algorithm for k-Core Decomposition on Multicore Processors
authors: Naga Shailaja Dasari, Desh Ranjan, Mohammad Zubair
year: 2014
venue: IEEE BigData 2014, 9–16
doi: 10.1109/BigData.2014.7004366
record: crossref:10.1109/BigData.2014.7004366
fulltext: owner download (IEEE Xplore), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2014-dasari-park.pdf sha256:200bb3499edcd62fef384291257fda336c79c31910df30f63f6d47a50187e058
read: full
read_parts: [§I–VI, Figs. 1–7, Table I]
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [liu-2025-kcore]
---
**Problem and contract.** Core numbers on a shared-memory multicore. Batagelj–Zaversnik
(BZ) is O(n + m) but touches four arrays at random per step and does not parallelize.

**How it works.** `deg` starts at the degrees. Level l: a **scan** of all n entries
collects `curr = {v : deg[v] = l}`; then sub-levels: each vertex of `curr` decrements the
`deg` of neighbours above l, and a neighbour that drops to l joins `next` (Fig. 4).
O(kmax·n + m). Parallel (Fig. 5): contiguous chunks for the scan; `curr` split among
threads; atomic decrement with a re-increment when a race takes `deg` below l; appends
through per-thread buffers of b entries; a barrier after each scan and sub-level.

**Results, with their conditions.** 4-socket Xeon X7560 (32 cores), gcc -O3, OpenMP.
Sequential (Table I, init included): ParK vs BZ — com-Friendster (65.6 M nodes,
1.8 G edges) 158.68 s (scan 36.07 s) vs 981.58 s; com-Orkut 5.48 vs 18.02 s;
soc-LiveJournal1 3.04 vs 5.47 s; slower on wiki-Talk (0.45 vs 0.35 s: many shells with few
vertices, so the scans dominate). Cachegrind on LiveJournal: L3 misses 32 M vs 46 M.
Parallel: speed-up up to 21× at 32 threads on rmat-32-512; on Friendster it "does not
scale considerably" (Fig. 6): levels above 50 hold few vertices and many sub-levels, so
threads wait at barriers (Fig. 7).

**Limits.** Speed-ups only as plots; no comparison with other parallel codes (none
existed); the scan costs O(kmax·n), significant when kmax is large; barrier per
sub-level.

**Takeaways for Everygraph.**
- Confirms that the frontier moved past it: the two costs it names (a full scan per
  level; barrier-bound sub-levels in the sparse high levels of Friendster) are what Liu et
  al.'s bucketed active set and local queues remove, and our `kcore.rs` already follows
  Liu (`crates/everygraph-kernels/src/kcore.rs`, module comment). No change to T6.
- One point for the streamed k-core (T7, P8): ParK reads each node's list exactly once in
  total (2m edge reads), with only `deg` (4 B per node) as random state. A streamed
  variant that reads, per sub-level, only the lists of `curr` in id order would read m
  edges once in total but in as many partial passes as sub-levels; Friendster's high
  levels have many sub-levels. P8 can count sub-levels from our peel at no cost and
  compare with SemiCore*'s 62–63 full passes. An idea for P8's arms, not a takeaway.

**Safe claims and do-not-claim.** Safe: "ParK beat BZ sequentially by 6.2× on Friendster
on a 2010 Xeon (Dasari et al. 2014, Table I)". Do not quote its parallel numbers as
competitive today; Liu et al. 2025 Table 2 measures it on modern hardware.

**Citation leads.** PKC (Kabir and Madduri 2017); Julienne; Liu et al. 2025; Montresor
et al. 2013 (distributed h-index).

**Decision proposed.** none (not a frontier); P8 may add the sub-level count as an arm.
