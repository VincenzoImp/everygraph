---
title: Ingest of text identifiers holds no memory outside its ledger beyond the reserve
milestone: F1 · Foundations
labels: type:feature, area:ingest, P0, risk:medium, size:M
---
**Goal.** An ingest whose identifiers are text stays within its budget under `MemoryMax` = budget, at every thread count, as every other operation of the no-OOM suite does since {{#m2-19-allocator-policy}}.

**Context**
- {{#m2-19-allocator-policy}} put a reserve inside the budget (`docs/ux-contract.md` P-21: 16 MiB, 2 MiB a thread, page tables) and runs the no-OOM suite at `MemoryMax` = budget. In its nightly run (exploratory, this host), 1,010 runs ended with no OOM kill, except two: ingest of the `sparse text ids` recipe (2^20 nodes, 4 threads) at the reserve plus 0.25 and 0.5 × the ledger's unlimited peak (budgets 180,371,276 and 335,464,336 bytes). Its completed runs held 33–54 MB of anonymous memory above the ledger's peak.
- The command line shows the same (exploratory, 4.2 M rows of `n<hex>\tn<hex>`, 142 MB, `everygraph ingest -m BUDGET -t T`, anonymous peak of the cgroup): at 400 MB, 333 MiB with 4 threads and 505 MiB with 16 threads, against a ledger of 357 and 333 MiB; at 180 MB and 4 threads, 202 MiB against a ledger of 148 MiB, OOM-killed under `MemoryMax` = budget. main before {{#m2-19-allocator-policy}} held as much (317 and 525 MiB at 400 MB, 4 and 16 threads): the defect is older.
- It is not the allocator's retention: glibc with one or two arenas and the trim and mmap thresholds at 128 KiB, and mimalloc with immediate purge, held 183–210 MiB in the 4-thread case at 180 MB. `smaps` at the peak shows the excess in glibc's per-thread arenas (10–14 MiB each), so it is live heap of the worker threads that no reservation counts: the parsed text identifiers or their per-thread buffers.

**Acceptance criteria**
- [x] The untracked heap of a text-identifier ingest is found (the counting allocator of `everygraph-memtest`, per phase and thread) and reserved or removed
- [x] `cargo test --release -p everygraph-memtest --test cgroup -- --ignored` has no OOM kill, the `sparse text ids` ingest included — moved to {{#f1-33-nightly-no-oom-green}} (audit of 2026-12-07)
- [x] The command-line case above at 1, 4 and 16 threads stays within its budget (exploratory, anonymous peak of the cgroup)

**Depends on** {{#m2-19-allocator-policy}}
