---
id: pygraphistry-2026
title: Graphistry Python client and GFQL
authors: Graphistry, Inc.
year: 2026
venue: software; benchmark page https://pygraphistry.readthedocs.io/en/0.60.0/gfql/benchmark_graphframes.html
code: https://github.com/graphistry/pygraphistry @ c170026735002e637607b12ff88825abddcb6470 (2026-11-25, 0.62.2, BSD-3-Clause; the visual server is closed source)
record: none (software)
read: code
read_parts: [subagent: graphistry/Engine.py:30-56, compute/gfql/call/*.py, plugins/igraph.py:430-461, plugins/cugraph.py:448-491, compute/gfql/index/build.py:1-48, registry.py:36-60, compute/hop.py, the benchmark page; our lab F2 GFQL rows (FINDINGS § F2) myself]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent; the benchmark page and the lab rows are the sources of every number.

**Problem and contract.** GFQL is a dataframe-native graph query language (with a Cypher
front end) that runs on pandas, cuDF, Dask or Polars (Engine.py:30-42). Algorithms are
delegated to igraph on CPU and cuGraph on GPU (plugins). The visual client is a hosted
GPU service.

**How it works.** Hops are joins and filters on the edge frame. An optional CSR sidecar
index (argsort, int64 offsets and positions: at least 16 B per edge per direction)
speeds hops (index/build.py:24-48), and is validated by object identity plus a cheap
fingerprint (registry.py:36-47).

**Results, with their conditions.** Benchmark page: NVIDIA GB10 "dgx-spark", 20 CPU,
about 119 GB unified memory; median of 5 after 2 warm-ups; load not timed. Orkut
(117 M edges): PageRank on CPU through igraph 170.6 s (solver 7.8 s), on GPU through
cuGraph 2.9 s (solver 0.16 s); GraphFrames 34.9 s. Friendster: CPU 2-hop 164.9 s at
over 100 GiB resident; the GPU run was killed at 1-hop and the GPU PageRank was refused by
a memory preflight that estimated 87 GB. Our lab F2 (lj, 3 threads): 1-hop 268 ms, 2-hop
1,206 ms (FINDINGS § F2).

**Memory and structure.** No budget except a GPU preflight. Engines swap behind one
dataframe interface; algorithms are thin plugin tables.

**Limits.** Dataframe joins scale poorly for iterative kernels and multi-hop queries.

**Takeaways for Everygraph.**
1. GFQL shows the cost of graph work as joins: at Friendster, 2-hop takes minutes and
   100 GiB. A positioning point for our traversal API, not a technique.
2. Index validation by identity plus fingerprint: an option for derived-view reuse,
   weaker than the freshness certificate in card `arcadedb-2026`.

**Safe claims and do-not-claim.** Safe: "GFQL did not attempt PageRank on Friendster in
its own benchmark". Do not claim speed numbers for the Graphistry visual client: none
are open.

**Citation leads.** GraphFrames (Dave et al. 2016); graphframes-rs (card
`sinchenko-2026-graphframes-rs`).

**Decision proposed.** monitor.
