---
id: meyer-1998-delta-stepping
title: Δ-Stepping: A Parallel Single Source Shortest Path Algorithm (ESA'98); journal: Δ-stepping: a parallelizable shortest path algorithm (J. Algorithms 49(1), 2003)
authors: Ulrich Meyer, Peter Sanders
year: 1998 (journal 2003)
venue: ESA 1998, LNCS 1461; Journal of Algorithms 49(1):114–152, 2003
doi: 10.1007/3-540-68530-8_33 (journal 10.1016/S0196-6774(03)00076-2)
record: crossref:10.1007/3-540-68530-8_33
fulltext: https://ae.iti.kit.edu/documents/people/sanders/papers/wmain.pdf (author copy, ESA); journal: owner download, 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/1998-meyer-deltastepping-esa.pdf sha256:f83f7052b2d714236e3c52817a4ad233364dd00f01954704ee7074bb970a1f99; /home/tux/graphlab/papers/r2-kernels/2000-meyer-sssp-arbitrary.pdf sha256:4aaa0d7fbdab300872f1cb5ed6a9a8103572e25eef43adc2d8941b4864402ef7; /home/tux/graphlab/papers/r2-kernels/2003-meyer-deltastepping-jalg.pdf sha256:ee1312e0478be6b215f8dac99c82e9aa2299c4c002a810439a884c42ec5bafb8
read: full
read_parts: [ESA'98 §1–7, Fig. 1; Euro-Par'00 §4 (delegated, earlier round); journal §1–2, §6–7, §9–10 read in full, §3–5 and §8 (proofs, PRAM load balancing, distributed memory) read for statements only]
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: [dong-2021-rho-stepping, zhang-2020-ordered-graphit, nguyen-2013-galois]
---
**Problem and contract.** SSSP with non-negative weights, work-efficient and parallel for
a large class of graphs.

**How it works.** Buckets of width Δ; a phase removes the whole first non-empty bucket
and relaxes its light edges (w ≤ Δ); nodes may re-enter the bucket; heavy edges are
relaxed once when the bucket stays empty (Fig. 1). Cyclic reuse needs only
⌈max w / Δ⌉ + 1 buckets. Relaxations inside a phase may run in any order if each is
atomic.

**Results, with their conditions.**
- Analysis: sequential work O(n + m + n_Δ + m_Δ + L/Δ), where n_Δ, m_Δ count node pairs
  joined by paths of weight ≤ Δ; with uniform random weights and Δ = Θ(1/d) this is
  O(n + m + d·L) on average (§ 1.2).
- **No fixed Δ is good for every graph** (§ 2.1, Fig. 2): an O(n)-edge input forces
  either Ω(n) phases or Θ(n^1.5) operations.
- Choosing Δ for arbitrary weights (§ 7): double Δ from the smallest weight until the
  work of exploring Δ-paths exceeds α(n + m); with adjacency lists **blocked by weight
  class** [2^j·Δ0, 2^(j+1)·Δ0), this costs O(n + m) in total (Theorem 20).
- Shortcuts (§ 6): add an edge for every shortest path of weight ≤ Δ; then each bucket
  needs O(1) phases.
- Experiments (§ 9): random graphs, Δ = 4/d: never more than 5 ln n phases and at most
  0.25 n re-insertions (10^3–10^6 nodes). Intel Paragon, 16 PEs, n = 2^19, d = 3: speed-up
  9.2 over sequential Δ-stepping, which was 3.1× faster than an optimized Dijkstra
  (d = 32: 7.5 and 1.8×). **Footnote 12: that implementation did not split light and
  heavy edges.** Deleting a fraction of the queue per phase worked as well on random
  graphs; on road maps up to 157,457 nodes, |R| = Θ(|Q|^(3/4)) gave 1,178 phases and at
  most 0.2 n re-insertions.

**Limits.** Average-case theory under random weights; the experiments are small and from
1998–2003 hardware; the light/heavy split was not measured.

**Takeaways for Everygraph.**
- **Corrected:** the earlier version of this card said the light/heavy split "saves work
  if our kernel lacks it". The journal's own implementation did without it (footnote 12),
  and no measurement in this paper shows its gain. Our `sssp.rs` (Δ*-stepping with bucket
  fusion) has no split; treat the split as an untested arm of P7, not as a known gain.
- If the split is tried, Theorem 20's layout (adjacency blocked by weight class, powers
  of two of the smallest weight) gives it for every Δ = 2^k·Δ0 without a split index per
  node. Cost: one sort of each list by weight class at build time.
- Supports T9: a fixed Δ is fragile by construction (§ 2.1, Fig. 2), which is why the
  data-only default (AdaMW's median weight / mean degree, in `sssp.rs`) and natural-weight
  benchmarks matter. The paper's own remedy (doubling Δ while counting Δ-path work) is a
  second data-only rule P7 could compare.
- Cite this as the source of Δ-stepping and of ρ-stepping's idea (§ 9, delete a fraction
  of the queue).

**Safe claims and do-not-claim.** Safe: "for random weights and Δ = Θ(1/d), Δ-stepping
does linear average work (Meyer and Sanders 2003)"; "no single Δ is good for all graphs
(§ 2.1)". Do not claim a measured gain for the light/heavy split from this paper.

**Citation leads.** Δ*-stepping and ρ-stepping (Dong et al. SPAA'21); GraphIt bucket
fusion; Meyer 2001/2003 linear average-time SSSP with bucket splitting; Wasp (2025).

**Decision proposed.** monitor; P7 may add the light/heavy split and the doubling rule as
arms.
