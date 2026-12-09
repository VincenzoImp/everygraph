---
title: The exposure lane's crates hold no open finding that F2's exit needs
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:low, size:M
---
**Goal.** One place for the findings on the crates of the Exposure lane (`docs/ROADMAP.md`, "F2's lanes") that F2's exit needs (`CLAUDE.md` § 2): a lane on these crates takes the ready boxes here into its next block. A bug goes to the issue it concerns first; when it lands here, this issue carries the label `correctness` while it holds it.

**Crates.** The engine's `engine-run` lock, `everygraph-kernels`, `everygraph-memtest`, `everygraph-oracle`, `everygraph-determinism` and `everygraph-bench`; later `everygraph-cli` (`cli-run`, `cli-output`) and `everygraph-py`.

**Acceptance criteria**
- [ ] `crates/everygraph-cli/tests/all/commands.rs` (2,338 lines) is split into one module per command, so that two lanes on the command line touch different test files (the process review of 2026-12-09)

**Depends on** nothing.
