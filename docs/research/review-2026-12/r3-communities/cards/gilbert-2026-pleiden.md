---
id: gilbert-2026-pleiden
title: pLouvain and pLeiden — GPU community detection with a parallel refinement that keeps Leiden's guarantees
authors: Gilbert, Madduri
year: 2026
venue: arXiv
arxiv: 2608.01503
fulltext: https://arxiv.org/abs/2608.01503
local: /home/tux/graphlab/papers/communities/2026-plouvain-pleiden-gpu.pdf sha256:5dfeaccc6cb78f50e6db2e83f54f4fbe24e764c583da57d239cab72a219b4bed
code: not read
read: full
read_parts: [whole body: §I–§VIII, Algorithms 1–6, Lemmas 1–2, Theorem 1, Tables I–II, Figs. 1–3]
retrieved: 2026-11-30
record: openalex W7166731789
cites: [traag-2019-leiden, krause-2025-detjet, sahu-2024-gveleiden, staudt-2016-plm]
cited_by: []
area: r3-communities
---
**Problem and contract.** Louvain and Leiden for λ-correlation clustering (modularity
included) on one GPU. pLeiden claims all of Leiden's guarantees (Theorem 1). Determinism
is not claimed.

**How it works.**
- Local moving is bulk-synchronous, with **no sub-rounds**: every candidate decides
  against the same state, then the Jet **afterburner** (Algorithm 3) re-scores each
  candidate v as if every adjacent candidate u with a better rank had moved (four cases on
  C and D), and keeps v only if the new gain is ≥ 0. Rank = gain, ties by a hash.
- pLeidenR, the refinement (§V, Algorithm 6): each vertex picks one random admissible
  edge inside its constraint cluster (a forest after keeping only edges toward a lower
  random rank), trees are found by pointer jumping, the vertices of a tree are sorted by
  rank, and the longest prefix that stays well connected is committed with two prefix
  sums. Lemma 1–2: pLeidenR can produce a clustering if and only if sequential LeidenR can.
- The stricter afterburner of §V considers all prior vertices, not only adjacent ones;
  it is needed for the per-iteration guarantees.

**Results, with their conditions.** B200 GPU; CPU competitors on a Ryzen 9 9950X3D at 32
threads; 57 graphs, symmetrized, unit weights, largest component only (§VI-B–C). Earlier
review: without the afterburner, Q falls by 0.41 on average (Table II). Absolute lj and
orkut modularity of pLouvain are not stated in the text read.

**Limits.** GPU design; memory model is "everything in VRAM". No determinism claim; no
out-of-core path. The afterburner sees only adjacent interactions (stated by the authors).

**Takeaways for Everygraph.**
- **pLeidenR is the refinement with the best I/O shape we found.** By our reading it needs
  two passes over the level-0 lists in any order (choose one edge per vertex; then the
  weight of each vertex to the lower-ranked members of its tree), plus O(n) state in RAM
  (tree parent, rank, cluster). With seeded hashes for the choices it is deterministic
  for any thread count and any visiting order. Today's deterministic refinement re-reads
  each 4 KiB frame about 20 times per pass out of core (ADR 0029, and the model in
  `synthesis.md` § 1). Where: m4-04 (#60), m4-12 S8. Cost: about 300–500 lines (earlier
  estimate), proof obligations, a quality A/B against greedy refinement.
- Bulk-synchronous local moving with the afterburner is the extreme form of option C in
  `synthesis.md` § 2: two storage-order scans per sweep. Quality risk is high on a CPU
  (m1-04: fewer sub-rounds raised work 1.4–2.3× and capped coarse levels).
- Cheapest test: the pLeidenR lab prototype on lj and orkut in RAM (Q, refined community
  count, hash at 1/4/16 threads), then bytes read on Friendster at 8 GiB.

**Safe claims and do-not-claim.** Safe: "pLeidenR has the same support as sequential LeidenR, so Leiden's guarantees hold (Theorem 1)"; "without the afterburner pLouvain loses 0.41 Q on average (Table II, B200)". Do not claim pLeiden is deterministic (not claimed) or that its quality transfers to CPU synchronous sweeps.

**Citation leads.** Jet (Gilbert et al. 2024, GPU partitioner); ν-Louvain; GALA; cuGraph Leiden; Leiden's Appendix proofs; pLeiden+ uncoarsening.

**Decision proposed.** experiment (pLeidenR as the out-of-core refinement); monitor the
bulk-synchronous local move.

**Full read (round 2, 2026-11-30).** Whole body read (§I–§VIII, Tables I–II, Figs. 1–3). New facts beyond the earlier parts:
(1) **Uncoarsening (Louvain+) is the largest quality lever in the paper**: local moving
again on each level while projecting back raises modularity by 0.0127 on average for
+29% time, more than the gap between pLouvain and the next competitor; doubling the
coarsening passes instead gives 0.0082 less for +16% (Table II). pLeiden without
uncoarsening is mid-pack in modularity; pLeiden+ (with it) beats every competitor on
56 of 57 graphs. (2) Symmetry breaking matters: with none, 41% slower and much worse;
MLH instead of the afterburner loses about a fifth of the lead; 80% of the afterburner's
benefit comes from the temperature (accepting slightly negative moves). (3) pLeidenR is
13.8% of pLeiden's time; Leiden processes 29.1% more edges than Louvain because it
coarsens more slowly. (4) Their synchronous runs vary little: modularity sd 0.0002
across seeds. (5) NetworKit Leiden locks whole clusters (no speedup past 32 threads) and
its refinement lacks the random join, so it loses the asymptotic guarantees; GVE-Leiden's
refinement has races that can violate them. Test set includes lj, orkut, roadUSA,
europeOsm, uk-2002, arabic-2005 (largest connected component, unit weights). Determinism
is not claimed by the authors.
