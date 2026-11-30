---
id: networkit-2026-algorithm-base
title: NetworKit Algorithm and Centrality base classes, module layout and Cython bindings
authors: NetworKit contributors
year: 2026
venue: software
code: https://github.com/networkit/networkit @ 0c622017978899c9e8dfc052ee16ae62d935990d (MIT)
record: https://github.com/networkit/networkit @ 0c622017; paper Crossref doi:10.1017/nws.2016.20, arXiv:1403.3005
read: code
read_parts: [include/networkit/base/Algorithm.hpp:9-40, include/networkit/centrality/Centrality.hpp:18-126, networkit/cpp/centrality/Centrality.cpp:22-60, networkit/base.pyx:21-60, networkit/base.pxd:6-10, networkit/centrality.pyx:40-46, 2599-2649, include/networkit/centrality/ForestCentrality.hpp:21-31]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Read by a helper agent of this area; the coordinator of the area checked `Algorithm.hpp:9-35` (`hasRun`, `run()`, `assureFinished()`).

**Problem and contract.** An algorithm subclasses `Algorithm`, implements `run()` and sets
`hasRun` (`Algorithm.hpp:9-20`); `assureFinished()` throws if `run()` was not called
(`:27-35`). Inputs go to the constructor; results come from accessors after `run()`.

**How it works.** `Centrality` stores score vectors and gives `scores()`, `ranking()`,
`score(v)`, `maximum()`, `centralization()` (`Centrality.hpp:47-120`). 34 module
directories under `networkit/cpp/`; public headers in `include/networkit/<module>/`;
tests beside each module. Registration is one CMake source line. Python bindings are
hand-written Cython, one `.pyx` per module; `run()` releases the GIL (`base.pyx:46-50`).
The result type is per class: scores, a `Partition`, a tree.

**Results, with their conditions.** About 94 headers derive from `Algorithm` or
`Centrality` (grep). Commit `1c4cfa1e` (ForestCentrality): implementation 261 lines,
registration 1 CMake line, tests 55, bindings 52. Commit `48c53920` (Steiner tree,
2026-11): 361, 1, 382, 80. Commit `710b0d0a` (a new module): 1,177 implementation,
1,569 tests, bindings deferred. The binding tail is 20–30% of the implementation, by
hand, for every algorithm.

**Limits.** Stateful `run()`; some classes refuse a second run (`ForestCentrality.hpp:
21`). No memory or time metadata, no registry, so names and parameters cannot be
enumerated. Templating on the graph type arrived late (commits 5d602e69, 1a7860c2,
7b74f6af).

**Takeaways for Everygraph.**
- Put derived helpers (ranking, top-k, maximum) on the shared per-node-column result
  type, once, not on each operation.
- Reject the stateful object model; keep `run(source, parameters) -> result`.
- Generate bindings from a registry's parameter schema; NetworKit's 50–80 hand-written
  Cython lines per algorithm are the tail to avoid.

**Safe claims and do-not-claim.** Safe: "NetworKit algorithms follow
constructor–run–accessor with a hasRun guard; each needs about 50–80 hand-written Cython
lines (1c4cfa1e, 48c53920)." Do not claim that NetworKit has a registry or a planner.

**Citation leads.** Staudt, Sazonovs, Meyerhenke, Network Science 2016
(doi:10.1017/nws.2016.20); NetworKit templating pull requests #1449, #1571, #1584.

**Decision proposed.** adopt the result helpers on a typed result; reject the object
model and hand-written bindings.
