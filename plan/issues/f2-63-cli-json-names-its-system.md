---
title: The command line's --json names the system a run ran on, with the kernel's figures at its start
milestone: F2 · Engine on every machine
labels: type:feature, area:cli, P1, risk:low, size:S
---
**Goal.** A user's report of a run says what ran, as a matrix cell does (ADR 0035, decision 8).

**Context**
- PR #876 ({{#f2-48-reports-say-what-ran}}) made a matrix cell record its system (the kernel's release, the file systems of the data and the scratch, the page size, the cgroup version, the limit, whether the process is alone in its group) in `crates/everygraph-bench/src/matrix/system.rs`. The command line, which the bench cannot be a dependency of, records none of it.
- A build cell runs `everygraph ingest`, which records no start values of `pagetables` and `slab_reclaimable`, so its figures are checked whole, not as growth over its start.

**Acceptance criteria**
- [x] The system record moves to a crate the command line uses (`everygraph-io`), and the bench takes it from there: one record, no copy — done: PR #917, `everygraph_io::System::probe`, the bench takes it through `everygraph_host::system_json`
- [x] The command line's `--json` run facts hold the system and the kernel's figures at the start of the run; a test reads them — done: PR #917, `meta.run.system`, `meta.run.kernel_start`, ingest's `run.system`; `system::tests::the_system_is_read_from_its_roots`
- [ ] A build cell of the matrix checks the kernel's figures as growth over the start, as other cells do
- [ ] The matrix's `limited()` and P-21's row "alone in a control group whose hard limit is the budget" use the hard limit (`memory.max`, v1's `memory.limit_in_bytes`), not `system.limit_bytes`, which since PR #917 may be a `memory.high` (a direct cell under a parent slice with only `MemoryHigh` would count as limited); `bench/README.md` and `report.rs` say which (the check of PR #917's fixes)

**Depends on** nothing.
