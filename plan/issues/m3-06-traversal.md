---
title: BFS, shortest paths and multi-source traversal kernels
milestone: M3 · Engine and kernels
labels: type:feature, area:algorithms, P0, risk:medium, size:M, lab-evidence
---
**Scope**
- [x] Direction-optimizing BFS (lab parameters α = 15, β = 18; 22 ms on orkut, 0.34 s on Friendster) for directed and undirected graphs
- [x] Outputs: distance column, parent column, level sizes
- [x] Weighted SSSP on a per-pair cost column (the pair's smallest event cost, `docs/spec/graph-semantics.md` § 4.2; indexed by entry offset, ADR 0028) by **Δ*-stepping or ρ-stepping** (Dong, Gu, Sun, Zhang, SPAA'21) with **bucket fusion** (GraphIt, CGO'20) and Δ chosen from sampled weights by a rule that depends on the data only, never on the thread count (AdaMW's rule uses the thread count; ours must not). A fixed Δ is fragile: "Mind the Gap" (arXiv 2026) shows the optimal Δ moving by orders of magnitude between weight distributions, with mis-tuning costing up to 4.92×. Distances are unique, so only speed varies; parents by the post-pass rule of {{#m7-02-shortest-paths}} (decided 2026-11-25, `docs/research/sota-kernels.md` challenge 8). Measured on natural-weight graphs (a road graph, a weighted social graph) and uniform weights, with a Δ sweep, at 16 threads
- [x] Multi-source BFS (bit-parallel) for batches of sources — the basis for sampled centralities and diameter estimates
- [x] High-diameter graphs (roads): check the level-synchronous design does not collapse; see {{#m1-10-graph-families}}
- [x] On compressed input: degree from the entry-offset index or the traversal state, and bottom-up stops decoding at the first hit (#118: 1.20–1.52× at 16 threads, 1.78–2.04× at 1; with the entry-offset index 0.99–1.22× at 16)
- [x] Semi-external variant: bottom-up steps are scans; top-down steps need random list access with frontier prefetch
- [x] Out of core, BFS and SSSP may skip inactive lists and run in any order: the answer is the unique fixpoint of a monotone update, so the output is identical by construction (Seraph-style active-list decoding, Gem-style bound pruning; {{#m3-03-semi-external}}; `docs/research/memory-bounded-algorithms.md` addendum § F 5, added 2026-11-25). Identity with the in-RAM result is asserted in the tests — moved to {{#f2-15-frontier-out-of-core}} (audit of 2026-12-07)

**Acceptance**
- Distances equal NetworkX on the oracle graphs
- orkut BFS ≤ 30 ms at 16 threads (default storage measured 28.0 ms in #118); a road graph completes without per-level fork-join overhead dominating
- Under a memory limit below the adjacency size, BFS on Friendster completes in at most the time of three sequential reads of the graph file (in RAM it takes 0.34 s, so a ratio to in-RAM time is not a meaningful target)

**Left after PR #220 (2026-11-26).** PR #220 built `everygraph_kernels::traversal` (direction-optimizing BFS, bit-parallel multi-source BFS) and `everygraph_kernels::sssp` (Δ*-stepping); its description lists the evidence per box. Closed on 2026-11-26 on its tests and exploratory evidence (CLAUDE.md § 6). The `kernels` rows (orkut BFS time, the road graph, Friendster under a limit) come from the M3 milestone window; the BFS and SSSP gaps and the compressed bottom-up prefix decode are {{#m3-22-performance-pass}}'s; SSSP parents are {{#m7-02-shortest-paths}}'s.

**Depends on** {{#m3-01-edge-map}}
