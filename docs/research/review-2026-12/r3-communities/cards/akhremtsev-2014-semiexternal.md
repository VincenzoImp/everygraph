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
read: partial
read_parts: [abstract, §2 computational models, §4.1 semi-external and external LP, §4.2 colouring-based clustering, Fig. 1]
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
