---
id: duckdb-2026-extensions
title: DuckDB extension loader, function catalog and C extension API
authors: DuckDB contributors
year: 2026
venue: software
code: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67 (MIT)
record: https://github.com/duckdb/duckdb @ 16b8f5f1; paper Crossref doi:10.1145/3299869.3320212 (SIGMOD 2019 demo)
read: code
read_parts: [src/include/duckdb/main/extension.hpp:15-41, main/extension/extension_loader.hpp:39-109, 161, function/table_function.hpp:75-90, 351-430, 442-556, function/function_set_base.hpp:28, function/function_set.hpp:21, 74, function/scalar_function.hpp:161-300, optimizer/optimizer_extension.hpp:21-49, planner/operator_extension.hpp:26-40, main/capi/extension_api.hpp:8-644, duckdb.h:7882-7965, main/extension_entries.hpp:29-43, 138, extension/core_functions/function_list.cpp:1-51, 117, core_functions_extension.cpp:6-34, scalar/math/functions.json:1-20, src/function/register_function_list.cpp:54-104]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Read by a helper agent of this area; the coordinator of the area checked commit
`06dccacac8f` with `git show --stat` (6 files, 139 lines, as stated).

**Problem and contract.** An extension subclasses `Extension` with `Load(ExtensionLoader&)`
and `Name()` (`extension.hpp:18-24`). The loader has a typed `RegisterFunction` for each
kind: scalar, aggregate, window, table, pragma, copy, macro (`extension_loader.hpp:71-103`).
C++ extensions must match the host version exactly; C-struct extensions need the same or
a higher API version (`extension.hpp:30-41`).

**How it works.**
- Built-in functions are a static array of `StaticFunctionDefinition` made by macros, one
  line per function (`function_list.cpp:28-51, 117`), generated from per-category
  `functions.json` files (name, parameters, description, example, aliases). Even the core
  functions are an extension (`core_functions_extension.cpp:6-34`). A name-to-extension
  table allows autoloading (`extension_entries.hpp:29-43`).
- A table function has one function pointer per phase: `bind` (parameters to a typed
  output schema and bind data), `init_global` and `init_local` (state), `function` (fill
  a chunk) (`table_function.hpp:351-367, 470-490`). Optional pointers give cardinality,
  statistics, pushdown and progress (`:363-430, 495-556`). Parallelism is declared only by
  `MaxThreads()` (`:75-85`).
- Scalar functions carry properties the optimizer reads: stability, null handling, error
  mode (`scalar_function.hpp:240-283`).
- Optimizer rules and custom logical operators plug in through `OptimizerExtension` and
  `OperatorExtension` (`optimizer_extension.hpp:32-49`, `operator_extension.hpp:26-40`).
- The stable C ABI is a versioned struct of 548 function pointers
  (`capi/extension_api.hpp:8-638`).
- Results are typed column sets (`DataChunk`), with the schema fixed at bind time.

**Results, with their conditions.** 373 entries in the core function list. Commit
`06dccacac8f` ("Add binom"): implementation 47 lines, registration 19 lines in 4 files
(JSON 7, generated header 10, list 1, autoload table 1), test 73, docs and bindings 0.
Commit `27486db173b` (an aggregate): implementation 359, registration 19, tests 197.

**Limits.** No function declares its memory; the only resource hint is `MaxThreads`. Cost
information is cardinality and statistics. The C API is stable but wide (548 entries).

**Takeaways for Everygraph.**
- A declarative entry per operation, next to the kernel, from which the list, the
  documentation and the bindings follow. In Rust, a typed `static` is better than JSON.
- Bind, init, execute: bind validates parameters and gives the result schema and the
  memory and time estimate; init reserves; execute runs. DuckDB has no memory in bind;
  Everygraph needs it (the planner's cost arms move into bind).
- Capability properties the planner reads, as plain flags.
- No stable C ABI before 0.1 (548 maintained entry points).
- Cheapest falsifiable test: port PageRank to such an entry; the lines outside the
  kernel's own file must be 20 or fewer.

**Safe claims and do-not-claim.** Safe: "DuckDB registers built-in functions from a
generated static table; a new scalar function cost 19 wiring lines in 4 files
(06dccacac8f); table functions have bind, init and execute phases." Do not claim that
DuckDB functions declare memory, that its C API is small, or that every DuckDB function
is generated (only `core_functions` was read).

**Citation leads.** Raasveldt and Mühleisen, SIGMOD 2019 (doi:10.1145/3299869.3320212);
the DuckDB extension template repository; the C API v2 (not read).

**Decision proposed.** adopt the declarative registry and the bind, init, execute phases,
with memory and time estimates in bind. reject a stable C ABI before 0.1.
