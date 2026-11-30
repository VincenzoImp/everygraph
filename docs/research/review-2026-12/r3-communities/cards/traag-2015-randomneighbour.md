---
id: traag-2015-randomneighbour
title: "Faster unfolding of communities: speeding up the Louvain algorithm"
authors: V. A. Traag
year: 2015
venue: Physical Review E 92:032801
doi: 10.1103/PhysRevE.92.032801
arxiv: 1503.01322
fulltext: https://arxiv.org/pdf/1503.01322
local: /home/tux/graphlab/papers/r3-communities/2015-ozaki-faster-unfolding.pdf sha256:fcf1a1e77359c15dee154aa86e456db8a2b6701b443f261e555d77dba85f1931
code: louvain-igraph (not read)
read: full
read_parts: [whole paper: §I–§V, Algorithms 1–2, Figs. 1–5, Table I, Appendix A]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-algorithms.tsv)
cites: [traag-2013-significant-scales, fortunato-2007-resolution]
cited_by: []
area: r3-communities
---
**Problem and contract.** Louvain spends about 95% of its time evaluating ΔH over every neighbouring community.

**How it works.** Evaluate only the community of one random neighbour (probability proportional to the links into it), move if ΔH > 0.

**Results, with their conditions.** Clique of n_c nodes: O(n_c log n_c) evaluations instead of O(n_c²) (Fig. 1, Appendix A, a lower bound that matches simulation); overall O(n log⟨k⟩) vs O(m) on clear structure. Benchmarks with n = 10^4–10^7: 2–3× faster for modularity, quality ratio ≈ 1; for significance and surprise the gain shrinks or reverses at µ = 0.8. Six real graphs (≤ 7.6 M edges): up to > 10× on web-BerkStan, none on web-Google. Weighted sampling adds nothing measurable. Sequential CPU time.

**Limits.** Sequential; quality reported as ratios of H, not seed spreads; no graph above 7.6 M edges.

**Takeaways for Everygraph.** It cuts the evaluation work, not the adjacency reads: ΔH for the sampled community still needs the node's weight into it, which needs a scan of its list unless cached, so out of core it saves CPU, not bytes [I]. It changes results, so in the deterministic mode it would be a seeded schedule change (D14 holds). Low priority beside block-granular schedules.

**Safe claims and do-not-claim.** Safe: "random-neighbour moves made sequential Louvain 2–3× faster on benchmarks at nearly equal modularity". Do not claim a gain for I/O or for parallel runs.

**Citation leads.** leidenalg (uses it in refinement and as an option); Waltman–van Eck SLM 2013.

**Decision proposed.** monitor.
