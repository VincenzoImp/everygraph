---
title: The matrix, the bench's measure and the memory query report what ran
milestone: F2 · Engine on every machine
labels: type:infra, area:bench, P0, risk:low, size:S, correctness
---
**Goal.** A matrix row, a measured peak and the memory query's figure are true. Today a short cell, a sweep cut by its limit and a macOS figure can each look right and be wrong, so a guarantee can pass with no evidence.

**Context.** Found by PR #829 (the matrix's thresholds, one run per cell), its review and the macOS run of #822, during the F1 close. Moved out of {{#f2-42-planner-evidence}} on 2026-12-08: these are fixes of the evidence, not measurements, and every later matrix run depends on them.
- `tools/matrix.py` (the thresholds design, `hold`), `crates/everygraph-bench/src/harness/measure.rs` (the sampler), `crates/everygraph-io/tests/all/memory_query.rs` (the macOS test).

**Acceptance criteria**
- [ ] The sweep and the cell plan the same on a cold file: on com-orkut, cold, the `chosen` cell at the threshold "in_memory on 16 threads" planned streamed with direct reads for PageRank and WCC where the sweep, also cold, planned in memory (PR #847)
- [ ] A cold cell at a smallest budget is not dominated by thrash: with no counted room for file pages it re-reads its file (com-orkut kcore mapped on 1 thread 180 s, twitter-2010 PageRank 282 s), so the cold `validation` subset takes about 17 hours on this host; the plan-time room for file pages (the first box) shortens it, and the weekly run can use a lower `--timeout-per-gib`
- [ ] A mapped run has counted room for its file pages: at the smallest budget a friendster PageRank run keeps about 16 MB of file pages and the kernel reclaims them about 1,100 times a second (thrash, not OOM) (PR #846)
- [ ] The page index term of the reserve (PR #846) is a bound: it over-counts where the cache holds less (a direct stream: 0; a buffered window: about 1 MB of a 4 GiB file; macOS and Windows: no such charge), so a budget between the old and new smallest is refused though it would run; count it by regime and platform
- [ ] `tools/matrix.py` runs one cell by name, so a finding is reproduced without the graph's whole subset (PR #846)
- [ ] The matrix's thresholds design, after PR #829: a sweep that stops at the run's `--limit` before the change into memory writes skipped rows for the cells it could not make (a host run with a low limit looks complete today); a test with several changes between two 1 % points kills the single-bisection mutant (today only the validation sweeps' own check catches it); `matrix.py hold` writes `hold-<pid>/` under `--work`, not the current directory
- [ ] `everygraph-bench measure` reads the anonymous peak of a short cell: it samples every 20 ms, so an 18 ms cell reported 28 KiB against a 48 MiB `memory.peak`; the matrix row "the process within its budget" then passes vacuously (it matters as soon as `--slack` is above 0) (PR #829 and its review)
- [ ] `memory_query::the_macos_figures_are_those_of_sysctl_and_vm_stat` holds on the hosted macOS runner: on run 48003130493 the probe read the same 3,627,679,744 B ten times while `vm_stat` moved between 3.54 and 3.56 GB, 63–89 MB away, beyond the 32 MiB slack (passed on the next run); find whether the probe's figure is cached or coarse, then fix the probe or the test (#822)

**Depends on** nothing.
