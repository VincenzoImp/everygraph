---
id: networkx-api-2026
title: "NetworkX's own API conventions: exceptions, subgraph views, convergence failures (code)"
authors: NetworkX developers
year: 2026
venue: software (NetworkX 3.7.1rc0.dev0)
code: https://github.com/networkx/networkx @ c220ac4fa9ee3f42ef927b8bf13fc933924ae763 (BSD-3-Clause)
read: code
read_parts: [networkx/exception.py:27-120; networkx/classes/graph.py:1794-1835 (subgraph docstring); networkx/classes/graphviews.py:135; networkx/algorithms/link_analysis/pagerank_alg.py:9-178, 505]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: [networkx-dispatch-2026]
---
**Problem and contract.** The conventions users bring from NetworkX, which a backend must
reproduce and Everygraph's own API deliberately differs from.

**How it works.**
- Exceptions: `NetworkXException` → `NetworkXError`, `NetworkXAlgorithmError` →
  `NetworkXUnfeasible` → `NetworkXNoPath`; `NodeNotFound`; `NetworkXNotImplemented`;
  `ExceededMaxIterations` → `PowerIterationFailedConvergence` (exception.py:27-120). None
  derives from a built-in such as `LookupError` or `ValueError`.
- `nx.pagerank` stops when the summed change is below `N * tol` (pagerank_alg.py:176,
  505) and **raises `PowerIterationFailedConvergence`** after `max_iter` (line 178).
- `G.subgraph(nodes)` returns a read-only view sharing data; the docstring itself warns
  that views "are sometimes NOT what you want" and shows copying into a new graph
  (graph.py:1823-1835); `subgraph_view(G, filter_node=, filter_edge=)` takes Python
  predicates (graphviews.py:135).

**Results, with their conditions.** None.

**Limits.** Development commit.

**Takeaways for Everygraph.**
- Everygraph returns a PageRank result with `meta["converged"] = False` rather than
  raising (api-sketch § 3.2), and a `Path` with `found = False` rather than raising
  `NetworkXNoPath` (§ 3.7). Both are better for large runs (hours of work are not
  thrown away). An `nx-everygraph` backend must still raise NetworkX's exceptions to be a
  drop-in (m6-06 "exception parity"); the conversion lives in the backend layer, not in
  the core API.
- `UnknownNode(EverygraphError, LookupError)` (api-sketch § 2.7) mixes in a built-in;
  NetworkX's `NodeNotFound` does not. A backend maps one to the other.
- NetworkX views take Python predicates evaluated per node; Everygraph's text filters
  (Choice 9) are evaluated in Rust. The predicate form is what users of NetworkX will try
  first (`horvath-2019-longtail`): the docs' "coming from NetworkX" table should show the
  text-filter equivalent of `subgraph_view(filter_edge=…)`.

**Safe claims and do-not-claim.** Safe: "NetworkX's PageRank raises when it does not
converge within max_iter". Do not claim NetworkX's views are slow without a measurement.

**Citation leads.** NetworkX backend test suite; nx-parallel exception handling.

**Decision proposed.** adopt (record the exception mapping in m6-06).
