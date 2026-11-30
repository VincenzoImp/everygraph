---
id: sahu-2026-tracking
title: Efficient Tracking of Communities on Evolving Graphs with Leiden Algorithm
authors: Subhajit Sahu (author block and Crossref); the running head reads "Sahu and Banerjee"
year: 2026
venue: HPDC 2026, pp. 498–508
doi: 10.1145/3806645.3807601
record: crossref:10.1145/3806645.3807601; openalex W7168028199 (CC BY)
fulltext: owner download 2026-11-30 (ACM, CC BY 4.0); preprint arXiv 2410.15451
local: /home/tux/graphlab/papers/r3-communities/2026-sahu-tracking-hpdc.pdf sha256:75eec58b50a59fa1d3aa371ec155801a55f99cad3dfdd9ac2a9c43a9bc185426
code: https://github.com/puzzlef/leiden-communities-openmp-heuristic-dynamic (not read)
read: full
read_parts: [§1–§6, Algorithms 1–5, Figs. 1–11, Table 1]
retrieved: 2026-11-30
cites: [sahu-2024-gveleiden, traag-2019-leiden]
cited_by: []
area: r3-communities
---
**Problem and contract.** Update Leiden communities after a batch of edge insertions and
deletions faster than recomputing, keep quality, and keep community ids stable so that
a community can be followed over time. Asynchronous and parallel; not deterministic.

**How it works.**
- Three dynamic variants warm-started from the previous membership: Naive-dynamic (all
  vertices), Delta-screening, Dynamic Frontier (DF: endpoints of relevant changes, then
  neighbours of vertices that move) (§3.5, Alg. 4).
- *Refine fewer communities* (§4.2): a community is refined only when its accumulated
  weight change since its last refinement exceeds τ_re of its total weight (τ_re = 0.6
  from a sweep, Fig. 5). Several small batches thus count like one large batch.
- *Split fewer communities* (§4.3): only communities with an internal deletion or a
  vertex that left are checked for disconnection, with "subset renumbering" so that ids
  stay unique.
- *Tracking* (§4.1, Alg. 1, Fig. 1), run after each update:
  1. for each old community, a weighted Boyer–Moore majority vote over its vertices
     (weight = the vertex's weighted degree) picks one current community;
  2. each current community takes, among the old communities that voted for it, the
     one with the largest vote weight, and inherits its id;
  3. current communities with no predecessor get a new id: each thread starts at a
     random id and probes with compare-and-swap.

**Results, with their conditions.** 64-core EPYC 7742, 512 GB, 64 threads; 12 graphs
from SuiteSparse (3.07–214 M vertices, 25.4 M–3.80 B edges, unit weights); random
batches of 10^-7 to 0.1 |E|, 80% insertions, 20% deletions; baseline GVE-Leiden.
- Mean speed-ups over static Leiden: ND 3.9×, DS 4.4×, DF 6.1×; at 10^-7 |E|: 4.7×,
  7.1×, 11.6× (Fig. 8a). Lower on social and k-mer graphs.
- Modularity within 0.002 of static Leiden on average; slightly higher on social graphs,
  because static Leiden is capped at 20 iterations per pass (§5.2, Fig. 9).
- Stability test (Fig. 2): static Leiden on G0; delete a random batch; update; reinsert
  the batch (G2 = G0); update again. Match of memberships with static Leiden on G0:
  DF with tracking 84% (10^-7 |E|) down to 44% (0.1 |E|); "near-zero" without tracking.
  Tracking overhead is "minimal" (Fig. 3; no number in the text).
- Strong scaling at 10^-3 |E|: 6.1–7.4× at 32 threads, about 1.44–1.49× per doubling;
  NUMA hurts at 64 (Fig. 11).

**Limits.** In memory; random batches only (no real temporal graph); unit weights;
no run-to-run variance reported. The tracking step itself is not deterministic:
Boyer–Moore over parallel vertices gives the order-dependent candidate unless one current
community holds a strict weighted majority of the old one, and new ids depend on random
probe starts and on thread timing. The authors argue the vote is "some sequential
ordering" of votes, which is true but means the result varies with the schedule.

**Takeaways for Everygraph.**
- Stable region ids across map rebuilds (m4-06, r9-dynamic): the method is a one-pass,
  O(n) overlap match, cheaper than mutual best Jaccard (`lancichinetti-2012-consensus`,
  T18), but it is not deterministic as published. A deterministic version is easy: count
  exact overlap weights per (old, new) pair (a sort or a hash of n pairs), choose the
  heaviest with ties broken by id, and give new ids in a fixed order (for example, by the
  smallest node id in the community). This keeps T18's baseline and adds Sahu's
  weighting (overlap measured in edge weight, not node count) as an option to compare.
- The "84% to 44%" figure is now confirmed in the peer-reviewed text: an incrementally
  maintained partition is path-dependent, even with id tracking. Same consequence as in
  r9 (`sahu-2024-heuristicleiden`): history-keyed results only.
- The refinement tolerance τ_re is a cheap way to bound work per batch; it trades quality
  for speed with no guarantee, so it is not for the default deterministic Leiden.

**Safe claims and do-not-claim.** Safe: "With id tracking, dynamic-frontier Leiden kept
84% to 44% of memberships equal to static Leiden after a delete-and-reinsert cycle,
for batches of 10^-7 to 0.1 |E| (Sahu, HPDC 2026, Fig. 2)." Do not call the tracking
procedure deterministic, and do not quote its overhead as a number.

**Citation leads.** Sahu et al., "Towards Dynamic Community Detection with Leiden
Algorithm" (SCI 2025); DF-Louvain (IPDPSW 2024); Mucha et al. 2010 (multislice); HIT-Leiden;
LD-Leiden.

**Decision proposed.** defer to r9-dynamic for incremental Leiden; adopt a deterministic
overlap match (heaviest overlap, id tie-break) as the second candidate beside T18's
Jaccard baseline.
