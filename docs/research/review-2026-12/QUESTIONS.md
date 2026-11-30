# Review of 2026-12: the owner's questions

These questions come from the owner's requests of 2026-11-28 and 2026-11-30. Each area
answers the ones that apply to it, with evidence or a stated reason why it cannot.

## Goals

- Is Everygraph competitive with the best specialized implementation of each operation it
  supports? Where is it level, where ahead, where behind, and why?
- Does it avoid useless work? Do not only read the same data faster: skip reading it
  when that is provably allowed.
- Does it use the resources it is given well, from a laptop with a few GB to a server
  with terabytes and hundreds of cores? Any budget gets the best strategy, and there are
  no avoidable performance cliffs (for example a large slowdown at 63 GiB that vanishes
  at 64 GiB).
- Is the whole workflow efficient, complete and accessible: import, inspect, analyze,
  query, map, compare, share and reproduce?
- Does it keep its guarantees: correctness, safety, reliability, reproducibility,
  portability?
- Does every piece of complexity have a measurable benefit?

## The engine

- One adaptive engine, or several engines with separate code? What does it cost to keep
  one contract per algorithm with several physical strategies?
- Which shared primitives make adding an algorithm cheap without losing speed?
- Memory arbitration between the holders of memory, run-time adaptation, and their
  limits under the determinism contract.
- What separates semi-external from fully external, and what blocks the fully external
  regime for each kernel?
- Running directly on external representations (Arrow CSR, Icebug, GraphAr, LadybugDB,
  DuckDB) without importing.
- Derived representations: when they pay for themselves, and how the planner chooses them.
- Scan sharing and operator fusion, where they help.
- Determinism at least cost, without weakening the contract.

## Algorithms

- The catalog against NetworkX, NetworKit, igraph, graph-tool, Neo4j GDS, cuGraph,
  LAGraph and the others: which gaps matter, in which order, exact or approximate, at
  which scales?
- A capability sheet per algorithm: semantics, input, output, exact or approximate,
  regimes, state, parallelism, determinism, complexity, references, validation, and
  visual uses. Can the planner read it, so the same facts are not written twice?
- Extensibility: native algorithms, compositions, external libraries, interop and
  fallbacks. No silent fallback that breaks the budget.

## Maps and visual analytics

- Is the map pipeline efficient end to end, and does it complete under 16 GiB?
- Honest maps: graphs with weak communities, null models, statistical soundness.
- Representations beyond the map: node-link views of selections, matrices, hierarchy
  views, flows, statistical charts, timelines, geographic views and tables. For each:
  what question it answers, what it hides, and how it scales.
- Coordinated multiple views, the selection model, results as first-class data,
  comparison of results, and progressive analytics.
- Static, live and intermediate (WASM) modes; rendering stack and its fallbacks.
- What `.egmap` must decide before its freeze.

## Plan and releases

- If the whole plan were finished, which capabilities and advantages would still be
  missing?
- Which decisions must come before 0.1 to avoid rework: formats, id semantics, the
  determinism contract, the `Source` trait, the state abstraction, the planner, the
  result model, the selection model, the public API?
- What is essential for 0.1, what goes to 0.2 and later, and what is long-term research?
- How should the milestones be organized, including the split of M9?
- Graphalytics is a goal beside 0.1, not a gate: check that choice explicitly.
- Which issues should be dropped, merged, simplified or deferred?
- How do the research, the experiments and the implementation each close: an issue of
  research may end with "not worth it"?
