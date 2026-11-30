---
id: akhremtsev-2014-semiexternal
title: Semi-External and External Memory Graph Partitioning and Clustering
authors: Yaroslav Akhremtsev, Peter Sanders, Christian Schulz
year: 2014 (ALENEX 2015)
venue: ALENEX 2015 (arXiv 2014)
doi: 10.1137/1.9781611973754.4
arxiv: 1404.4887
fulltext: https://arxiv.org/abs/1404.4887
local: /home/tux/graphlab/papers/communities/2014-akhremtsev-semiexternal.pdf sha256:78f447d02bbde344e944730331fc8884c05ef6e13fedfbc56eb8d281cdf58bf9
code: none read
read: full
read_parts: [whole body: §1–§7, Appendices A–C, Tables 1–3, Figs. 1–5]
retrieved: 2026-11-30
record: openalex W293820751
cites: []
cited_by: [chhabra-2025-clustre]
area: r3-communities
---
**Problem and contract.** Size-constrained label propagation (for multilevel partitioning
and clustering) when the edges do not fit in RAM. Semi-external: O(n) state in RAM.
External: nothing of size n in RAM.

**How it works.** Semi-external LP (§4.1): cluster ids and sizes in RAM; one iteration
reads the edge array once, Scan(|E|) I/Os. Parallel version: **a disk block of edges is
split into equal ranges, threads compute moves for their range, and the moves of the block
are then applied sequentially** (to keep size constraints exact). So the disk block is a
synchronous sub-round, and the blocks are visited in storage order. External LP uses time-
forward processing with two external priority queues (Sort(|E|) per iteration). The
colouring variant (§4.2) processes colour classes (independent sets) as buckets of tuples,
Sort(|E|) per iteration.

**Results, with their conditions.** Not re-read for this card (the earlier review read the
results: no modularity against in-RAM at Friendster scale).

**Limits.** Label propagation, not modularity local moving. The block boundaries are disk
blocks (bytes), so the result depends on the block size and the encoding; determinism
across thread counts is not discussed.

**Takeaways for Everygraph.**
- It is the closest published precedent for "a sub-round is a contiguous piece of storage,
  read once per sweep". Where: the design note (`synthesis.md` § 2), option A.
- For D14 the block must be defined by the graph, not by bytes: a run of consecutive nodes
  with about E adjacency entries (prefix sums of degrees), so every source and codec gives
  the same blocks. Cost: none extra. Risk: neighbours inside one block decide together.
- The cheapest test is the one in `synthesis.md` § 5 (E1).

**Safe claims and do-not-claim.** Safe: "semi-external LP costs one scan of the edges per iteration; the parallel version batches a disk block (§4.1)". Do not claim it is deterministic or that it evaluates modularity quality at scale.

**Citation leads.** KaHIP external-memory follow-ups; Akhremtsev's thesis (2019); buffered streaming partitioners (HeiStream, BuffCut); time-forward processing.

**Decision proposed.** experiment (as the I/O shape of option A), not as an algorithm.

**Full read (round 2, 2026-11-30).** Whole body and appendices read. The parallel semi-external LP (§4.1) splits each 1 MB
disk block into equal ranges, threads compute moves for their range, and the moves are
**stored and then applied sequentially at the end of the block** (to keep cluster sizes
exact). So decisions inside a block are synchronous against the state at the block's
start, and blocks follow one another in storage order: a Jacobi-inside, Gauss–Seidel-
across schedule. It is option A of the synthesis with sub-rounds = consecutive blocks in
storage order. It is not deterministic as written (thread ranges and sequential approval
depend on thread count) but becomes so with a fixed block and a fixed approval order
[I]. External LP uses time-forward processing (Sort(|E|) per round); the colouring-based
bucket algorithm is slower (20-byte tuples). Results: one run each; semi-external
partitioning cuts about 1% more edges than KaHIP on average, worst 9%; 16 threads
approach the I/O bound on uk-2007. Modularity in semi-external memory is named as future
work, not done. TeraPart (salwasser-2024-terapart Table IV) later measured this
algorithm as about 10× slower than in-RAM compressed TeraPart on equivalent hardware.
