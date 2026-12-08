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
- **The monitor** (Linux only; a no-op elsewhere), in `everygraph-io`: every 100 ms it reads `memory.current`, `memory.stat` (`anon`, `pagetables`, `kernel`, `shmem`, `workingset_refault_file`, `pgmajfault`) and `memory.pressure` of the process's own cgroup. When the process's anonymous memory (`RssAnon` of `/proc/self/status`) passes the root ledger's used bytes, the page backend's kept bytes and the reserve, it has the kept blocks given back (`pages::give_back_blocks`, `crates/everygraph-io/src/pages.rs`; PR #703) and, on glibc, `malloc_trim(0)` from the command line only. It may stop or refuse a run, never change a result. {{#m3-30-thrashing-refusal}} uses its readings.
- **Peaks as run facts:** at the end of a run, the process's peak resident memory (macOS, `task_info`) and peak commit charge (Windows, `GetProcessMemoryInfo` `PeakPagefileUsage`), written in the run's record beside the ledger's peak (`everygraph-bench matrix cell`, the command line's `--json`).

**Acceptance criteria** (the record of a run the kernel kills moved to {{#f1-26-scheduled-failures-seen}})
- [x] The monitor replayed on the tracer's Leiden-16G case, logging only (2026-12-06, `lab/b2-leiden` on Friendster, 32 threads, MemoryMax=16G, readings every 100 ms): OOM kill at 559.8 s (the tracer: 460.5 s). File refaults × 4 KiB passed the file size (14.4 GB, the m3-02 rule) at 65.6 s; memory pressure `full` passed 1 s at 58.2 s and 10 s at 81.3 s; anonymous memory passed 80% of the limit at 328 s, 90% at 432 s and 95% at 491 s. The run read 1.79 TB from the drive. So the refault and pressure signals came about 8 minutes before the kill; the anonymous figure about 2 minutes before. Evidence: the comment on #566.
- [x] A test in a scope: a process that allocates outside its ledger beyond the reserve is seen by the monitor within 200 ms, and its kept blocks are given back
- [x] On Windows, the run sits in a job object with a memory limit equal to the budget (`JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, `JOB_OBJECT_LIMIT_JOB_MEMORY`, `tools/matrix.py`), in every matrix cell: this turns the Windows guarantee from "measured" into "enforced" there, as `MemoryMax` does on Linux (design review of the planner, `docs/research/planner-review-2026-12/review.md` § 4.5). A cell where the system refuses a commit is a finding with an issue. (Built in PR #703, so a default cell's holder counts as in one Linux scope; the box closes on a green matrix run: the only run with it, 47603478472, was cancelled, so `gh workflow run matrix.yml --ref dev` runs it again.) — matrix run 47655792111 on `dev` (4069ec14, after PR #703), `windows-latest` green
- [ ] A run's record holds the process's peak beside the ledger's on macOS (`task_info`) and Windows (`PeakPagefileUsage`), in the command line's `--json` and in `everygraph-bench matrix cell`: a test on each runner reads both. The CI job over every operation, where a peak above the budget by more than the reserve opens an issue, is {{#m3-10-no-oom-ci}}'s
- [x] Tier-2 review (`unsafe` FFI, shared state)
- [ ] `everygraph ingest` starts the monitor too, as `everygraph run` does (PR #703; today `Monitor::start` is called only in `crates/everygraph-cli/src/run.rs`)
- [ ] The memory macOS counts as the process's own and the ledger does not track is found and bounded: footprint minus ledger is 2–22 MiB on the matrix cells, and in one cell (web-google PageRank, default threads, in memory, 55.3 MiB budget) it moves by 15 MiB across rounds (33.3–48.5 MiB footprint; review of PR #739)
- [ ] `untracked_peak_bytes` of a command-line run (built on the branch `f1-33-process-reserve`, from {{#f1-33-nightly-no-oom-green}}; the dictionary's chunk buffer it waited for is reserved since PR #715) sees heap outside the ledger below the process reserve: a test allocates 1 MiB outside the ledger and finds it

**Depends on** {{#m2-19-allocator-policy}}
