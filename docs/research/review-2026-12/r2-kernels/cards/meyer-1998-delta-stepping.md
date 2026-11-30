---
id: meyer-1998-delta-stepping
title: Δ-Stepping: A Parallel Single Source Shortest Path Algorithm (ESA'98); journal: Δ-stepping: a parallelizable shortest path algorithm (J. Algorithms 49(1), 2003)
authors: Ulrich Meyer, Peter Sanders
year: 1998 (journal 2003)
venue: ESA 1998, LNCS 1461; Journal of Algorithms 2003
doi: 10.1007/3-540-68530-8_33 (journal 10.1016/S0196-6774(03)00076-2)
record: crossref:10.1007/3-540-68530-8_33
fulltext: https://ae.iti.kit.edu/documents/people/sanders/papers/wmain.pdf (author copy)
local: /home/tux/graphlab/papers/r2-kernels/1998-meyer-deltastepping-esa.pdf sha256:f83f7052b2d714236e3c52817a4ad233364dd00f01954704ee7074bb970a1f99; /home/tux/graphlab/papers/r2-kernels/2000-meyer-sssp-arbitrary.pdf sha256:4aaa0d7fbdab300872f1cb5ed6a9a8103572e25eef43adc2d8941b4864402ef7
read: full
read_parts: [ESA'98 §1–7, Fig. 1; Euro-Par'00 §4] (delegated; journal not read)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [dong-2021-rho-stepping, zhang-2020-ordered-graphit, nguyen-2013-galois]
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Buckets of width Δ; light edges (w ≤ Δ) relaxed repeatedly while the current bucket refills; heavy edges once per bucket; arbitrary order inside a phase with atomic relaxations.

**Results, with their conditions.** Δ = Θ(1/d) for random weights gives O(dn) work and O(log² n / log log n) phases on random graphs; Paragon, 16 PEs: speed-up 9.2. §7 already proposes deleting a fraction of the queue per phase (the ancestor of ρ-stepping). Euro-Par'00 §4: a safe Δ by doubling until the number of Δ-paths reaches about m.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** The light/heavy split saves work if our kernel lacks it; it needs adjacency sorted by weight or a split index per vertex. Cite this as the source of Δ*.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** monitor.
