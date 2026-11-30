---
id: igraph-2026
title: igraph C core and python-igraph 1.0
authors: Gábor Csárdi, Tamás Nepusz, Szabolcs Horvát, Vincent Traag, Fabio Zanini, Daniel Noom, and others
year: 2026
venue: software; arXiv 2311.10260 (igraph paper, 2023)
arxiv: 2311.10260
code: https://github.com/igraph/igraph @ 2370eb8f310e55967cc14f658ab289edf0485c43 (2026-11-30, GPL-2.0)
record: arXiv:2311.10260
local: /home/tux/graphlab/papers/r6-systems/antonov-2023-igraph-arXiv2311.10260.pdf sha256:34eb776d04284a47db2362be45b189cc828eeb7b44b87f2fda0230751b4c9db8
read: full
read_parts: [paper (arXiv 2311.10260 v1, Antonov et al. 2023): whole text, Fig. 1-4, Materials and Methods, read by me; code by a subagent: include/igraph_datatype.h:80-116, igraph_types.h:45-54, function lists of include/igraph_*.h, src/random/random.c:84-95, doc/threading.xxml:25-40, OpenMP grep; python-igraph src/_igraph/random.c]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Code read by a subagent; the paper read in full by me.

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
r4). Its 32 B per edge and one thread make it a small-graph competitor. The paper's scale
claim is about construction only: "constructing an undirected Bethe lattice with 3.2
billion edges took 4 minutes on a tower workstation using a single CPU core" (Fig. 1,
p. 2), on a Xeon Platinum 8160T with 512 GB (Materials and Methods). At 32 B per edge
that graph takes about 100 GB [E]. No kernel is timed at that scale. Its testing story
(CI on several architectures, address sanitizers, pixel tests of plots) is a reference
for r7.

**Safe claims and do-not-claim.** Safe: "igraph's kernels are single-threaded". Do not
claim we beat igraph on WCC: on orkut at one thread it was faster.

**Citation leads.** arXiv 2311.10260 and its citers.

**Decision proposed.** monitor.
