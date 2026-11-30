---
id: gottesburen-2022-detmtkahypar
title: Deterministic Parallel Hypergraph Partitioning
authors: Lars Gottesbüren, Michael Hamann
year: 2022
venue: Euro-Par 2022 (arXiv 2021)
doi: 10.1007/978-3-031-12597-3_19
arxiv: 2112.12704
fulltext: https://arxiv.org/abs/2112.12704
local: /home/tux/graphlab/papers/communities/2022-gottesbueren-detmtkahypar.pdf sha256:7598e4f87694d9c1b60b5569bbba5848da6b48f7836d1bd0ca0994680d6cf707
code: https://github.com/kahypar/mt-kahypar @ master 2026-11-26 (MIT); files read by the earlier review: mt-kahypar/partition/preprocessing/community_detection/local_moving_modularity.cpp l. 113–170, presets/deterministic_preset.ini (copies in /home/tux/graphlab/sota-2026-11-26/papers/communities/code/)
read: full
read_parts: [whole body: §1–§5, Algorithms 1–6, Figs. 1–7]
retrieved: 2026-11-30
record: openalex W4288951584
cites: [hamann-2018-dslm, staudt-2016-plm]
cited_by: [krause-2025-detjet]
area: r3-communities
---
**Problem and contract.** Multilevel hypergraph partitioning whose result does not depend
on the thread count. Its Louvain preprocessing is the closest deterministic Louvain.

**How it works.** Random splitting into sub-rounds: the input range is cut into 256
equal chunks "regardless of number of threads"; each chunk seeds an RNG with (seed, first
index) and draws an 8-bit tag **per element**; a counting sort by tag gives the sub-rounds
(§2). Louvain: best moves computed in parallel per sub-round, volumes and assignments
applied after a barrier; volume updates sorted by (cluster, node) because volumes are
floats (code l. 137–170). Preset: 16 sub-rounds for Louvain, at most 5 sweeps per pass,
stop below 1% moved nodes; 3 sub-rounds for coarsening. Refinement reverts a sub-round
whose moves made the objective worse (§3), and suggests more sub-rounds when that
happens. Active sets: next round only neighbours of moved vertices, sorted for determinism.

**Results, with their conditions.** 2 × 64-core EPYC 7742, 1 TB; 94 hypergraphs. The
earlier review read: fewer sub-rounds do not hurt or even help quality (Fig. 1); whole
partitioner within 2× of the non-deterministic one.

**Limits.** Partitioning objective; the Louvain is a preprocessing step. Everything in
RAM. The per-element tag gives no storage locality: it is our ADR 0029 problem in RAM.
m1-04 measured that its constant 16 sub-rounds do not transfer to our Leiden (work 1.4–2.3×,
capped coarse levels).

**Takeaways for Everygraph.**
- Confirms that a sub-round assignment may be any fixed function of the element index and
  the seed. A **block-granular** assignment (one tag per block of consecutive elements)
  is the same construction with a coarser key; it keeps D14 if the block is defined by the
  graph. Where: `synthesis.md` § 2 option A.
- "Revert a bad sub-round" is a cheap keep-best rule at sub-round grain; it needs the exact
  objective change, which our integer sums give. Where: m4-12 S8 (oscillation).

**Safe claims and do-not-claim.** Safe: "Mt-KaHyPar splits elements into sub-rounds with per-element tags from 256 thread-independent chunks (§2)". Do not claim its 16 sub-rounds suit Leiden (m1-04 measured the opposite).

**Citation leads.** RandSort/RandDist [11 of the paper]; Mt-KaHyPar journal (TOPC 2023, arXiv 2303.17679); krause-2025-detjet.

**Decision proposed.** adopt as design reference for D14 constructions (no code reuse
needed); experiment with sub-round revert only after the afterburner A/B.

**Full read (round 2, 2026-11-30).** Whole body read. Like-for-like numbers: Mt-KaHyPar-S (same algorithms, non-deterministic)
is faster than SDet on all but 158 of 564 instances and never by more than 2× (§4.6,
Fig. 6, 64 threads); no geometric mean of the time ratio is given. Sub-rounds: Louvain
preprocessing 16, coarsening 3 (2 is best in quality but 12% slower; 1 oscillates),
refinement 5 (1 narrowly best). "The number of sub-rounds is not a trade-off": fewer
sub-rounds did not lose quality in any phase (Fig. 1). Deterministic preprocessing (a
synchronous Louvain on the bipartite representation) even **improves** quality over the
non-deterministic one (Fig. 5); the loss is in coarsening (one round, no back-out).
Floating-point community volumes are made deterministic by sorting updates by
(community, node) — our fixed-point integer adds avoid this sort. Sub-round split: 256
fixed chunks, seeded per chunk, 8-bit tags, stable counting sort. Speedups 28.7 (geo
mean) on 64 threads. Their lesson that "16 is enough" did not transfer to our local
moving: m1-04 finding 1 measured 1.4–2.3× more work with 4–16 sub-rounds
(`lab/m1-04-det-leiden-scaling/README.md`).
