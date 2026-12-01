---
title: A read stopped from Python leaves no job directory behind
milestone: F1 · Foundations
labels: type:feature, area:python, P1, risk:low, size:S
---
**Goal.** When the progress function of `eg.read` raises, the call stops and the directory holds what it held before: no `.everygraph-*` job directory is left.

**Context.** `crates/everygraph-py/tests/test_read.py::test_an_exception_of_the_progress_function_stops_the_call` failed once on `main` (9328d7ae) inside a full run of `tools/ci_local.sh`: a `.everygraph-f046…` directory was left beside `e.csv` and `e.eg`. It passed six times out of six when run alone, so it depends on timing: the call likely returns before the job's clean-up has finished, or a worker writes into the job directory after the exception. A file left behind by an interrupted call breaks `docs/ux-contract.md`'s promise that a stopped call changes nothing.

**Acceptance criteria**
- [ ] The call returns only after the job's clean-up; a test stops the read at every progress event, many times under load (all cores busy), and finds only the input and the old output.
- [ ] The same for the CLI on SIGINT.
