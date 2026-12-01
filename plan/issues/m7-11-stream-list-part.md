---
title: Streamed sources read only the part of a list that is asked for, and hub buffers no longer cost threads
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P2, risk:medium, size:S
---
**Goal.** A streamed source reads from storage only the entries of a list that a caller asks for, so a prefix of a hub list does not read the whole hub, and a list read in parts is read once in total.

**Context**
- The raw `Stream` has no `list_part` of its own; the trait's default reads the whole list and returns the part (`crates/everygraph-kernels/src/edge_map/source.rs`). Every prefix a point query reads (`crates/everygraph-query/src/graph.rs`) reads the whole list.
- Cliff C6 (`docs/research/review-2026-12/audit/cliffs.md`): with hub lists and a small budget, each thread holds a hub-sized buffer, and the planner drops threads one by one until the peak fits. Reading parts removes the hub-sized buffer.
- The F0 rework reduces the sources to compressed (with read modes), raw and view, and {{#f1-04-source-seal}} gives non-core methods defaults (REPORT § 6.6, § 6.13). This issue gives `list_part` a native form on each streamed source that remains, the compressed stream first (prefix decode exists since PR #291).

**Design.** Read by offsets: the raw form reads `4 * part` bytes at the entry offset; the compressed form reads the record from its start up to the part, with prefix decode: version 1 has no restart points inside a record ({{#m1-17-chunked-hub-records}}, `docs/spec/eg-adjacency.md` § 4), so a later part continues from the entry and byte where the earlier part stopped.

**Acceptance criteria**
- [ ] The query budget sweep (`crates/everygraph-query/tests/budget.rs`) and the kernels' oracle pass on every streamed source.
- [ ] For a hub of at least 2^20 entries, the bytes read for parts of 1, 1/16 and the whole list fall in proportion to the part, plus at most one record or page (a counting test).
- [ ] The per-thread buffer is bounded by the part size, not the hub size; the plan no longer drops threads for hub buffers (a test on a graph with one hub at a small budget).
- [ ] The readers' no-OOM test (`crates/everygraph-memtest/tests/readers.rs`) holds.

**Depends on** {{#f1-04-source-seal}}, {{#f2-02-directed-streams}}
