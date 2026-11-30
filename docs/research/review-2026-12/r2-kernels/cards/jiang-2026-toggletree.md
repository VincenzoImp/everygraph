---
id: jiang-2026-toggletree
title: Toggle Tree: A New Data Structure for Efficient Parallel Graph Processing
authors: Xinjian Jiang, Youzhe Liu, Yan Gu, Yihan Sun
year: 2026
venue: arXiv preprint 2611.33738 v1 (25 Nov 2026; header says PPoPP'27, not verified)
arxiv: 2611.33738
record: s2:aff835e639715e91114a557d1976d9c3f2f9e1a4
fulltext: https://arxiv.org/pdf/2611.33738
local: /home/tux/graphlab/papers/r2-kernels/2026-jiang-toggletree.pdf sha256:0481e56850895959243cbae8afb4d45a16c40002543fe41d9848bbbb558a2435
code: https://github.com/ucrparlay/toggle-tree @ bcac09721b9891ae6c19bc6e2c8b5654bfe83bde (MIT; cloned to /home/tux/graphlab/scratch/competitors/toggle-tree, read 2026-11-30)
read: full
read_parts: [§1–5, Alg. 2, 7, 8, Tables 2–4, Figs. 3–5; proofs, colouring and wBFS skimmed] (delegated; Table 4 orkut and Friendster k-core rows re-checked by the area author); code read by the area author: include/toggle/data_structures/index_set.h:1–203, include/toggle/algorithms/graph/k_core.h:1–169, breadth_first_search.h:1–240, benchmarks/graph/breadth_first_search/tree/test.cpp
retrieved: 2026-11-30
area: r2-kernels
cites: [liu-2025-kcore, wang-2023-scc]
cited_by: []
---
**Problem and contract.** A vertex-subset structure for frontiers and active sets: hierarchical 64-bit masks with atomic fetch_or/fetch_and, ForEach and Reduce that skip empty subtrees, and an IndexMap with ExtractMin.

**How it works.** k-core is Liu et al.'s online peeling with the active set and frontiers as Toggle Trees (sampling and VGC kept). BFS is direction-optimizing, distances only.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, mean of 5 (Table 4). k-core orkut: Toggle Tree 0.265 s, PASGAL 0.435, ParK 0.515, PKC 0.504, GBBS 1.17. k-core Friendster: 2.67 vs PASGAL 3.14, GBBS 5.77. Orkut BFS 0.00730 vs GBBS 0.00743, GAP 0.00894. BFS (distances, undirected), geomean over 20 graphs: 0.089 s vs PASGAL 0.238 and GAP 0.463 (the gaps reader's arithmetic); large gains on roads (PL 0.858 vs PASGAL 3.87 s), none on orkut. Replacing hash bags only: k-core 1.69× (Table 3). All implementations give bitwise-identical outputs (§5).

**Code check (area author, 2026-11-30).**
- `IndexSet` (index_set.h): `layers` arrays of u64 words, about n·(1 + 1/64 + …) bits.
  Leaf insert/remove is `fetch_or`/`fetch_and`; a parent word changes only when a leaf
  word goes from 0 to non-zero or back, and the parent is updated with `fetch_add` /
  `fetch_sub` of the bit, not with or/and. So concurrent insert and remove in the same
  word give the right final state (the adds and subtracts commute), but a reader running
  at the same time can see a transient carry. The algorithms keep inserts and removes on
  one set in separate phases. `for_each` and `reduce` visit set bits in index order.
- k-core (k_core.h) is **not** Liu et al.'s algorithm with the sets swapped. The paper
  says it adopts Liu's "sampling for large-degree nodes" (§5.1); the code instead keeps
  an exact per-worker share of the remaining degree for nodes above 8,192 (`shards`,
  workers × hubs × 8 B), re-split when a share runs out (lines 46–68, 73–92, 150–162).
  This is deterministic in its result and uses no random numbers. Peeling is
  `fetch_sub` with an undo when the degree is already at k (lines 32–36). Local search
  is VGC-like: a 128-entry local queue, recursion depth 8, and a parallel loop for lists
  of degree ≥ 128 (lines 103–149). When the frontier stays empty `2·log2 n` times, k
  jumps to the minimum remaining degree by a `reduce` over the active set (line 71).
  State: coreness 4 B + `place` 4 B per node + five sets (about 5 bits per node) + shards.
- BFS (breadth_first_search.h) has a **tree (parent) variant** that the paper does not
  report: top-down `write_min` on a packed u64 (distance << 32 | parent), so each node
  keeps the smallest parent at the smallest distance; bottom-up takes the first
  in-neighbour already visited before this round (with sorted lists, the smallest at
  d − 1); the high-diameter mode keeps the same packed `write_min` (lines 133–240).
  Memory: 8 B per node for distance and parent together.
- Consequence for the ratios: Table 4's ~2× over PASGAL compares two implementations
  that differ in more than the set structure (sharded exact counters vs sampling, local
  queue). The set-only effect is Table 3: 1.69× for k-core with VGC and most other
  optimizations switched off in both versions.

**Limits.** Same group as the baselines; one machine (4 sockets, 192 hyper-threads, where
atomic contention on shared counters and hash bags costs more than on our one socket); a
log log n work factor; a preprint 5 days old.

**Takeaways for Everygraph.** T5: the BFS tree variant is a public implementation of the
design proposed in T5 (packed distance/parent `write_min` top-down, first visited
in-neighbour bottom-up); it confirms the design is practical, not its speed (no
published parent numbers). T6: hub degrees can be kept exact with per-worker shares
instead of sampling, which keeps the kernel free of random numbers (our determinism
contract needs no seed for it). About one bit per node per set plus about 1.6% for upper levels: O(n) bits, far better for our budget than hash bags (≥ 120 B per node in Parallel-KCore). ForEach visits in index order: canonical frontier listing. Our `NodeSet` is already a 2-level bitset with a summary level (engine.txt Q3), so the idea is close to what we have; the difference is the deeper hierarchy, atomic set operations and ExtractMin. Test: k-core on orkut with our frontier and active set as a hierarchical bitset; reject if not below Parallel-KCore's 0.455 s on our machine.

**Safe claims and do-not-claim.** Safe: "hierarchical bitsets as frontiers (Jiang et al. 2026, preprint)." Do not claim peer review or a ratio on our machine.

**Citation leads.** hibitset (Rust crate); Ligra dense/sparse frontiers.

**Decision proposed.** experiment (k-core first, with hierarchical sets and sharded exact hub counters as separate arms; then BFS frontiers and the parent variant in P2).
