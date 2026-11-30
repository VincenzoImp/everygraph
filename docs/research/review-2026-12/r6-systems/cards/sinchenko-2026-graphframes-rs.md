---
id: sinchenko-2026-graphframes-rs
title: "Algorithms on billion-scale graph using 10GB RAM: I love DataFusion!" (graphframes-rs)
authors: Sem Sinchenko
year: 2026
venue: blog post, 2026-07-05
fulltext: https://semyonsinchenko.github.io/ssinchenko/post/datafusion-graphs-cc-2/
code: https://github.com/SemyonSinchenko/graphframes-rs (not cloned; licence not stated on the page)
record: none (blog)
read: full
read_parts: [the whole post, via a fetch tool]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
**Problem and contract.** GraphFrames-style graph algorithms (PageRank as Pregel joins,
WCC after Bögeholz et al. arXiv 1802.09478) on Apache DataFusion, out of core through
DataFusion's spill pools, sort-merge joins and Parquet checkpoints.

**Results, with their conditions.** Two CPU cores (`AllowedCPUs=0-1`), Fedora, CPU and
disk not stated. graph500-26 (1.05 B edges): PageRank 15 iterations in about 30 min under
a 5 GB limit (4 GB DataFusion pool). twitter_mpi (1.96 B edges, 3.23 B after
symmetrizing): WCC about 41 min under 10 GB. The author reports `FairSpillPool`
deadlocks in extreme cases.

**Limits.** Two cores; join-based kernels; minutes where in-RAM engines take seconds.

**Takeaways.** The only other project found that runs billion-edge kernels under a hard
memory limit on one machine. It degrades gradually through a generic spill pool, at a
large constant cost. A capacity competitor, not a speed competitor. Reference row for the
"same budget" comparison (synthesis § 6, E-r6-4).

**Safe claims and do-not-claim.** Safe: "graphframes-rs ran WCC on twitter_mpi in about
41 minutes on two cores under 10 GB (author's blog)". Do not claim it is slow per core:
it used two cores.

**Citation leads.** Bögeholz et al. 2018 (WCC); GraphFrames (Dave et al. 2016).

**Decision proposed.** monitor; candidate reference for the capacity benchmark.
