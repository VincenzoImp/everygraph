---
id: igraph-2026
title: igraph C core and python-igraph 1.0
authors: Gábor Csárdi, Tamás Nepusz, Szabolcs Horvát, Vincent Traag, Fabio Zanini, Daniel Noom, and others
year: 2026
venue: software; arXiv 2311.10260 (igraph paper, 2023)
arxiv: 2311.10260
code: https://github.com/igraph/igraph @ 2370eb8f310e55967cc14f658ab289edf0485c43 (2026-11-30, GPL-2.0)
record: arXiv:2311.10260
read: code
read_parts: [subagent: include/igraph_datatype.h:80-116, igraph_types.h:45-54, function lists of include/igraph_*.h, src/random/random.c:84-95, doc/threading.xxml:25-40, OpenMP grep; python-igraph src/_igraph/random.c]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent; the paper itself is not read (queue: pending).

**Problem and contract.** A C library with R, Python and Mathematica front ends.
Single-threaded by design (OpenMP only in vendored PRPACK), thread-safe with one RNG per
thread. In RAM.

**How it works.** Indexed edge list: `from`, `to`, `oi`, `ii` (int64 each, |E| long) plus
`os`, `is` (|V| + 1) (igraph_datatype.h:105-116): 32 B per edge, an undirected edge once.
The widest community catalog of the libraries read: Leiden, Louvain, Infomap, walktrap,
spinglass, edge betweenness, fast greedy, leading eigenvector, label propagation, fluid,
optimal modularity, Voronoi. Layouts: FR, KK, DrL, LGL, GEM, UMAP, Sugiyama and others.

**Determinism.** Reproducible with a seed, by being single-threaded (random.c:86-94);
python-igraph uses Python's `random`.

**Results.** Ours, official, orkut, 1 thread: BFS 1.82 s at 7.13 GiB, WCC 0.07 s,
k-core 3.77 s (reference results file). igraph's WCC at 1 thread beat ours at 1 thread
(0.126 s) on that run; the case is one graph, one kernel.

**Takeaways.** igraph defines the breadth users expect in communities and layouts (r3,
r4). Its 32 B per edge and one thread make it a small-graph competitor. The arXiv paper's
claim of 3.2 billion edges built in 4 minutes on one core (search summary) is unchecked.

**Safe claims and do-not-claim.** Safe: "igraph's kernels are single-threaded". Do not
claim we beat igraph on WCC: on orkut at one thread it was faster.

**Citation leads.** arXiv 2311.10260 and its citers.

**Decision proposed.** monitor; read the paper (queue).
