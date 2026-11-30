---
id: tench-2022-graphzeppelin
title: "GraphZeppelin: Storage-Friendly Sketching for Connected Components on Dynamic Graph Streams"
authors: David Tench, Evan West, Victor Zhang, Michael A. Bender, Abiyaz Chowdhury, J. Ahmed Dellas, Martin Farach-Colton, Tyler Seip, Kenny Zhang
year: 2022
venue: SIGMOD 2022 (extended in ACM TODS 2024)
doi: 10.1145/3514221.3526146
arxiv: 2203.14927
record: s2 citegraph row (DOI 10.1145/3514221.3526146; arXiv 2203.14927)
fulltext: https://arxiv.org/pdf/2203.14927
local: /home/tux/graphlab/papers/r9-dynamic/2022-tench-graphzeppelin.pdf sha256:3c03269aef5f492c18374653dbad15f13a5c905f4d6084d68a6e242401aef871
code: https://github.com/GraphStreamingProject/GraphZeppelin [no licence file, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1 motivation (Fig. 1, 16 GB), contributions, §2 CubeSketch overview, failure-probability paragraphs]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen, pandey-2021-terrace]
cited_by: []
---
**Problem and contract.** Connected components of a graph given as a stream of edge
insertions and deletions, in space O(V polylog V) instead of O(E), in RAM or on SSD.

**How it works.** Each vertex keeps a linear ℓ0-sampling sketch ("CubeSketch") of its
incidence vector mod 2; an update XORs into two sketches; at query time Borůvka rounds
sample an outgoing edge per component from merged sketches (§2). Sketches are linear,
so insertions and deletions cost the same.

**Results, with their conditions.** The space crossover with Aspen and Terrace is at a
budget of 32–64 GB, on dense graphs of several hundred thousand nodes; there it is 40%
more compact than Aspen; ingest of dense streams on 2^18 nodes is 24× faster than
Terrace and 2× faster than Aspen (§1). Answers are correct with high probability, not
deterministically (failure-probability paragraphs).

**Limits.** Wins only on dense graphs; real large graphs are sparse (their own Fig. 1:
nearly all published graphs fit in 16 GB as adjacency lists). Randomized.

**Takeaways for Everygraph.** Not a fit: Everygraph's graphs are sparse and its results
are deterministic. Kept as the reference point for "memory-bounded dynamic connectivity"
— for appends only, union-find over the new events is exact, deterministic and O(V)
memory, which beats sketches on every axis Everygraph cares about.

**Safe claims and do-not-claim.** Safe: "Linear sketches handle insertions and deletions
of connectivity in O(V polylog V) space, with a failure probability (GraphZeppelin)."
Do not claim gains on sparse graphs.

**Citation leads.** Ahn–Guha–McGregor sketches; Landscape (follow-up); GraphZeppelin
TODS 2024.

**Decision proposed.** reject.
