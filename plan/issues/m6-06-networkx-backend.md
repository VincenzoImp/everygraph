---
title: NetworkX backend package with a lazy graph subclass
milestone: 0.x · Interfaces
labels: type:feature, area:python, P2, risk:medium, size:L, lab-evidence, later
---
**Goal.** NetworkX users keep their call sites and get Everygraph's kernels where we implement the call, with NetworkX's exact semantics and exceptions, and a correct (slower) path where we do not.

**Context**
- NetworkX dispatches to third-party backends. nx-cugraph, the only large one, is GPU-only and deprecated after RAPIDS 26.12, so the slot is open (r12 § 2.2).
- Since NetworkX 3.6, readers and `nx.Graph(...)` can return a backend graph. But a backend graph passed to a function the backend lacks raises by default, and with `fallback_to_nx` it is converted back into Python dicts: the conversion moves, it does not vanish (`networkx-dispatch-2026`). That fallback is a silent break of the budget (r12 § 4).
- nx-cugraph's answer: a graph class that subclasses `nx.Graph` and builds the dicts only when Python code touches them (`nxcugraph-2026`). Unimplemented functions then work, paying the conversion only on that path.
- Code written against a portable interface ran 12–25× slower than code using one library's internals (`meurer-2023-arrayapi` Fig. 2d): a backend is fast only where it implements the call, so real scripts must be measured ({{#m1-19-networkx-dispatch}}, r12 T1).
- Lab (`9f0476a5d069:lab/f2-python`, lj, shared machine): on an existing `nx.Graph`, conversion dominates (23.4 s to convert; PageRank 2.0× faster including conversion); NetworkX's own backend suite passed 59/59 with fallback, but only 18 calls ran in the backend.
- NetworkX 3.7 has a native Leiden and a `describe()` profile; a backend must raise NetworkX's exceptions (`PowerIterationFailedConvergence`, `NetworkXNoPath`) where Everygraph returns flagged results (r12 § 2.2).
- Degenerate graphs: 18 of the 25 NetworkX bugs Graph-cutting found (SIGMOD'25) are on graphs with no edges, one node, one edge, fewer than 3 nodes or a looped single node.

**Design**
- Production practice: nx-cugraph's lazy compat graph class and its dispatch entry points.
- A separate package, `nx-everygraph`, registered through the `networkx.backends` entry points.
- A graph class that subclasses `nx.Graph` (and `DiGraph`, `MultiGraph`) over an Everygraph graph. It builds NetworkX's dicts only when Python code touches them, and before it does, applies the size guard of story 7 and warns.
- Dispatched readers and constructors return this class, so scripts that load through NetworkX skip the conversion.
- The first functions are chosen by recorded use in downstream test suites (the array-API consortium's method, r12 T2), up to about 60: the list and its counts are committed with the package.
- NetworkX semantics exactly, including the lab's traps: PageRank's `tol` compared with `N·tol`, default `weight="weight"`, hashable labels (`1 == 1.0 == True`), insertion order of results, return types. NetworkX's exceptions, mapped from our flags.
- A rule in `oracle/SEMANTICS.md` for NetworkX's own bugs: follow the fixed upstream behaviour, name the version, keep a test.

**Acceptance criteria**
- [ ] NetworkX's backend test suite passes for the covered functions, and a counter shows each covered call ran in the backend.
- [ ] On every degenerate graph of the oracle, each covered function returns NetworkX's result or raises NetworkX's exception type (test).
- [ ] The metamorphic relations of {{#m3-16-metamorphic-oracle}} run through the public `nx.*` API for the covered functions.
- [ ] A script with one unimplemented call runs correctly; the reification shows in a warning and in the measured peak (test from {{#m1-19-networkx-dispatch}}'s scripts).
- [ ] A like-for-like comparison with NetworkX and, where it runs, nx-cugraph's CPU fallback: loading included and excluded, same graph and thread count, recorded in the docs with the conversion caveat next to every ratio.

**Depends on** {{#m1-19-networkx-dispatch}}, {{#f5-01-python-core}}, {{#m8-08-release}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** After 0.1 by the approved choice D5 in `design/preview/choices.md`; a separate optional package, never advertised without the conversion caveat. ADR 0020 as amended for the lazy subclass.
