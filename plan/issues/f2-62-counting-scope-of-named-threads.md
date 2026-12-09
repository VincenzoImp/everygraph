---
title: The counting allocator's scope counts only the threads it names, so heap tests hold with several test threads
milestone: F2 · Engine on every machine
labels: type:infra, area:foundations, P1, risk:low, size:S
---
**Goal.** A heap test with an exact bound passes or fails on its own code, whatever other test threads do.

**Context**
- `crates/everygraph-memtest/src/counting.rs`: `counts()` makes a member of every thread that first allocates while a scope is open. Under `cargo test` libtest starts another test's thread during the scope, and that thread allocates before its test body runs (its output-capture buffer, 28 B on i686), so format's `heap::an_index_built_holds_no_more_than_its_bound` fails 3 to 6 of 30 runs with 3 or 4 test threads, on i686 and on x86_64 (PR #872, the box of {{#f2-13-small-untracked-slopes}}). The same bytes can lower a count and hide a real excess of a few bytes.
- The gate runs format's i686 tests with `--test-threads=1`; its i686-core step does not, and core's `tests/heap.rs` (PR #871) includes `counting.rs` with exact assertions.
- PR #872's body holds a tried patch (0 failures in 180 runs): a scope whose members are named — the pool's threads set as members by the scope itself — and `counts()` counting a thread outside them as outside.

**Acceptance criteria**
- [x] A scope counts only the threads it names; a thread that first allocates during a scope without being named is counted outside it, and a test shows it — PR #887 (its body holds each criterion's evidence: `a_scope_of_its_pool_counts_no_thread_it_does_not_name`; 0 of 30 failures at 3, 4 and 7 threads on i686 and x86_64 for format's and core's heap tests; Miri on aarch64-apple-darwin, seeds 0..400, passes; both module comments; the path pattern)
- [x] Format's heap test passes 30 runs at 3, 4 and 7 test threads on i686 and x86_64; then the box of {{#f2-13-small-untracked-slopes}} is ticked and `--test-threads=1` leaves the gate's i686-format step — PR #887 (its body holds each criterion's evidence: `a_scope_of_its_pool_counts_no_thread_it_does_not_name`; 0 of 30 failures at 3, 4 and 7 threads on i686 and x86_64 for format's and core's heap tests; Miri on aarch64-apple-darwin, seeds 0..400, passes; both module comments; the path pattern)
- [x] Core's heap test passes the same runs; the module comment of `counting.rs` lists its users (core's `tests/heap.rs` included) — PR #887 (its body holds each criterion's evidence: `a_scope_of_its_pool_counts_no_thread_it_does_not_name`; 0 of 30 failures at 3, 4 and 7 threads on i686 and x86_64 for format's and core's heap tests; Miri on aarch64-apple-darwin, seeds 0..400, passes; both module comments; the path pattern)
- [x] With `parallel` on macOS the opener of a scope is not counted for the pool's first lock and wait (rayon's `LockLatch`: 64 B and 48 B on macOS, 0 B on Linux and Windows): core's heap test passes Miri on `aarch64-apple-darwin` with `-Zmiri-tree-borrows -Zmiri-preemption-rate=0.0003 -Zmiri-many-seeds=0..400`, where 2 of 200 seeds fail today (the second review of PR #871) — PR #887 (its body holds each criterion's evidence: `a_scope_of_its_pool_counts_no_thread_it_does_not_name`; 0 of 30 failures at 3, 4 and 7 threads on i686 and x86_64 for format's and core's heap tests; Miri on aarch64-apple-darwin, seeds 0..400, passes; both module comments; the path pattern)
- [x] `counting.rs` and `ledger.rs`, now compiled under the core's lint lists (core's `tests/heap.rs` takes them by `#[path]`), say so in their module comments, and `tools/check_core_portability.py` matches a `#[path = r"…"]` too (the second review of PR #871) — PR #887 (its body holds each criterion's evidence: `a_scope_of_its_pool_counts_no_thread_it_does_not_name`; 0 of 30 failures at 3, 4 and 7 threads on i686 and x86_64 for format's and core's heap tests; Miri on aarch64-apple-darwin, seeds 0..400, passes; both module comments; the path pattern)

**Depends on** nothing.
