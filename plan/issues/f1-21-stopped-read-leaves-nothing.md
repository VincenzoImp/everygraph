---
title: A read stopped from Python leaves no job directory behind
milestone: F1 · Foundations
labels: type:feature, area:python, P1, risk:low, size:S
---
**Goal.** When the progress function of `eg.read` raises, the call stops and the directory holds what it held before: no `.everygraph-*` job directory is left.

**Context.** `crates/everygraph-py/tests/test_read.py::test_an_exception_of_the_progress_function_stops_the_call` failed once on `main` (9328d7ae) inside a full run of `tools/ci_local.sh`: a `.everygraph-f046…` directory was left beside `e.csv` and `e.eg`. It passed six times out of six when run alone, so it depends on timing: the call likely returns before the job's clean-up has finished, or a worker writes into the job directory after the exception. A file left behind by an interrupted call breaks `docs/ux-contract.md`'s promise that a stopped call changes nothing.

Two more tests of a stopped call failed once under load (load average 55–64, PR #597's local CI) and passed 6 of 6 alone: `test_read.py::test_ctrl_c_is_a_plain_keyboard_interrupt_and_leaves_no_file` and `test_two_ctrl_c_end_the_process_at_once`. They depend on timing; the fix makes them deterministic.

The Rust test `the_rate_limiter_reads_every_byte_once_at_the_rate_it_is_given` depends on timing too: it turned `main` red in #600 and no issue named it.

**Acceptance criteria**
- [ ] The call returns only after the job's clean-up; a test stops the read at every progress event, many times under load (all cores busy), and finds only the input, the old output and what the stop event names: the job's directory once a phase that keeps work has ended, and `NAME.eg.partial` once `building` has (`docs/ux-contract.md` C-3, G-18: a stop by the progress function keeps finished phases as `Ctrl-C` does). A stop at the first event leaves only the input and the old output.
- [ ] The same for the CLI on SIGINT.
- [ ] `test_read.py::test_an_exception_of_the_progress_function_stops_the_call` passes 100 runs in a row; it failed 4 of 30 on `main` at b82b4fb8 (found on PR #616; likely cause: the build commits before it sees the stop the callback asked for).
- [ ] `the_rate_limiter_reads_every_byte_once_at_the_rate_it_is_given` passes under load without a timing margin (it checks what the limiter counts, not the wall clock), or it leaves the required set with an issue ({{#f1-27-pr-runs-what-it-can-break}}).
