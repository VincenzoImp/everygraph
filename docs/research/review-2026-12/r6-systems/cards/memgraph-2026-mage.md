---
id: memgraph-2026-mage
title: Memgraph MAGE (graph algorithm library, now inside the Memgraph repository)
authors: Memgraph Ltd.
year: 2026
venue: software
code: https://github.com/memgraph/memgraph @ 38146515b156555925023735903fc312138919b7 (2026-11-23), src/mage/ (BSL 1.1 for the files read; the old memgraph/mage repository is Apache-2.0 and archived)
local: /home/tux/graphlab/scratch/competitors/memgraph-mage-files (two files fetched at that commit)
record: GitHub API (memgraph/mage archived, last push 2026-01-23; README "Merging Mage and mgcxx into memgraph/memgraph repo (November 7th, 2025)")
read: code
read_parts: [memgraph/mage README head; src/mage tree listing; leiden_community_detection_module/algorithm/leiden.cpp (grep of random and refine sections, l. 39-65, 166-280); pagerank_module/algorithm/pagerank.cpp l. 50-210]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
**Problem and contract.** The algorithm modules of Memgraph, an in-memory graph database
with Cypher. C++ modules: PageRank, betweenness, Katz, Louvain (Grappolo), Leiden,
node2vec, bridges, biconnected components, cycles, similarity, k-NN; cuGraph wrappers;
Python modules on igraph and NetworkX (tree listing).

**How it works.**
- Leiden: the node order is shuffled and refinement merges are drawn from
  `static std::mt19937 gen(std::random_device{}())` and `static std::minstd_rand
  gen(std::random_device{}())` (leiden.cpp l. 65, 268). No seed parameter in these
  lines: two runs on the same graph can differ.
- PageRank: the edge list is cut into one block per thread (`CalculateOptimalBorders`,
  l. 53-70), each thread sums its block, and blocks are merged (l. 87-120). The float
  sum order depends on the thread count.

**Results.** None read.

**Limits.** Read by grep and partial listing only. Memgraph's storage and per-query memory
limit are in `memgraph-2026-storage`.

**Takeaways for Everygraph.** Neither the Leiden nor the PageRank of Memgraph is
reproducible across runs or thread counts by construction. That supports, from one more
system, the claim that determinism across threads is rare in graph databases. Where:
README competitor table. No change.

**Safe claims and do-not-claim.** Safe: "MAGE's Leiden seeds its generators from
`std::random_device` (leiden.cpp l. 65, 268, commit 3814651)". Do not claim the whole MAGE
catalog lacks seeds: only these two files were read.

**Citation leads.** Grappolo (Lu, Halappanavar, Kalyanaraman 2015).

**Decision proposed.** monitor (landscape row).
