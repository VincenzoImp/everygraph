---
id: networkx-dispatch-2026
title: "NetworkX 3.7 backend dispatching: mechanism, configuration and backend contract (code and docs)"
authors: NetworkX developers
year: 2026
venue: software (NetworkX 3.7.1rc0.dev0)
fulltext: https://networkx.org/documentation/stable/reference/backends.html (doc/reference/backends.rst in the clone)
code: https://github.com/networkx/networkx @ c220ac4fa9ee3f42ef927b8bf13fc933924ae763 (BSD-3-Clause)
read: code
read_parts: [networkx/utils/backends.py:100-200, 554-1060, 1359-1410; doc/reference/backends.rst:20-130, 290-320; doc/release/release_3.5.rst, 3.6.rst, 3.7.rst (dispatch entries); networkx/readwrite/edgelist.py:217, 342, 506; networkx/convert.py:212, 373, 478; networkx/convert_matrix.py; networkx/classes/function.py:1507-1600]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: [nxcugraph-2026]
---
**Problem and contract.** How NetworkX hands a call to another implementation. Read to
re-decide ADR 0020 and `m1-19-networkx-dispatch`; it deepens r6's
`networkx-backends-2026` card, which read the docs through a subagent.

**How it works.**
- Backends register by entry points (`networkx.backends`, `networkx.backend_info`);
  807 non-test functions carry `@nx._dispatchable` (grep count), 289 of them with
  `returns_graph=True`.
- Selection order (backends.py:621-627, 876-960): an explicit `backend=`; otherwise the
  priority list `backend_priority.classes` for `Graph.__new__` (3.6, PR #7760),
  `.generators` for functions that return graphs, `.algos` for the rest; then the
  backends of the input graphs (`__networkx_backend__`); then "networkx" only when
  `fallback_to_nx` is true or no input comes from a backend.
- Readers and constructors that return graphs are dispatchable: `read_edgelist`,
  `parse_edgelist`, `read_weighted_edgelist` (edgelist.py:217, 342, 506),
  `from_pandas_edgelist`, `from_scipy_sparse_array`, `from_numpy_array` and others
  (convert_matrix.py), `read_graphml` (graphml.py:277, 350).
- Conversion is cached in `G.__networkx_cache__` (backends.py:1373); functions marked as
  mutating clear it; a call that would mutate an input is never converted (725-810).
- **The key rule for D20** (backends.rst:72-84 and backends.py:813-1050): a backend graph
  passed to a function its backend does not implement **raises
  `NotImplementedError` by default** (`fallback_to_nx=False`). With `fallback_to_nx=True`
  it is converted to a NetworkX graph (cached) and run by NetworkX, unless the backend
  graph is "duck-type compatible" with `nx.Graph`.
- Leiden: added as a backend-only API in 3.5 (#7743), implemented in NetworkX itself in
  3.7 (`leiden_communities`, `leiden_partitions`, #8509).
- `nx.describe(G, describe_hook=…)` prints a small graph profile (function.py:1507),
  extensible by a hook.
- The docs admit limited introspection: no answer yet to "where was time spent,
  including conversions" or "what is in the cache" (backends.rst:290-310).

**Results, with their conditions.** No measurements here.

**Limits.** Read at a development commit after 3.7; behaviour may change in 3.8.

**Takeaways for Everygraph.**
- ADR 0020's "what would change our mind" has partly fired: with
  `backend_priority.generators=["everygraph"]`, `nx.read_edgelist(path)` and
  `nx.from_pandas_edgelist(df)` can return an Everygraph-backed graph and never build an
  `nx.Graph`. But every later call the backend lacks raises, or (with `fallback_to_nx`)
  converts the whole graph back into Python objects, the O(m) cost D20 avoided. The
  conversion has moved, not vanished. The m1-19 experiment must measure a realistic
  script with at least one unimplemented call.
- The way out that nx-cugraph found (`nxcugraph-2026`): a backend graph class that
  subclasses `nx.Graph` and builds the Python dicts only when NetworkX code touches
  them. Then unimplemented functions run on the reified graph without a configuration
  change. Cost: memory of the dicts when it happens; correctness of lazy reification.
- Coverage drives value: with raise-by-default, a backend that covers 60 of 807
  functions fails most scripts unless it subclasses `nx.Graph`. Rank the first functions
  by recorded use (`meurer-2023-arrayapi` method).
- `nx.describe` is a profile precedent for `m6-09-api-gaps` (with a hook for extension).

**Safe claims and do-not-claim.** Safe: "since NetworkX 3.6, readers and `nx.Graph(...)`
can return backend graphs; a backend graph raises on unimplemented functions unless
`fallback_to_nx` is set". Do not claim the conversion cost disappears for whole scripts.

**Citation leads.** nx-cugraph compat graphs; nx-parallel; graphblas-algorithms; the
NetworkX dispatch CI matrix (#8154); NetworkX dispatch NXEP.

**Decision proposed.** experiment (m1-19 extended: a script with one unimplemented
call, and a `nx.Graph` subclass prototype).
