---
id: bonald-2020-sknetwork
title: "Scikit-network: Graph Analysis in Python"
authors: Thomas Bonald, Nathan de Lara, Quentin Lutz, Bertrand Charpentier
year: 2020
venue: Journal of Machine Learning Research (2020; arXiv 2009.07660)
arxiv: 2009.07660
fulltext: https://arxiv.org/pdf/2009.07660
local: /home/tux/graphlab/papers/r12-interfaces/2020-bonald-sknetwork.pdf sha256:c58c76a4638e57e414644d3159758bf242295e0f450e42c742f29e6873fb89a0
code: https://github.com/sknetwork-team/scikit-network @ f8f9dfcde8339e6f4562c6553509bf6e01076865 (BSD); sknetwork/base.py:10-65, sknetwork/ranking/pagerank.py:19-74
read: full
read_parts: [§1-5, Tables 1-3]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2009.07660
cites: [buitinck-2013-sklearn]
cited_by: []
---
**Problem and contract.** A graph library with the scikit-learn API: the graph is a SciPy
CSR adjacency matrix, algorithms are estimator classes with `fit`, `predict`,
`transform`, results are NumPy arrays.

**How it works.** No graph class at all: the input is a sparse matrix (§1). Modules by
task: data, clustering, hierarchy, embedding, ranking, classification, connectivity,
visualization (SVG) (§2). Dependencies limited to NumPy and SciPy; Cython and wheels by
cibuildwheel (§3-4). "The number of object types is kept to a minimum" (§3). In the code,
`PageRank().fit(adjacency)` stores `values_` (pagerank.py:71).

**Results, with their conditions.** Orkut (3.07 M nodes, 117 M edges), Threadripper
1950X, 32 GB: PageRank 48 s (100 iterations) vs 45 s graph-tool and 236 s igraph; load
memory 1.2 GB vs 10.4 GB graph-tool and 17.8 GB igraph; NetworkX ran out of memory
(Tables 2-3). Thread counts are not stated; iGraph's iterations differ.

**Limits.** No node identifiers: users map labels to row numbers themselves. In memory
only. The comparison does not fix threads or tolerance.

**Takeaways for Everygraph.**
- A graph library can work with no graph class and only the ecosystem's matrix type.
  The cost is that identifiers are the user's problem, which Everygraph's choice 5 (own
  ids in results) avoids. Keep `eg.from_scipy` (#84) and `to_scipy` as the bridge to
  this style. Where: m6-04, m6-05.
- CSR in SciPy is a much smaller footprint than object graphs: confirms that Python-side
  object graphs (NetworkX) are the memory wall our users hit.

**Safe claims and do-not-claim.** Safe: "scikit-network applies the scikit-learn
estimator API to graphs held as SciPy CSR matrices". Do not reuse Table 2 as a speed
ranking: threads and iterations differ.

**Citation leads.** Lutz's thesis; sknetwork's GNN module.

**Decision proposed.** monitor.
