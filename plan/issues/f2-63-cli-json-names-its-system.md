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
- [ ] The system record moves to a crate the command line uses (`everygraph-io`), and the bench takes it from there: one record, no copy
- [ ] The command line's `--json` run facts hold the system and the kernel's figures at the start of the run; a test reads them
- [ ] A build cell of the matrix checks the kernel's figures as growth over the start, as other cells do

**Depends on** nothing.
