---
id: lagraph-2026-graph-object
title: LAGraph graph object, cached properties, Basic and Advanced API, experimental tier
authors: LAGraph contributors
year: 2026
venue: software
code: https://github.com/GraphBLAS/LAGraph @ 7543de1f310371c540c23ff5da82705aa4e94ea0 (BSD-2-Clause)
record: https://github.com/GraphBLAS/LAGraph @ 7543de1f; paper Crossref doi:10.1109/ipdpsw52791.2021.00046, arXiv:2104.01661
read: code
read_parts: [include/LAGraph.h:186-224, 235-372, 534-587, 655-745, 2105-2164, src/utility/LG_internal.h:64-93, 157-190, src/algorithm/LAGr_PageRank.c:18-89, 145, 183, src/algorithm/LAGraph_TriangleCount.c:40-45, src/algorithm/LAGr_ConnectedComponents.c:25-44, experimental/README.txt:1-30, src/CMakeLists.txt:18, experimental/CMakeLists.txt:20]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Read by a helper agent of this area; the coordinator of the area checked the file counts (`ls src/algorithm`: 15, `ls experimental/algorithm`: 57).

**Problem and contract.** Every function returns an `int` status and fills a message
buffer (`LAGraph.h:268`); custom codes include `SYMMETRIC_STRUCTURE_REQUIRED` and
`NOT_CACHED` (`:186-224`).

**How it works.**
- `LAGraph_Graph` holds the matrix, its kind, and cached properties: the transpose,
  out- and in-degrees, a tri-state "symmetric structure", the self-edge count, and weight
  bounds with a state of value, bound or unknown (`LAGraph.h:534-587, 655-731`). One
  `LAGraph_Cached_*` function computes each.
- Basic (`LAGraph_*`) routines choose their parameters and compute the properties they
  need (`LAGraph_TriangleCount.c:40-45`); Advanced (`LAGr_*`) routines take explicit
  choices, do not modify the graph, and fail with `NOT_CACHED` when a property is absent
  (`LAGr_PageRank.c:85-89`; `LAGraph.h:2105-2164`).
- Variants hide behind a thin public function chosen at compile time by `#if`
  (`LAGr_ConnectedComponents.c:36-44`).
- New work goes into `experimental/` and moves to `src/` "when finished and polished"
  (`experimental/README.txt:5-10`). CMake collects sources by glob.

**Results, with their conditions.** `src/algorithm`: 15 files, 51 public prototypes;
`experimental/algorithm`: 57 files, 71 prototypes. One promotion found in the history
read (commit `9929c06f`). An experimental algorithm (commit `f8460325`): 79 lines, a
12-line prototype, 42 lines of tests, 90 of benchmark.

**Limits.** No names, versions, parameter schemas, memory or cost. Variant choice at
compile time. A new cached property changes the struct. Most work stays experimental.

**Takeaways for Everygraph.**
- Cached graph properties with tri-state knowledge are the closest precedent for
  capability metadata the planner reads: each registry entry declares the properties it
  needs (in-lists, symmetric, weights, degrees); the planner prices the missing ones in
  memory and time; the library path refuses with a typed error. Licence: BSD-2-Clause,
  ideas only. Test: PageRank declares "in-lists"; its plan includes their cost when they
  are absent and not when present.
- Basic and Advanced: CLI and Python are Basic (the planner decides); the Rust library
  can take forced choices (Everygraph's `Force` already is this).
- A stability tier (experimental or stable) on each registry entry, with written
  promotion criteria; LAGraph shows that without criteria most work stays experimental.

**Safe claims and do-not-claim.** Safe: "LAGraph Advanced methods fail with NOT_CACHED
when a required property is absent; Basic methods compute what they need; experimental
holds about 4× more algorithm files than src." Do not claim that LAGraph has a cost model,
a registry, or a documented promotion process.

**Citation leads.** Szárnyas et al., IPDPSW 2021 (doi:10.1109/ipdpsw52791.2021.00046,
arXiv:2104.01661); Mattson et al., GABB 2019 (not verified).

**Decision proposed.** adopt declared required properties, the Basic and Advanced split
and a stability tier; reject compile-time variant choice.
