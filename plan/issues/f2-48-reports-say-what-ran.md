---
title: The matrix and the no-OOM suite check each term of the reserve, build a graph as a cell, and name the system that ran
milestone: F2 · Engine on every machine
labels: type:infra, area:bench, P0, risk:low, size:M, correctness
---
**Goal.** A gap in the reserve fails a check before it kills a run, and a cell says what ran. Today a term that the reserve lacks shows only as a kill, at a budget with no slack, on a cold file; a build runs with no limit; and a row does not say on which system it ran. {{#f2-57-reserve-counts-what-the-plan-holds}} waits for these checks, so this issue holds only what it needs.

**Context.** Found by PR #829 (the matrix's thresholds, one run per cell) and its review, during the F1 close.
- ADR 0035, decisions 6 and 8: every Linux cell compares what the kernel reports with each term of the reserve; cells start cold; a build is a cell; a run's record names its system. The kill on com-friendster (PR #846) and the build's uncounted kernel memory were found without them.
- On 2026-12-08 the other findings of the matrix went to the issues that own them: the cold run's length and the thrash of a cold cell to {{#f2-57-reserve-counts-what-the-plan-holds}} (the room for file pages meets them); k-core on forest-26 to {{#f2-40-frontier-per-level-cost}}; the bench's sampler and the thresholds design to {{#f2-18-matrix-extensions}}; the macOS memory test to {{#f2-58-default-budget-holds}}; the format's i686 heap test to {{#f2-13-small-untracked-slopes}}; the sweep that plans otherwise than its cell to {{#f2-42-planner-evidence}}.
- `tools/matrix.py` (the cells, `--ingest`), `crates/everygraph-memtest` (the no-OOM suite).

**Acceptance criteria**
- [ ] Every Linux cell of the validation matrix and of the no-OOM suite records the peaks of `kernel`, `pagetables` and `slab_reclaimable` of its control group beside `memory.peak`, and fails when one passes its part of the plan's reserve: the page tables their term, the index its term, the kernel's memory the whole reserve (ADR 0035, decision 6). With a term taken out of `reserve`, a cell that still has slack fails
- [x] Every bounded cell starts with its graph file out of the page cache (PR #847: a private copy per graph, evicted before each bounded cell and before its sweep, checked by `cachestat`; the report's check "a cold cell starts cold")
- [ ] A build is a cell: `ingest` of each graph of the `validation` subset under `MemoryMax` = its budget, its input and its scratch cold, at the smallest budget that a bisection finds it accepts, with the per-term check. Today the matrix builds its graphs as a set-up step with no limit (`tools/matrix.py`, `--ingest`)
- [ ] A run's record names its system: the kernel's release, the file systems of the data and of the scratch, the page size, the cgroup version, the limit, and whether the process is alone in its group; in the command line's `--json` and in the matrix cell. The matrix report says which row of the table of `docs/ux-contract.md` P-21 a file's cells belong to (ADR 0035, decision 8)
- [ ] `tools/matrix.py` runs one cell by name, so a finding is reproduced without the graph's whole subset (PR #846)

**Depends on** nothing.
