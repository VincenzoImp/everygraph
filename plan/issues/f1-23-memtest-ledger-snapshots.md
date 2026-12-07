---
title: The no-OOM suite's ledger snapshots are taken in order
milestone: F1 · Foundations
labels: type:feature, area:foundations, P1, risk:low, size:S
---
**Goal.** `everygraph-memtest`'s untracked-heap tests give the same verdict on a loaded machine as on an idle one.

**Context.** `everygraph-memtest::no_oom untracked_heap_does_not_grow_with_the_graph` failed once inside `tools/ci_local.sh` while the machine was loaded (pagerank/streamed on hubs, 107,094 B in "edge-map decode batch"), then passed 8 of 8 on PR #576's branch and 5 of 5 on `main` (found in PR #576). A likely cause, not confirmed: `crates/everygraph-memtest/src/ledger.rs` stores ledger snapshots that two threads can write out of order, so a snapshot can pair a heap figure with an older ledger figure.

**Acceptance criteria**
- [x] The cause is shown: a test that interleaves the writers deterministically fails before the fix.
- [x] Snapshots pair heap and ledger figures taken at one point; the test passes 50 of 50 under full load (all cores busy). — moved to {{#f1-33-nightly-no-oom-green}} (audit of 2026-12-07)
