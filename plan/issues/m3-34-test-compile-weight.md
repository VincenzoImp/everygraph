---
title: Tests build and run faster with the same coverage: one binary per crate, one size switch, one fixture crate
milestone: F1 · Foundations
labels: type:infra, area:foundations, P1, risk:low, size:M
---
**Goal.** Tests cost less to build and run, with the same coverage: one test binary per crate, one size switch, one fixture crate, no duplicate tests. Each change is kept on a measured gain in the time of `tools/gate.sh full` and of the CI jobs (directive § F, `docs/research/process-review-2026-12/directive.md`).

**Context.** Build and test cost now sets the speed of the local gate: every merge runs `tools/gate.sh full` on the merge result, and the hosted CI runs every job on pushes to `dev` (CLAUDE.md § 2 and § 4). The CI audit of 2026-11-27 found the build bound by the CPU: 3,331 s of CPU in 847 s of wall time on four cores, with a few units taking most of it (the `everygraph-memtest` library 330 s, the determinism suite's test 293 s, the Leiden test of `everygraph-community` 230 s, the examples 565 s in all). `sccache` is already in `ci.yml`. The 37 tests over 10 s take 77% of test CPU, and the corpus, the stored-graph fixture and the generator have 42 test-side copies.

**Design.** Production Rust projects (rustc, Bevy, Zed) gather integration tests into one binary per crate. Each change is measured before and after on `tools/gate.sh full` (wall time, on this machine, exploratory) and on the CI job times of a push to `dev`.
- [x] One integration-test binary per crate (`tests/all/main.rs` with modules), first for `io`, `format`, `ingest`, `kernels` and `core`. A file keeps its own binary when it sets `#[global_allocator]` or is selected by name in `ci.yml`, `tools/` or `.config/nextest.toml`. Check: the same test count in `cargo nextest list` (PR #789: 112 → 49 binaries, 1,345 tests unchanged)
- [x] One switch `EVERYGRAPH_TIER=pr|nightly|release` in place of today's size switches: the tests over 10 s run at small size in the local gate and at full size on the `dev` batch, before `main` moves (PR #789; seven tests still over 30 s at `pr`, listed in its body)
- [x] One fixture crate for the corpus, the stored-graph fixture and the generator, in place of the test-side copies (PR #790: `everygraph-fixtures` for what needs format and io; the corpus and generators stay in `everygraph-oracle`, so its references do not depend on the code they check)
- [ ] Duplicate tests removed: the same-bits property is tested at five levels; a duplicate goes only when a mutant or seeded bug that it kills is also killed by the test that stays

**Acceptance criteria**
- [ ] The time of `tools/gate.sh full` and the CI job times on `dev` before and after each change are in its pull request
- [x] `CONTRIBUTING.md` and `docs/WORKER.md` § 5 state the binary, tier and fixture rules that were kept (PR #789; the fixture rule waits for the fixture crate)

**Depends on** {{#f0-04-engine-crate}}, {{#f0-10-tests}} (this issue touches the tests of every crate, so it runs after the F0 rework and test audit)
