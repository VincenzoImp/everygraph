---
title: Validation matrix: views against their parent, sweeps of fixed constants, a slow drive that also throttles mapped reads
milestone: F2 · Engine on every machine
labels: type:infra, area:bench, P1, risk:low, size:M
---
**Goal.** The matrix checks the three things the first harness could not.

**Context.** Proposed by {{#f1-09-validation-matrix}} (PR #522): no planner path plans a view yet, so "a view never needs more than its parent" (ADR 0030) is untested; fixed constants (segment, block, window, grain) have no product override, so "a constant is accepted only where the result is flat across the matrix" cannot be checked; the slow-drive limiter throttles positional reads only, so a mapped plan reads a warm page cache and slow-drive ratios against it are not fair (roadnet-ca k-core streamed at 127–150× the mapped plan).

The two thread rules of the planner moved to {{#f2-42-planner-evidence}} (2026-12-06), and the default-budget cells to {{#f2-58-default-budget-holds}} (2026-12-08). The bench's sampler and the thresholds design came from {{#f2-48-reports-say-what-ran}} (2026-12-08): they make a row true, so this issue is P1, not P2.

**Acceptance criteria**
- [ ] The `scale` subset (path-29, uniform-29, rmat-29; PR #551) is re-run after PR #546: PageRank at exactly its smallest budget was OOM-killed on uniform-29 and rmat-29 before the process-wide ledger; the cells pass or each failure has an issue. Then `scale` runs in the long-run queue at each milestone close and after a merge that changes memory accounting on large graphs, so the 2^27 criterion of F1 is checked again, not once (the F1 report).
- [ ] The matrix report pairs regret by round (the paired-round statistics of #529), not an unpaired bootstrap.
- [ ] A matrix cell plans and runs a view and checks its memory against its parent's.
- [ ] A sweep varies each fixed constant through a bench-only override and reports whether the result is flat across the validation subset.
- [ ] The slow-drive shape throttles mapped reads too (or evicts the file before each mapped run), and the report says which.
- [ ] `TASK_WORDS` (and `SPARSE_WORDS`, `crates/everygraph-kernels/src/edge_map/node.rs`) measured on the matrix: BFS (`Plan::frontier_set`) on road (roadNet-CA, europe-osm), social (orkut) and web graphs at 1 and 16 threads, `TASK_WORDS` in {8, 16, 32, 64}, instructions and cycles per level, interleaved; the value kept only where the result is flat (provisional on one round on roadNet-CA on a loaded host, PR #697).
- [ ] The test of the reserve's terms on a cold file (`a_file_read_cold_holds_kernel_memory_within_the_reserve_of_its_read_mode`, `crates/everygraph-memtest/tests/cgroup.rs`) also runs on xfs and btrfs, on loop mounts that a scheduled job makes on the free Linux runner. Each file system gets a row in the table of `docs/ux-contract.md` P-21, or a finding (ADR 0035, decision 8).
- [ ] The matrix's thresholds design, after PR #829: a sweep that stops at the run's `--limit` before the change into memory writes skipped rows for the cells it could not make (a host run with a low limit looks complete today); a test with several changes between two 1 % points kills the single-bisection mutant (today only the validation sweeps' own check catches it); `matrix.py hold` writes `hold-<pid>/` under `--work`, not the current directory (moved from {{#f2-48-reports-say-what-ran}})
- [ ] `everygraph-bench measure` reads the anonymous peak of a short cell: it samples every 20 ms, so an 18 ms cell reported 28 KiB against a 48 MiB `memory.peak`; the matrix row "the process within its budget" then passes vacuously (it matters as soon as `--slack` is above 0) (PR #829 and its review; moved from {{#f2-48-reports-say-what-ran}})
- Every registry operation is a matrix operation: moved to {{#f2-07-expose-kernels}} (2026-12-06)
- The graph families REPORT § 8.1 names: osm-italy-2026-01, wdc-host-2012 and openalex-2026-10-08 registered by PR #765; uk-2005 in crawl order moved to {{#f2-45-bvgraph-import}} (2026-12-08)
- [ ] A Linux cell row holds the bytes its group or process reads (io.stat `rbytes` where the io controller is delegated, else the process's `read_bytes`) beside `workingset_refault_file`, `pgsteal` and `pgmajfault`, and the report checks that a mapped scan reads no more than its passes (refaults alone undercount when shadow nodes are reclaimed: 42 % short on a com-orkut scan) (the guard of ADR 0035's amended decision 9, PR #906)

**Depends on** {{#f1-09-validation-matrix}}, {{#f2-48-reports-say-what-ran}}
