---
title: The exposure lane's crates hold no open finding that F2's exit needs
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:low, size:M, correctness
---
**Goal.** One place for the findings on the crates of the Exposure lane (`docs/ROADMAP.md`, "F2's lanes") that F2's exit needs (`CLAUDE.md` § 2): a lane on these crates takes the ready boxes here into its next block. A bug goes to the issue it concerns first; when it lands here, this issue carries the label `correctness` while it holds it.

**Crates.** The engine's `engine-run` lock, `everygraph-kernels`, `everygraph-memtest`, `everygraph-oracle`, `everygraph-determinism` and `everygraph-bench`; later `everygraph-cli` (`cli-run`, `cli-output`) and `everygraph-py`.

**Acceptance criteria**
- [ ] `crates/everygraph-cli/tests/all/commands.rs` (2,338 lines) is split into one module per command, so that two lanes on the command line touch different test files (the process review of 2026-12-09)
- [ ] `cgroup::a_file_read_cold_holds_kernel_memory_within_the_reserve_of_its_read_mode` (everygraph-memtest) failed once on the hosted `gate (tests)` at e092a0569 (#926, run 48393302471): `part.cached_bytes()` after the buffered read was not the whole file (`cgroup.rs:456`), so the runner dropped cached pages under its own pressure; the test asserts what it measures, not that every page stays cached, and passes 1,000 runs on this host under a small `MemoryMax`
- [ ] The missed mutants of `everygraph-engine/src/represent.rs` in the queue's `mutants diff` at 4b2d094a1 (2026-12-09): `+`→`*` in `in_lists_work` (135) and `projection_work` (177), and the four of `transpose` (348): a test pins each work figure against a count of its own, or the term goes

**Depends on** nothing.
