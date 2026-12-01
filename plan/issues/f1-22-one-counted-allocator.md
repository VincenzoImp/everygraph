---
title: One counted allocator in the CLI and the Python module
milestone: F1 · Foundations
labels: type:feature, area:foundations, P0, risk:high, size:M
---
**Goal.** Memory the engine allocates outside its ledger is a count, not a guess: the CLI and the Python extension use the same allocator, large blocks come from the budget's pages, and a counting layer reports "allocated − ledger" as a run fact. The reserve of ADR 0031 becomes a checked count.

**Context.** The planner's design review (`docs/research/planner-review-2026-12/review.md` § 1.6) and PRs #546 and #576: glibc keeps freed blocks per thread (arena retention), so a run inside its ledger can still be killed (directed ingest at 16 threads, PR #576). A process-wide `mallopt` pin helps the CLI only, overrides the user's `GLIBC_TUNABLES`, and is rejected for Python by ADR 0031. The reserve (16 MiB + 2 MiB a thread) "rests on one host above 4 threads" (P-21).

**Design.** Production practice first: Polars ships its own global allocator in its Python wheel (jemalloc or mimalloc by platform); DuckDB and ClickHouse use their own allocators with per-query accounting. Choose one allocator with a measured comparison (retention under many threads, speed of the kernels and ingest, wheel size, platforms incl. Windows, macOS and wasm32), make it the global allocator of the `everygraph` binary and of `everygraph._native`, and wrap it with a thread-cheap counting layer. Amend ADR 0031 (the reserve) and record the choice.

**Acceptance criteria**
- [ ] The comparison in the PR: at least two allocators against glibc, interleaved A/B on ingest and three kernels at 1 and 16 threads, plus retained bytes after a run (exploratory).
- [ ] The CLI and Python use the chosen allocator; `allocated − ledger` is a run fact, and the no-OOM suite asserts it stays under the reserve.
- [ ] The directed ingest cases of PR #576 run without any `mallopt` setting, at 1, 4 and 16 threads, with no OOM kill.
- [ ] The build's allowance for heap blocks that glibc keeps (`build::KEPT`, `text blocks the heap keeps`, PR #576) is removed: the counted allocator gives them back.
- [ ] ADR 0031 amended; P-21's reserve derived from the counted figure.

**Starting point.** PR #576's round-2 comment holds a prototype (`everygraph_io::Heap`, a `GlobalAlloc` that maps blocks of 128 KiB or more, no dependency, no counting layer): 0 OOM kills in 66 cells against main, 0 of 21 directed 16-thread builds, 0 in Python; and the measurement that 25 call sites still free blocks of 128 KiB or more from the global allocator, so pages for every buffer cannot work alone.

**Depends on** {{#f1-20-ingest-many-threads-in-budget}}, {{#f2-32-mapped-copy-reads-ahead}}
