---
id: datafusion-2026-extension-traits
title: Apache DataFusion crate layout, UDF traits and function registry
authors: Apache DataFusion contributors
year: 2026
venue: software
code: https://github.com/apache/datafusion @ b95ddfbbbd5857a980ff0cc7b0ef335d7dd1cdcb (Apache-2.0)
record: https://github.com/apache/datafusion @ b95ddfbb; paper Crossref doi:10.1145/3626246.3653368 (SIGMOD Companion 2024)
read: code
read_parts: [datafusion/expr/src/udf.rs:169-382, 499-861, expr/src/udaf.rs:451, expr/src/udwf.rs:302-324, expr/src/registry.rs:27-61, physical-plan/src/execution_plan.rs:89-260, 427-440, 688-780, 1510-1523, session/src/physical_optimizer.rs:118-145, session/src/table.rs:42-57, 180, 341-355, core/src/execution/session_state.rs:1192, 1348-1375, 1437-1580, functions/src/macros.rs:43-124, functions/src/lib.rs:150-177, functions-nested/src/lib.rs:32, 87, 175, 220, ffi/src (file list)]
retrieved: 2026-11-30
area: r11-architecture
cites: [datafusion-2026-memorypool]
cited_by: []
---
Read by a helper agent of this area; the coordinator of the area checked commit
`cf1c43a95` with `git show --stat` (4 files: 174 + 3 + 165 + 33 lines, as stated).

**Problem and contract.** A scalar function implements `ScalarUDFImpl`: `name`,
`signature`, `return_type`, `invoke_with_args` are required; about 15 more methods have
defaults (`udf.rs:522-861`). Operators implement `ExecutionPlan` (`execution_plan.rs:
89-147, 260, 427, 688`); sources implement `TableProvider`; planner rules implement
`PhysicalOptimizerRule`.

**How it works.**
- The workspace is cut by layer: traits in `expr` and `expr-common`; implementations in
  `functions`, `functions-aggregate`, `functions-nested`, `functions-window`,
  `functions-table`; planning and execution in `physical-plan`, `physical-optimizer`,
  `optimizer`, `session`; `core` puts them together; `ffi` mirrors the traits over a C
  ABI. Traits sit below the implementations; the session above collects them.
- Registry: each implementation crate exports a `functions()` list;
  `all_default_functions()` chains them (`functions/src/lib.rs:153-163`), and
  `register_all` inserts them into a `FunctionRegistry` (`registry.rs:27-61`). A macro
  makes a lazily created singleton per function (`macros.rs:101-119`). No link-time
  registration.
- Plan properties the optimizer reads: partitioning, ordering, boundedness, emission and
  scheduling type (`execution_plan.rs:1510-1523`).
- Memory is not declared ahead of time; operators reserve at run time
  (datafusion-2026-memorypool).
- User documentation is a proc-macro attribute from which the SQL reference is generated.

**Results, with their conditions.** About 204 trait implementations in the function
crates (grep; may include tests). Commit `cf1c43a95` (`array_avg`): implementation 174
lines in 1 file, registration 3 lines in `lib.rs`, tests 165, docs 33 (generated),
bindings 0. Commit `67947b6b9` (an aggregate): 125, 3, 57, 24.

**Limits.** A UDF declares neither memory nor cost. The Rust traits are not a stable ABI;
only `ffi` aims at one. The traits are wide (about 20 methods).

**Takeaways for Everygraph.**
- The layering Everygraph lacks: an operation trait in a low crate; kernels and community
  each export a list of their operations; a crate above both collects them and owns the
  planner and dispatch. This removes the "kernels cannot dispatch Leiden" inversion
  (`engine.txt` Q9). Cost: one trait and a mechanical migration of the match arms.
  Licence: Apache-2.0, ideas only.
- Explicit per-crate lists cost one line per operation and need no linker tricks (which
  also keeps wasm simple).
- Few required methods, the rest defaulted; but the memory estimate must be required.
- Cheapest falsifiable test: move PageRank and Leiden to the trait; CLI and Python list
  both from the registry with no per-operation code.

**Safe claims and do-not-claim.** Safe: "DataFusion's registry is explicit per-crate lists
collected by the session; a new built-in function cost 3 wiring lines (cf1c43a95)." Do not
claim that DataFusion UDFs declare memory or that its Rust traits are a stable ABI.

**Citation leads.** Lamb et al., SIGMOD Companion 2024 (doi:10.1145/3626246.3653368); the
`datafusion-ffi` crate; Comet and Ballista as downstream extension users.

**Decision proposed.** adopt the layering and the explicit per-crate lists.
