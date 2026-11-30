---
id: nxcugraph-2026
title: "nx-cugraph: GPU backend for NetworkX, and its NetworkX-compatible lazy graph class (code)"
authors: NVIDIA RAPIDS developers
year: 2026
venue: software (last release RAPIDS 26.12, deprecated)
code: https://github.com/rapidsai/nx-cugraph @ 70a9326a87aa3c8e11febcc5832601188fdb8716 (Apache-2.0)
read: code
read_parts: [README.md:1-125; nx_cugraph/classes/graph.py:83-307, 600-610, 905-967; nx_cugraph/interface.py:22, 59; grep count of @networkx_algorithm]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: [networkx-dispatch-2026]
cited_by: []
---
**Problem and contract.** Run NetworkX calls on the GPU with "zero code change".

**How it works.** Two graph types: `CudaGraph`, the device graph, and `nx_cugraph.Graph`,
a **subclass of `nx.Graph`** with `__networkx_backend__ = "cugraph"` (graph.py:83-86).
The compat class keeps the NetworkX dicts `_node` and `_adj` as `None` until Python code
touches them; the property getters then call `_reify_networkx()`, which converts the
device graph to host dicts (graph.py:115-130, 291-298). Setters clear the dispatch cache,
so mutation invalidates the device copy. The device graph lives in
`__networkx_cache__["backends"]["cugraph"]` and is built on demand from the host dicts
(graph.py:176-215). `NX_CUGRAPH_AUTOCONFIG=True` sets the priorities and
`use_compat_graphs` so generators return compat graphs (README:100-110;
interface.py:22, 59). 138 functions carry `@networkx_algorithm` (grep, non-test).

**Results, with their conditions.** None measured here.

**Limits.** "nx-cugraph is deprecated. RAPIDS 26.12 will be its last release"
(README:3). Linux and NVIDIA GPUs only. Lazy reification costs the full host graph the
first time any unimplemented path touches it.

**Takeaways for Everygraph.**
- The compat-class pattern solves the raise-by-default problem of NetworkX dispatch
  (`networkx-dispatch-2026`): unimplemented functions just run on the reified
  `nx.Graph`. An `nx-everygraph` built this way gives "native loading" (the graph built by
  `nx.read_edgelist` through `generators` priority) and full NetworkX coverage, with the
  conversion paid only on the slow path. Where: `m6-06-networkx-backend`, ADR 0020. Cost:
  correctness of reification and cache invalidation; memory of the dicts when it
  happens (the size guard of story 7 applies). Test: m1-19 with a script mixing
  `pagerank` (implemented) and `nx.dominating_set` (not), measuring when reification
  happens.
- The leading backend is leaving at RAPIDS 26.12; the "fast NetworkX" slot on CPU is open
  (r6). That raises the value of the backend but not its cost.

**Safe claims and do-not-claim.** Safe: "nx-cugraph's compat graph subclasses
`nx.Graph` and materializes the NetworkX dicts lazily". Do not claim it avoids
conversion for unimplemented functions: it converts then.

**Citation leads.** cuGraph migration guide; NetworkX dispatch tests with compat graphs.

**Decision proposed.** experiment (prototype the compat class in the m1-19 lab run).
