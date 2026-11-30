---
title: Harness: keep a failed warm-up's measurement, count a timed-out run's own I/O
milestone: M3 · Engine and kernels
labels: type:infra, area:bench, P1, risk:low, size:S
---
**Closed by the review of 2026-12.** Done. PR #144 built the first four items (tests `a_failed_warm_up_writes_its_measurement` and `a_timed_out_run_counts_the_reads_of_its_orphaned_children` in `crates/everygraph-bench/tests/harness.rs`). PR #299 built the last: the measuring helper runs in its own child control group, so an OOM kill of the measured command no longer ends the helper.
