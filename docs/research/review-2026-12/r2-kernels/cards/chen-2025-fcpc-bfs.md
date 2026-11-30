---
id: chen-2025-fcpc-bfs
title: An Efficient Implementation of Parallel Breadth-first Search
authors: Pao-I Chen, Tsung-Wei Huang
year: 2025
venue: FCPC'25 (1st FastCode Programming Challenge, PPoPP), pp. 8–13
doi: 10.1145/3711708.3723443
record: crossref:10.1145/3711708.3723443
fulltext: ACM (CC-BY 4.0), supplied in /home/tux/graphlab/papers/found/ (found.tsv)
local: /home/tux/graphlab/papers/r2-kernels/2025-chen-fcpc-bfs.pdf sha256:667c366d2eed1fefd3590616d9b38a8a52560b036a0d4dbb135b47e9427fe459
code: Taskflow repository, benchmarks folder (not read)
read: full
read_parts: [§1–5, Alg. 1–3, Table 1]
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2012-dobfs]
cited_by: []
---
**Problem and contract.** BFS distances (no parents) on the Speedcode contest platform.

**How it works.** Direction-optimizing BFS with one switch rule: bottom-up when the list of
unvisited nodes R is shorter than |Q| × (average degree); R is built lazily at the first
bottom-up step and shrinks at each bottom-up step, so a bottom-up step scans only
unvisited nodes. Top-down claims nodes with CAS. Per-thread queues; dynamic scheduling
bottom-up, static top-down.

**Results, with their conditions.** Table 1, Speedcode (machine not stated), geomean over
8 graphs: 48.31 ms against 66.87 ms for GAP-style BD-BFS (1.38×). Social network
(4.9 M, 85.8 M): 13.57 vs 20.04 ms. Road graphs gain most (210 → 160 ms).

**Limits.** Distances only; CAS makes the visit owner schedule-dependent, so parents would
not be deterministic. Unknown machine and thread count. Contest paper, 4 pages.

**Takeaways for Everygraph.** The remainder list is a cheap idea for our bottom-up step:
scan only unvisited nodes instead of the whole bitmap. It does not change the parent
question of T5. Where: P2 as an optional arm. Cost: one list of unvisited ids (4 B per
node at the first bottom-up step).

**Safe claims and do-not-claim.** Safe: "a remainder list of unvisited nodes made a
direction-optimizing BFS 1.38× faster than the GAP-style baseline on the FCPC'25
platform." Do not claim: a parent-producing or deterministic variant.

**Citation leads.** None beyond Beamer 2012.

**Decision proposed.** monitor.
