---
id: polars-2026-plugins
title: Polars expression plugins, and the wiring tail of a built-in expression
authors: Polars contributors
year: 2026
venue: software
code: https://github.com/pola-rs/polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2 (MIT); https://github.com/pola-rs/pyo3-polars @ e1f2272507b584d6d26f536c34a8fa73f23e56bd (MIT, archived 2025-07-28, vendored into polars/pyo3-polars)
record: same repositories and commits; no paper
read: code
read_parts: [polars/pyo3-polars/pyo3-polars-derive/src/lib.rs:84-343, attr.rs:10-59, crates/polars-ffi/src/version_0.rs:9-13, 202-215, crates/polars-plan/src/plans/aexpr/function_expr/plugin.rs:17-60, 101-109, 134-281, py-polars/src/polars/plugins.py:24-106, crates/polars-python/src/functions/misc.rs:18-45, pyo3-polars example expression_lib (expressions.rs:28-241, date_util.py:14-32)]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Read by a helper agent of this area; the coordinator of the area checked commit `6ac1e79`
with `git show --stat` (18 files, 234 insertions).

**Problem and contract.** A plugin is a Rust function over columns marked
`#[polars_expr(output_type = …)]` or with an output-type function (`attr.rs:25-52`). The
macro exports C symbols for the call and for the output field, catches panics
(`lib.rs:205-300`), and data crosses as the Arrow C data interface (`version_0.rs:9-13`).
The host loads the library, reads a version symbol and refuses unknown major versions
(`plugin.rs:101-109`).

**How it works.** From Python, `register_plugin_function` builds an expression with
capability flags (`is_elementwise`, `changes_length`, `returns_scalar`, …;
`plugins.py:24-36`) that map onto the planner's function flags
(`polars-python/src/functions/misc.rs:37-45`). The output type is known before the
plugin runs. A plugin cannot add optimizer rules or plan nodes, and declares no memory
or cost.

**Results, with their conditions.**
- A plugin function in the example: about 40 lines in 3 files (commit `870da1e` of
  pyo3-polars, minus its macro change).
- A built-in expression, commit `6ac1e79` ("str.from_code_point"): implementation 22
  lines in 1 file; enum and plan wiring 18 lines in 6 files; Python bindings 67 lines in
  5 files; SQL 9; docs 30; tests 91. In all 234 lines in 18 files for a 22-line kernel.

**Limits.** Plugins see materialized columns, declare only an output type and flags, and
must be rebuilt on an FFI major change; unsafe plugin code can still crash the host.

**Takeaways for Everygraph.**
- `6ac1e79` is measured evidence that enum dispatch spreads one function over many files
  even in a mature Rust project. Everygraph's `Operation` enum has the same shape (each
  operation is named in 8 files; synthesis, design note 2).
- Capability flags as plain booleans that the planner reads; the result schema known
  from the parameters before the run.
- Third-party plugins: not before 0.1. A graph handle across an FFI is harder than
  columns, because the `Source` trait is generic.

**Safe claims and do-not-claim.** Safe: "Polars plugins declare an output type and
planner flags, not memory; a built-in Polars expression touched 18 files for a 22-line
kernel (6ac1e79)." Do not claim that plugins are safe or that their ABI is stable.

**Citation leads.** The Polars plugins tutorial (M. Gorelli); Polars IO plugins
(`crates/polars-io/src/io_plugin_ffi.rs`, not read); the Arrow C data interface.

**Decision proposed.** adopt capability flags and the output schema known before the
run; defer third-party plugins until after 0.1.
