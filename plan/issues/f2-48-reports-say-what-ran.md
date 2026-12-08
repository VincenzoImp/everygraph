---
title: The matrix, the no-OOM suite, the bench's measure and the memory query report what ran, term by term
milestone: F2 · Engine on every machine
labels: type:infra, area:bench, P0, risk:low, size:S, correctness
---
**Goal.** A matrix row, a measured peak and the memory query's figure are true, and a gap in the reserve fails a check before it kills a run. Today a short cell, a sweep cut by its limit and a macOS figure can each look right and be wrong, so a guarantee can pass with no evidence; and a term that the reserve lacks shows only as a kill, at a budget with no slack, on a cold file.

**Context.** Found by PR #829 (the matrix's thresholds, one run per cell), its review and the macOS run of #822, during the F1 close. Moved out of {{#f2-42-planner-evidence}} on 2026-12-08: these are fixes of the evidence, not measurements, and every later matrix run depends on them.
- ADR 0035, decisions 6 and 8: every Linux cell compares what the kernel reports with each term of the reserve; cells start cold; a build is a cell; a run's record names its system. The kill on com-friendster (PR #846) and the build's uncounted kernel memory were found without them. The reserve's own boxes moved to {{#f2-57-reserve-counts-what-the-plan-holds}} (2026-12-08), which waits for these checks.
- `tools/matrix.py` (the thresholds design, `hold`), `crates/everygraph-bench/src/harness/measure.rs` (the sampler), `crates/everygraph-io/tests/all/memory_query.rs` (the macOS test).

**Acceptance criteria**
- [ ] Every Linux cell of the validation matrix and of the no-OOM suite records the peaks of `kernel`, `pagetables` and `slab_reclaimable` of its control group beside `memory.peak`, and fails when one passes its part of the plan's reserve: the page tables their term, the index its term, the kernel's memory the whole reserve (ADR 0035, decision 6). With a term taken out of `reserve`, a cell that still has slack fails
- [ ] Every bounded cell starts with its graph file out of the page cache (PR #847)
- [ ] A build is a cell: `ingest` of each graph of the `validation` subset under `MemoryMax` = its budget, its input and its scratch cold, at the smallest budget that a bisection finds it accepts, with the per-term check. Today the matrix builds its graphs as a set-up step with no limit (`tools/matrix.py`, `--ingest`)
- [ ] A run's record names its system: the kernel's release, the file systems of the data and of the scratch, the page size, the cgroup version, the limit, and whether the process is alone in its group; in the command line's `--json` and in the matrix cell. The matrix report says which row of the table of `docs/ux-contract.md` P-21 a file's cells belong to (ADR 0035, decision 8)
- [ ] `tools/matrix.py` runs one cell by name, so a finding is reproduced without the graph's whole subset (PR #846)
- [ ] The matrix's thresholds design, after PR #829: a sweep that stops at the run's `--limit` before the change into memory writes skipped rows for the cells it could not make (a host run with a low limit looks complete today); a test with several changes between two 1 % points kills the single-bisection mutant (today only the validation sweeps' own check catches it); `matrix.py hold` writes `hold-<pid>/` under `--work`, not the current directory
- [ ] `everygraph-bench measure` reads the anonymous peak of a short cell: it samples every 20 ms, so an 18 ms cell reported 28 KiB against a 48 MiB `memory.peak`; the matrix row "the process within its budget" then passes vacuously (it matters as soon as `--slack` is above 0) (PR #829 and its review)
- [ ] `memory_query::the_macos_figures_are_those_of_sysctl_and_vm_stat` holds on the hosted macOS runner: on run 48003130493 the probe read the same 3,627,679,744 B ten times while `vm_stat` moved between 3.54 and 3.56 GB, 63–89 MB away, beyond the 32 MiB slack (passed on the next run); find whether the probe's figure is cached or coarse, then fix the probe or the test (#822)

**Depends on** nothing.
