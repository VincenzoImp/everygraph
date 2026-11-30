---
id: pythongraphblas-2026
title: "python-graphblas: deferred expressions assigned with `<<`, and a recorder of the native calls (code)"
authors: python-graphblas developers (Erik Welch, Jim Kitchen and contributors)
year: 2026
venue: software (python-graphblas HEAD)
code: https://github.com/python-graphblas/python-graphblas @ c23dc85066f3715b1d77337b027b9c6923bbb6a7 (Apache-2.0); graphblas/core/expr.py:273-330, 497-560; graphblas/core/recorder.py:34-60
read: code
read_parts: [the lines above]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
---
**Problem and contract.** A Pythonic API over SuiteSparse:GraphBLAS that keeps the C
API's control over masks, accumulators and output placement.

**How it works.** Operations build expression objects without computing
(`A.mxm(B)`, `A @ B`); they run when assigned into an existing object
(`C << A.mxm(B)`, with optional mask and accumulator) or materialized with `.new()`
(expr.py:273-330, 497-530). Expressions have their own text and HTML forms that show the
expression, not values (expr.py:542-560). A `Recorder` context manager captures the
GraphBLAS C calls issued (`'GrB_mxm(C, NULL, NULL, GrB_PLUS_TIMES_SEMIRING_INT64, A, B,
NULL)'`) (recorder.py:34-48).

**Results, with their conditions.** None.

**Limits.** A thin, expert-oriented layer; graph algorithms live in graphblas-algorithms
(r6).

**Takeaways for Everygraph.**
- A recorder of the engine calls is a cheap reproducibility and teaching aid: Everygraph
  already has its equivalent in the plan document and the provenance stored with each
  result (api-sketch § 2.8, `Table.meta`). The CLI-equivalent line in every `Way`
  (`command` beside `python`, § 2.7) goes further: each Python call has its command-line
  twin. Consider a "show the command" helper on results (`t.meta["command"]`) for
  sharing; small. Monitor.
- Deferred expressions with explicit materialization (`<<`, `.new()`) suit experts; the
  api-sketch's eager results are the better default for Everygraph's users (Choice 4).

**Safe claims and do-not-claim.** Safe: "python-graphblas defers operations until `<<` or
`.new()`". Do not claim performance.

**Citation leads.** SuiteSparse:GraphBLAS (Davis, TOMS 2019 and 2023); LAGraph.

**Decision proposed.** monitor.
