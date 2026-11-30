---
id: mehrotra-2024-sok
title: "SoK: The Faults in our Graph Benchmarks"
authors: Puneet Mehrotra, Vaastav Anand, Daniel Margo, Milad Rezaei Hajidehi, Margo Seltzer
year: 2024
venue: arXiv preprint (manuscript submitted to ACM)
arxiv: 2404.00766
record: arxiv:2404.00766
fulltext: https://arxiv.org/pdf/2404.00766
local: /home/tux/graphlab/papers/measurement/2024-mehrotra-sok-graph-benchmarks.pdf sha256:f0934b56aa26181ce85b64884fc6b5796113831e0c2459552209f3123df72ad2
read: partial
read_parts: [abstract, §1, §2 literature study (PageRank usage, dataset use), §3.1 vertex ordering, §3.2 zero-degree vertices (Table 5, Fig. 9–10), §4 best practices (all)]
retrieved: 2026-11-30
area: r7-trust
cites: [iosup-2016-graphalytics]
cited_by: []
---
**Problem and contract.** Graph-processing papers compare systems with hidden dataset
choices. A literature study plus experiments on Galois, Gemini, Ligra and GraphChi show
which choices move results.

**Results, with their conditions.** Degree ordering ran PageRank about 40% faster than the
default ordering on Twitter-2010 (GraphChi; §3.1). Zero-degree vertices are 32%
(Twitter-2010), 37% (citPatents) and 47% (friendster: 124,836,179 vertices, 59,227,813
isolated, 65,608,366 not) of vertices (Table 5). BFS from a zero-degree root is about 10×
"faster" (§1, Fig. 9); removing zero-degree vertices from R-MAT graphs speeds up triangle
counting increasingly from scale 23 (Fig. 10). PageRank: over 55% of uses time one or a
fixed number of iterations, about 20% time to convergence, 25% do not say (§2).
Best practices (§4): Smooth Kronecker instead of R-MAT/Kronecker; dataset hashes and
DOIs; GAIL-style metrics (edges traversed, memory requests per edge, time per request);
report preprocessing and its time; **report PageRank time to convergence** (with edges
traversed); triangle counting states direction, triangle type (trust triangles
recommended) and exactness, and must not depend on ids; at least three orderings
(default, degree, reverse degree), never different orderings per system; non-zero-degree
start nodes, reported; packed graphs, with total and zero-degree counts stated.

**Limits.** Experiments on a few older systems; recommendations by the authors, not
validated by a user study.

**Takeaways for Everygraph.** m8-03's protocol rules 1–3 and 5 match §4 at the source.
Two differences: (a) SoK prefers **time to convergence** for PageRank; m8-03 rule 4 asks
for both convergence and per-iteration — keep both, but make convergence the headline
and add edges traversed (our work counters). (b) SoK adds "triangle type for directed
graphs" and "dataset DOIs": add both to rule 4 and rule 1. For our own results: ADR 0014
already makes a renumbered graph "another input"; for unique-answer kernels (triangles,
WCC, core numbers) results must not depend on ids — the m3-16 relabel relation (R1) checks
that.

**Safe claims and do-not-claim.** Safe: "vertex ordering and isolated vertices change
graph-benchmark times by large factors; Friendster as distributed has 47% isolated
vertices." Do not cite the 40% as general: one system, one graph.

**Citation leads.** GAIL (Beamer et al. IISWC 2015); Smooth Kronecker (Seshadhri et al.);
Graphalytics; Vigna on PageRank benchmarks; Besta et al. dataset diversity.

**Decision proposed.** adopt — amend m8-03 rules 1 and 4 as above.
