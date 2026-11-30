---
id: chavan-2026-parrcp
title: "Speeding-Up Graph Algorithms via Parallel Randomized Clique Partitioning"
authors: Akshar Chavan, Sanaz Rabinia, Daniel Grosu, Marco Brocanelli
year: 2026
venue: IEEE TPDS 37(12):2793–2809
doi: 10.1109/TPDS.2026.3743036
record: crossref:10.1109/TPDS.2026.3743036
fulltext: owner download (IEEE Xplore, Sapienza licence), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2026-chavan-parrcp.pdf sha256:404eebd136b80523365ae5c6c983045ae090309293ce1ecd51c77a551c7b999b
code: https://github.com/aksharc2/parallelRandomCPGC (not cloned)
read: full
read_parts: [§I–VII, Algs. 1–2, Table I, Figs. 3–13 text]
retrieved: 2026-12-01
area: r5-storage
cites: [chen-2023-compressgraph, shun-2015-ligraplus, besta-2018-compressionsurvey]
cited_by: []
---
**Problem and contract.** Lossless restructuring of a (bipartite) graph: edge-disjoint
bicliques U×W are replaced by a new vertex z with edges U–z–W, so |U|·|W| edges become
|U|+|W|. Paths are kept; downstream kernels (Dinitz matching, APSP by BFS) map u–z–w back to
(u, w). Feder–Motwani's scheme, randomised and parallelised.

**How it works.** Right-side size k̂ = δ log n / log(2n²/m̂). Pick k̂ random vertices on the
right, take all their common neighbours as the left side, remove those edges, recompute k̂,
repeat while k̂ > 1 (Alg. 1). Par-RCP extracts many cliques per round (Alg. 2), with MPI on one
node. **Input is an adjacency matrix** (Alg. 1 input), so memory is O(n²) bits.

**Results, with their conditions.** Bridges-2, 2× EPYC 7742, 256 GB, 16–128 cores.
- Graphs: synthetic bipartite G(N, p) with **density 80–98%** and up to 65 K vertices per side
  (1.05 B edges); general G(n, p) at 60–70% density, 32 K vertices; R-MAT at 3.13–6.25%
  density (16–32 K vertices); five small SuiteSparse matrices (Table I).
- Edge reduction 2.3–4.62× on dense bipartite graphs (Figs. 3–4); about 2.95 on dense general
  graphs (Fig. 10); 1.44–1.54× on the sparsest R-MAT (Fig. 13).
- Speed-up over Seq-RCP up to 28.91× at 64–128 cores; over CPGR up to 89.35× (Figs. 7–9).
- Downstream: Dinitz matching 1.59× average, 2.06× best, restructuring included (Fig. 11);
  APSP-by-BFS on SuiteSparse 90.75× average, 213.34× best (cari: 251.34 s → 1.176 s) (Fig. 12).

**Limits.** No graph sparser than 3% density and none with more than 65 K vertices per side;
real social graphs have densities near 10⁻⁶ and millions of vertices, where an n² matrix does
not fit. δ must be tuned per graph; the cliques are random (no seed discussed), so G* differs
between runs. Distances on G* need the u–z–w = one hop rule in every kernel.

**Takeaways for Everygraph.** This changes synthesis § 3: Par-RCP is not "the lead most
likely to work on social graphs". It is built and tested for dense graphs, and its input
format excludes graphs of our size. Nothing to adopt.

**Safe claims and do-not-claim.** Safe: Par-RCP reduced edges 2.3–4.6× on synthetic
bipartite graphs of 80–98% density and 1.44–1.54× on R-MAT graphs of 3–6% density (Figs. 3,
4, 13). Do not claim: any result on sparse real-world graphs; deterministic output.

**Citation leads.** Feder–Motwani (STOC'91); CPGR (Chavan et al.); VMiner (see
`yang-2025-compactrep`).

**Decision proposed.** reject (dense-graph method; O(n²) input).
