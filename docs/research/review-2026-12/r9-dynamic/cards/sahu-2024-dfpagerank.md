---
id: sahu-2024-dfpagerank
title: "An Incrementally Expanding Approach for Updating PageRank on Dynamic Graphs"
authors: Subhajit Sahu
year: 2024
venue: arXiv preprint 2401.03256 ("Real-Time PageRank on Dynamic Graphs", HPDC 2023, is a different paper by Sallinen, Luo and Ripeanu: card sallinen-2023-realtimepagerank)
arxiv: 2401.03256
record: arxiv:2401.03256
fulltext: https://arxiv.org/abs/2401.03256
local: /home/tux/graphlab/papers/dynamic/2024-sahu-df-pagerank.pdf sha256:68b9c6c98aea5a4a92c22d1066227bba1d3117ee616ce4d508d2657e17d5cb22
code: https://github.com/puzzlef (not cloned)
read: partial
read_parts: [abstract, §4.1 Dynamic Frontier approach and example (Fig. 1), §5 frontier tolerance study (Fig. 3), synchronous vs asynchronous (Fig. 2)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** Update PageRank after a batch of edge updates by recomputing
only vertices reachable from changed ones, expanding the frontier while ranks move.

**How it works.** Mark the endpoints of changed edges; in each iteration recompute
marked vertices; if a vertex's rank changes by more than a frontier tolerance τ_f, mark
its out-neighbours (§4.1, Fig. 1). τ_f = τ/10^4 or τ/10^5 gives errors no higher than
static PageRank against a reference (§5, Fig. 3). Synchronous versions (two vectors,
swapped per iteration) are deterministic; the paper uses asynchronous ones because they
are faster (§5, "Synchronous vs Asynchronous").

**Results, with their conditions.** 64-core AMD EPYC 7742; 7.8×, 2.9× and 3.9× faster
than static, naive-dynamic and dynamic-traversal PageRank on random batches of
10^-7 |E| to 10^-3 |E| (abstract).

**Limits.** The result is within tolerance of a static run, not equal to it; the
frontier rule depends on float comparisons.

**Takeaways for Everygraph.** A deterministic DF PageRank is possible (synchronous,
ordered reductions), but its output still depends on the start vector and so on the
history; it can never be served for a deterministic `pagerank()` call on the new graph.
At most: an explicitly labelled `pagerank(update_from=…)` variant, keyed by its history.
The planner may use the old result as a warm start only where the contract allows a
different bit pattern, which for the default contract it does not.

**Safe claims and do-not-claim.** Safe: "DF PageRank is 7.8× faster than static PageRank
on small random batches (64-core EPYC 7742), within the same error tolerance." Do not
claim identical results.

**Citation leads.** HPDC 2023 version (missing); Bahmani et al. 2010; Ohsaka et al. 2015
(PageRank tracking).

**Decision proposed.** defer (labelled variant only, if ever).
