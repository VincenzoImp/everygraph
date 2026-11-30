---
id: kabir-2017-pkc
title: Parallel k-Core Decomposition on Multicore Platforms
authors: Humayun Kabir, Kamesh Madduri
year: 2017
venue: IPDPSW (ParSocial) 2017, 1482–1491
doi: 10.1109/IPDPSW.2017.151
record: crossref:10.1109/IPDPSW.2017.151
fulltext: owner download (IEEE Xplore), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2017-kabir-pkc.pdf sha256:12790e575ce1dc2690f14bb35ded1d249c9890673f9228a68fffa07f27f1c53c
code: https://github.com/humayunk1/PKC (not read)
read: full
read_parts: [§I–V, Algs. 1–2, Tables I–II, Figs. 1–9]
retrieved: 2026-11-30
area: r2-kernels
cites: [dasari-2014-park, montresor-2013-distkcore, khaouid-2015-kcore-pc]
cited_by: [liu-2025-kcore, jiang-2026-toggletree]
---
**Problem and contract.** Core numbers of an undirected graph on a shared-memory
multicore. Unique answer.

**How it works.** ParK (Alg. 1) with two changes (Alg. 2):
- **No sub-level barriers.** Each thread scans its static slice of `deg` for vertices at
  level l into a private buffer of n/threads entries, then peels them itself: an atomic
  decrement of each neighbour above l (re-increment if a race takes it below l); a
  neighbour that reaches l goes into the same private buffer. One barrier per level
  (k_max in total, against k_max + 2·Σ sub-levels in ParK). No atomics for appends.
- **Compaction.** When a fraction f = 0.98 of the vertices is peeled, build a smaller
  `newDeg` and the induced subgraph on the remaining vertices, finish on it, copy back.
Work O(k_max·n + m) before compaction.

**Results, with their conditions.** 4 × Xeon E7-8837 (32 cores, 2011), 512 GB, icc -O3,
OpenMP, static scheduling, mean of several runs. 17 graphs (11 M to 1.95 G edges).
- One thread (Fig. 3): geomean speed-up over BZ 2.29 (ParK 0.71, MPM 0.27).
- 32 threads (Table II): com-orkut 2.38 s (ParK 3.49), soc-friendster 31.32 s (ParK
  35.51), sk-2005 15.44 (86.60), webbase-2001 5.47 (52.70). Geomean over single-thread
  ParK: PKC 15.89, ParK 5.65, MPM 3.76 (Fig. 5); the 2.81× of the abstract is PKC over
  ParK. Best at 24 threads (19.44); worse at 32 (load imbalance: max/average edges per
  thread 1.15–6.92, geomean 1.94).
- Large gains on web graphs with high k_max (indochina-2004 k_max 6869, 98% of vertices
  in the first 87 levels); small on social graphs (Friendster 1.13× over ParK).
- Ligra's k-core was "two to three orders of magnitude" slower (not shown).

**Limits.** Authors: static partitioning, load imbalance, f fixed by hand. Ours: 2011
hardware; baselines are the authors' own implementations of ParK and MPM.

**Naming.** "PKC" here is Kabir and Madduri's code. The orkut reference row in our
official file (0.455 s) is Liu et al.'s **Parallel-KCore**, not this code; Liu's Table 2
and Toggle Tree's Table 4 report this PKC on orkut at 0.810 and 0.504 s (192
hyper-threads; the two disagree).

**Takeaways for Everygraph.**
- No change to T6: Liu's local queues contain PKC's barrier idea, and the frontier
  (Toggle Tree, Parallel-KCore) is measured against it.
- One budget idea for the streamed k-core (T7, P8): **peel the low levels, then compact.**
  After most vertices are peeled, the induced subgraph of the rest may fit the memory
  budget. Our `kcore.rs` could switch from streamed passes to an in-RAM peel on that
  subgraph. Condition: the remaining subgraph's edges fit. Its size on social graphs is
  not known (98% of vertices may still leave a large share of edges). Cheapest test: in
  P8, count the edges of the induced subgraph above each level on orkut, twitter-sym
  and Friendster (a load-independent count).

**Safe claims and do-not-claim.** Safe: "PKC was 2.81× faster than ParK (geomean of 17
graphs, 32 cores, 2011 Xeon; Kabir and Madduri 2017)." Do not attribute the 0.455 s orkut
reference to PKC.

**Citation leads.** PKT (truss, same authors); Liu et al. 2025; Toggle Tree.

**Decision proposed.** none (historical baseline); P8 may add the compaction count.
