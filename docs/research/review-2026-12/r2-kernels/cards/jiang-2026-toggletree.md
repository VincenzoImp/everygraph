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
code: https://github.com/ucrparlay/toggle-tree @ bcac09721b9891ae6c19bc6e2c8b5654bfe83bde (MIT; not cloned)
read: full
read_parts: [§1–5, Alg. 2, 7, 8, Tables 2–4, Figs. 3–5; proofs, colouring and wBFS skimmed] (delegated; Table 4 orkut and Friendster k-core rows re-checked by the area author)
retrieved: 2026-11-30
area: r2-kernels
cites: [liu-2025-kcore, wang-2023-scc]
cited_by: []
---
**Problem and contract.** A vertex-subset structure for frontiers and active sets: hierarchical 64-bit masks with atomic fetch_or/fetch_and, ForEach and Reduce that skip empty subtrees, and an IndexMap with ExtractMin.

**How it works.** k-core is Liu et al.'s online peeling with the active set and frontiers as Toggle Trees (sampling and VGC kept). BFS is direction-optimizing, distances only.

**Results, with their conditions.** 4 × Xeon Gold 6252, 192 hyper-threads, mean of 5 (Table 4). k-core orkut: Toggle Tree 0.265 s, PASGAL 0.435, ParK 0.515, PKC 0.504, GBBS 1.17. k-core Friendster: 2.67 vs PASGAL 3.14, GBBS 5.77. Orkut BFS 0.00730 vs GBBS 0.00743, GAP 0.00894. BFS (distances, undirected), geomean over 20 graphs: 0.089 s vs PASGAL 0.238 and GAP 0.463 (the gaps reader's arithmetic); large gains on roads (PL 0.858 vs PASGAL 3.87 s), none on orkut. Replacing hash bags only: k-core 1.69× (Table 3). All implementations give bitwise-identical outputs (§5).

**Limits.** Same group as the baselines; one machine; a log log n work factor; a preprint 5 days old.

**Takeaways for Everygraph.** About one bit per node per set plus about 1.6% for upper levels: O(n) bits, far better for our budget than hash bags (≥ 120 B per node in Parallel-KCore). ForEach visits in index order: canonical frontier listing. Our `NodeSet` is already a 2-level bitset with a summary level (engine.txt Q3), so the idea is close to what we have; the difference is the deeper hierarchy, atomic set operations and ExtractMin. Test: k-core on orkut with our frontier and active set as a hierarchical bitset; reject if not below Parallel-KCore's 0.455 s on our machine.

**Safe claims and do-not-claim.** Safe: "hierarchical bitsets as frontiers (Jiang et al. 2026, preprint)." Do not claim peer review or a ratio on our machine.

**Citation leads.** hibitset (Rust crate); Ligra dense/sparse frontiers.

**Decision proposed.** experiment (k-core first, then BFS frontiers).
