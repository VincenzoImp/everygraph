---
id: grossman-2018-grazelle
title: Making Pull-Based Graph Processing Performant
authors: Samuel Grossman, Heiner Litz, Christos Kozyrakis
year: 2018
venue: PPoPP 2018
doi: 10.1145/3178487.3178506
record: crossref:10.1145/3178487.3178506
fulltext: https://people.ucsc.edu/~hlitz/papers/grazelle.pdf
local: /home/tux/graphlab/papers/r2-kernels/2018-grossman-grazelle.pdf sha256:cf7c9b3f232cac3cf8d87ec3b9d7dccc4e444ccb0abb56ce4213f95fdc98483e
code: https://github.com/stanford-mast/Grazelle-PPoPP18 @ 5c95c1d498a3935a6e40202c34d5f32653132c1c (BSD-3-style, Stanford)
read: full
read_parts: [§1–7, Figs. 5–11; code source/phase_edge_pull_pr.asm 1–307, execution_pr.c, main.c 75–91, phases.c 41–67, graphdata.c 990–1060] (delegated to the locality reader)
retrieved: 2026-11-30
area: r2-kernels
cites: [shun-2013-ligra]
cited_by: [zhang-2018-graphit, lakhotia-2020-gpop]
---
**Problem and contract.** Pull PageRank (f64) with a parallel inner loop, no atomics, AVX2.

**How it works.** (a) Scheduler-aware pull: the edge array is cut into fixed units of 4-edge vectors; a unit keeps a running sum, stores it when the destination changes, and writes (last destination, partial sum) to a 32 B merge record at its end; one thread merges the records in unit order (phases.c 41–67). (b) Vector-Sparse format: 64-bit edges (48-bit neighbour, a valid bit, 15 bits of the destination), lists padded to multiples of 4 (8 B per edge plus padding); gathers on the rank array, prefetch only on the edge stream.

**Results, with their conditions.** 4-socket Xeon E7-4850 v3 (56 cores, 112 threads, 1 TB). Friendster with 65.6 M vertices and 1.81 B edges (half our adjacency count). Fig. 11 (log plot, read off): about 2 s per iteration on one socket, 0.7 s on four. Up to 15.2× over Ligra's pull (uk-2007); vectorization about 2× on the edge phase (Fig. 10a); scheduler awareness up to 50× over an atomic inner loop (a weak baseline). No GAP or Galois baseline. GraphIt Table 7 measured Grazelle at 54.36 s for 20 iterations on SNAP Friendster (2 × 12 Haswell).

**Limits.** 64-bit ids and twice CSR's bytes per edge; numbers read off a log plot.

**Takeaways for Everygraph.** The format does not fit a compressed sequential stream. The merge record is a deterministic way to split one long in-list (a hub) across threads if unit boundaries are fixed by data and merged in unit order; it matters only if hub splitting becomes a problem (S3 of sota-review-2026-11).

**Safe claims and do-not-claim.** Safe: "Grazelle's pull without atomics was up to 15.2× faster than Ligra's pull on uk-2007 (4 sockets)." Do not claim it beats GAP or GraphIt: neither was a baseline, and GraphIt measured it slower on Friendster.

**Citation leads.** Wedge (arXiv 1903.07754, frontier optimization, same group); Polymer; GraphMat.

**Decision proposed.** reject the format; monitor the merge record for hub splitting.
