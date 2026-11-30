---
id: zhu-2016-gemini
title: Gemini: A Computation-Centric Distributed Graph Processing System
authors: Xiaowei Zhu, Wenguang Chen, Weimin Zheng, Xiaosong Ma
year: 2016
venue: OSDI 2016
record: none (USENIX, no DOI)
fulltext: https://www.usenix.org/system/files/conference/osdi16/osdi16-zhu.pdf
local: /home/tux/graphlab/papers/r2-kernels/2016-zhu-gemini.pdf sha256:8ddf0f464795c41440d144dcc219d417212cb39cd31f8220bf0f1abbee0ac167
code: https://github.com/thu-pacman/GeminiGraph @ 170e7d36794fdcaca077f23bd0cd76e8ccab9e74 (Apache-2.0)
read: partial
read_parts: [§2, §4, §5.1, §7.1, Tables 1–3; code toolkits/pagerank.cpp, core/graph.hpp 97–214, 406–480, 1413–1450, 1693–1800] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Distributed push/pull with chunk partitioning; f64 PageRank; single-node numbers matter here.

**How it works.** Contiguous vertex chunks, split again per socket and into 64-vertex mini-chunks with work stealing. Dense mode: each socket holds a CSC of edges whose source lies in its sub-chunk; partial sums per (destination, socket) are applied with an atomic add (graph.hpp 1693–1800). The locality term of chunking is off on one machine (α = 0 at p = 1, graph.hpp:214).

**Results, with their conditions.** Table 3, twitter-2010 (41.65 M, 1.468 B), 20 iterations, one node with 2 × E5-2670 v3 (24 cores): Gemini 12.7 s, Ligra 21.2, Galois 19.3. GraphIt Table 7: Gemini 44.60 s on SNAP Friendster, 20 iterations.

**Limits.** Partial sums arrive in no fixed order: not deterministic. On one socket the scheme reduces to pull plus an extra pass.

**Takeaways for Everygraph.** The only analogue on our machine is treating the two CCDs as sockets; half of Friendster's f32 vector is still 4× the 32 MB L3, so little gain is expected (inference).

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject; monitor only if bins are ever sized per CCD.
