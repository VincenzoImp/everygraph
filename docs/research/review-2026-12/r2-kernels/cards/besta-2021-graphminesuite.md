---
id: besta-2021-graphminesuite
title: GraphMineSuite: Enabling High-Performance and Programmable Graph Mining Algorithms with Set Algebra
authors: Maciej Besta, Zur Vonarburg-Shmaria, Yannick Schaffner, Leonardo Schwarz, et al., Torsten Hoefler
year: 2021
venue: PVLDB 14(11)
doi: 10.14778/3476249.3476252
arxiv: 2103.03653
record: crossref:10.14778/3476249.3476252
local: /home/tux/graphlab/papers/r2-kernels/2021-besta-gms.pdf sha256:1d80d321d136967ad4dfc6710e62de07653f79a1f45499da92e22087cbe1f172
read: partial
read_parts: [§1, §4.1, §5, §6, §8] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: [aberger-2016-emptyheaded, jamshidi-2020-peregrine, shun-2015-triangles]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** A mining benchmark and a set-algebra API (union, intersect, diff, with count-only variants) over Roaring, sorted and hash sets.

**Results, with their conditions.** Not covered at this read depth.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Count-only intersection (no materialization) is the right shape for the TC/LCC inner loop.

**Safe claims and do-not-claim.** Do not cite a TC speed figure from it (none in the main text).

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
