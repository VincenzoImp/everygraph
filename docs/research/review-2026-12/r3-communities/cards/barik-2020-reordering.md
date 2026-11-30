---
id: barik-2020-reordering
title: Vertex Reordering for Real-World Graphs and Applications: An Empirical Evaluation
authors: Reet Barik, Marco Minutoli, Mahantesh Halappanavar, Nathan R. Tallent, Ananth Kalyanaraman
year: 2020
venue: IISWC 2020
doi: 10.1109/IISWC50251.2020.00031
fulltext: https://eecs.wsu.edu/~ananth/papers/Barik_IISWC20.pdf (author copy)
local: /home/tux/graphlab/papers/r3-communities/2020-barik-reordering.pdf sha256:506e42f98203c156b62d99b9797e4b7bcab6d8ae1e21a0abba80dbea6620538a
code: none read
read: partial
read_parts: [abstract, §I, §III orderings list, §VI-B community detection (Fig. 9 text, key observations)]
retrieved: 2026-11-30
record: openalex W3106919645
cites: []
cited_by: []
area: r3-communities
---
**Problem and contract.** How vertex orderings (RCM, degree sort, Rabbit Order, Gorder,
METIS, Grappolo-induced, ND, SlashBurn, natural, random) change the time, iterations and
quality of Louvain (Grappolo) and influence maximization. In RAM, multithreaded.

**How it works.** Each ordering relabels the input; Grappolo runs on it; first-phase metrics
are reported as heat maps (phase time, iteration time, iteration count, modularity, Work%,
work per edge), plus memory-latency counters.

**Results, with their conditions.** §VI-B: "For modularity, no ordering is clearly better,
though RCM and Natural edge the others"; the modularity spread is usually small. Phase and
iteration times: the Grappolo (community) ordering beats degree sort "at times by factors
2×–4× or more", explained better by parallel efficiency than by memory latency. Abstract:
up to 4× runtime and up to 10× iteration count differences across orderings.

**Limits.** Grappolo visits in parallel-schedule order, so the ordering changes both the
memory pattern and the visiting order; the two effects are not separated. First phase only.

**Takeaways for Everygraph.**
- Consistent with m1-09: a locality order helps time; quality moves little for Grappolo.
  Our own data disagree for async storage-order visits on input ids (lj −2.0, orkut −2.1
  points, ADR 0015), so "order does not matter for quality" does not transfer to our
  async mode. For the deterministic mode the visiting order inside a sub-round does not
  matter (frozen state), which is why it can be I/O-ordered.

**Safe claims and do-not-claim.** Safe: "orderings change Louvain run time up to 4× and
iterations up to 10× (Grappolo, their graphs)". Do not claim they leave modularity
unchanged in general: Fig. 9 is first phase only.

**Citation leads.** Rabbit Order (Arai 2016); "Locality-based graph reordering" (arXiv
2111.12281); Koohi Esfahani's locality analysis.

**Decision proposed.** monitor.
