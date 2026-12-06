---
title: A cgroup monitor watches the process beside its ledger, and the peaks of macOS and Windows are run facts
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** The process sees what the kernel counts while it runs, not only what its ledger counts. On Linux a monitor reads the cgroup every 100 ms and gives memory back when anonymous memory drifts beyond the reserve. On macOS and Windows the process's own peak is read at the end of a run and written beside the ledger's peak.

**Context**
- {{#m2-19-allocator-policy}} built one ledger per process, the reserve inside the budget (`docs/ux-contract.md` P-21), and the page backend's kept blocks, which a root ledger counts and gives back before it passes its limit. The monitor and the peaks were left for this issue.
- ClickHouse resets its tracker to the cgroup value every 50–100 ms because drift otherwise makes every allocation fail (`docs/research/sota-io-memory.md` § 4 C3).
- The validation matrix already records the child's peak from outside the process on macOS (`wait4`, peak resident) and Windows (`GetProcessMemoryInfo`, peak commit) (`tools/matrix.py`, `run_direct`).

**Design**
- **The monitor** (Linux only; a no-op elsewhere), in `everygraph-io`: every 100 ms it reads `memory.current`, `memory.stat` (`anon`, `pagetables`, `kernel`, `shmem`, `workingset_refault_file`, `pgmajfault`) and `memory.pressure` of the process's own cgroup. When `anon` passes the root ledger's used bytes, the page backend's kept bytes and the reserve, it has the kept blocks given back (`Pages::give_back`) and, on glibc, `malloc_trim(0)` from the command line only. It may stop or refuse a run, never change a result. {{#m3-30-thrashing-refusal}} uses its readings.
- **Peaks as run facts:** at the end of a run, the process's peak resident memory (macOS, `task_info`) and peak commit charge (Windows, `GetProcessMemoryInfo` `PeakPagefileUsage`), written in the run's record beside the ledger's peak (`everygraph-bench matrix cell`, the command line's `--json`).

**Acceptance criteria** (the record of a run the kernel kills moved to {{#f1-26-scheduled-failures-seen}})
- [ ] The monitor replayed on the tracer's Leiden-16G case (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` row 9, killed at 460.5 s), logging only: time to detection against time to kill
- [x] A test in a scope: a process that allocates outside its ledger beyond the reserve is seen by the monitor within 200 ms, and its kept blocks are given back
- [ ] On Windows, the run sits in a job object with a memory limit equal to the budget (`JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, `JOB_OBJECT_LIMIT_PROCESS_MEMORY`), in every matrix cell: this turns the Windows guarantee from "measured" into "enforced" there, as `MemoryMax` does on Linux (design review of the planner, `docs/research/planner-review-2026-12/review.md` § 4.5). A cell where the system refuses a commit is a finding with an issue. (Built in PR #703 with `JOB_OBJECT_LIMIT_JOB_MEMORY`, so a default cell's holder counts as in one Linux scope; the box closes on a green matrix run.)
- [ ] The macOS and Windows runners record the process's peak beside the ledger's peak for the same runs (a CI job); a peak above the budget by more than the reserve is a finding with an issue
- [x] Tier-2 review (`unsafe` FFI, shared state)
- [ ] `everygraph ingest` starts the monitor too, as `everygraph run` does (PR #703)

**Depends on** {{#m2-19-allocator-policy}}
