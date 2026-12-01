---
title: Flaky tests under load: heap and retention bounds, file locks in cargo test
milestone: F2 · Engine on every machine
labels: type:infra, area:engine, P1, risk:low, size:S
---
**Goal.** Tests that fail without a code change are fixed at their cause, so a red CI always means a real failure.

**Context.** Test `readers_hold_no_more_heap_than_they_reserve` (from PR #202, now in `everygraph-memtest`) failed in 1 of 6 runs on an unmodified main head at load about 40, and in 3 of 13 mutant runs during the review of PR #220 (comment 7183716406). A test that fails without a code change hides real failures. Two more seen during PR #236: `everygraph-ingest` `tests/retention.rs` went about 10 MB over the ledger on a CI runner against an 8 MB limit (2.7 MB or less in three local runs); and three tests in `everygraph-io` `tests/container.rs` got `ResourceBusy` under `cargo test` (all tests in one process) and passed when rerun alone. A likely cause is that a child process spawned by another test inherits the open file and its lock until it calls `exec`.

**Status.** Done. PR #299 fixed three other tests that failed without a code change: the Leiden fast-mode gate on `planted-20x100-80-8`, `a_failed_warm_up_writes_its_measurement`, and `a_timed_out_run_counts_the_reads_of_its_orphaned_children`. The three tests named above were fixed at their cause:
- Heap test (PR #251): rayon threads that had not started yet. A thread allocates its state when it first runs, and the old test ran on the lazily started global pool, so a thread that started during a measurement counted against the readers. The test now runs in `everygraph-memtest` under `probe::alone`: its own process (one test in the binary), a pool of four threads that have all run a task before the measurement.
- Retention bound (PR #270): the test subtracted the ledger's peak from the anonymous peak, and the two peaks fall at different moments. It now reads the excess once the build has returned.
- Lock tests (PR #270): a child that another thread starts holds a copy of every open file until `exec`, and a `flock` lasts while any copy lives. A `FileSink` now releases its lock when it is dropped; regression test `sink::tests::a_dropped_sink_leaves_no_lock_on_a_copy_of_its_file`.

**Method**
- [x] Find the source of the variance: the counting global allocator also counts allocations of other test threads in the same process (nextest runs one test per process, `cargo test` does not), rayon's pool growing lazily, or a reader pool whose size depends on timing
- [x] Make the test measure only what it owns (a dedicated process, or allocations tagged by thread), not a looser bound
- [x] Same for the retention bound; for the lock tests, open files close-on-exec or spawn children before files are opened, and show `cargo test` passes
- [x] Run each 50 times under load in a loop; zero failures
- [x] The two harness OOM tests (`an_exploratory_run_records_every_field`, `a_failed_warm_up_writes_its_measurement`) run without retries since PR #336; if either fails on CI without a code change, it goes into the quarantine filter (CONTRIBUTING.md "CI" rule 8) with the run named here

**Acceptance criteria**
- [x] The cause of each flaky test is named in the pull request.
- [x] The 50-run loop under load passes for each, and `cargo test` (one process) passes for the lock tests.

**Pointers.** `crates/everygraph-memtest/tests/readers.rs`; `crates/everygraph-kernels/src/edge_map/source.rs`.
