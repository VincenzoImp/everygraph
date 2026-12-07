---
title: Engine crate: dispatch and the planner move above kernels and community
milestone: F0 · Rework to the new design
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** A crate `everygraph-engine` sits above `everygraph-kernels` and `everygraph-community`. It owns dispatch (`run.rs`) and the planner. The CLI and Python call the engine, never a kernel crate's dispatch. Nothing else changes.

**Context**
- The layering is inverted: `everygraph-community` depends on `everygraph-kernels` (`crates/everygraph-community/Cargo.toml` l. 17), and dispatch and the planner live in kernels (`crates/everygraph-kernels/src/run.rs`, `planner/`). So Leiden cannot be dispatched or planned (r11 synthesis § 3.1 fact 4; audit `issues.md` § 3 item 1).
- One operation is named in 8 files: `run.rs`, `planner/cost.rs`, `planner/mod.rs`, `planner/document.rs`, `cli/src/run.rs`, `py/src/graph.rs`, `py/src/kernels.rs` and the tests (r11 synthesis § 3.1 fact 2).
- r11 A2: "mostly moving files; `planner/` and `run.rs` move as they are". DataFusion collects per-crate `functions()` lists in a session crate above them (`datafusion-2026-extension-traits`, r11 § 3.2).

**Design.** The move that {{#f1-01-engine-registry}} builds on.
- New crate `crates/everygraph-engine`. `run.rs` and `planner/` move into it unchanged, apart from paths. The operation type stays an enum here; {{#f1-01-engine-registry}} replaces it with registry entries.
- `everygraph-kernels` keeps the kernels and the edge-map framework. `everygraph-community` keeps Leiden and the hierarchy. Neither depends on the engine.
- `everygraph-cli` and `everygraph-py` depend on the engine for every run. Python's planned path (`py/src/kernels.rs`) and the CLI's direct path (`cli/src/run.rs` l. 370–383, which calls `Compressed::mapped` without a plan) both go through the engine's entry points; the CLI's behaviour stays as it is until {{#f1-08-cli-planner}}.
- The crate doc of each crate states what it owns (CLAUDE.md § 6, "Keep the code small").
- Moves only: no new operation, no change to a plan or a result.

**Acceptance criteria**
- [x] `crates/everygraph-engine` exists; `rg 'mod planner|mod run' crates/everygraph-kernels/src` finds nothing
- [x] `cargo tree -p everygraph-community` shows no dependency on the engine; the CLI and Python crates reach dispatch only through the engine
- [x] Every test that ran before runs, in its new place; the determinism grid gives the same hashes
- [x] The pull request states lines moved and lines changed per crate
- [x] Tier-2 review (the planner moves; CLAUDE.md § 4) — obsolete: the moved code was rewritten by planner v2 pull requests, each reviewed at Tier 2 (audit of 2026-12-07)

**Depends on** {{#f0-03-planner-time-model}}, {{#f0-01-sources}}
