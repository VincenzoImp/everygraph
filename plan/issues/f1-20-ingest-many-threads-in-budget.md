---
title: Ingest at 16 threads stays inside the budget its plan accepts
milestone: F1 · Foundations
labels: type:feature, area:ingest, P0, risk:medium, size:M
---
**Goal.** A text ingest that the plan accepts at a budget finishes inside it at any thread count: no OOM kill, no refusal after the work has started.

**Context.** Found while testing PR #570 ({{#f1-19-ingest-untracked-memory}}), the same on `main` (1c0fb455): the ptwiki clickstream with a header, repeated 4 times (338 MB of text identifiers, `$EVERYGRAPH_DATA/wiki-clickstream-ptwiki-2024-01/`), `everygraph ingest big.tsv --weight n -m B -t 16` under `MemoryMax=B`. The dry run says it fits, on disk.
- B = 329,998,336: the branch refuses late at "the graph identity", needing 80.1 MB with 75.5 MB left (exit 4); `main` is OOM-killed.
- B = 399,998,976: both are OOM-killed (exit 137) during `building`, after `identifiers`.
- At 4 threads both budgets finish. Two interleaved rounds gave the same results (exploratory).

**Design.** Find what grows with threads in `building` and in the graph identity (the counting allocator of `everygraph-memtest` per phase and thread, as in PR #570), and either reserve it so the plan counts it, or bound it. The plan names the smallest budget that fits at the thread count it chooses, or chooses fewer threads (ADR 0031).

**Acceptance criteria**
- [x] The case above at 1, 4 and 16 threads, at the two budgets above: it finishes (PR #576).
- [ ] The same case at the smallest budget the plan names: it finishes, or it is refused before any work with the smallest budget.
- [x] The nightly no-OOM suite has a text-id ingest cell at 16 threads (PR #576, `WIDE_INGEST`).
- [x] The memory after the reads is checked, not only bounded: `write_lists` asserts in debug builds that it is there once the reads and the resident buckets are given back. A mutant that overstates it by 1.1× fails 22 of the crate's tests (PR #576).

**Left after PR #576**
- The plan's smallest budget leaves out per-node state that it cannot know before the input is read: the index builder, the bucket of the longest list, and the spill buffers of many rounds. An ingest with a budget between the named smallest and the true smallest is refused after `identifiers`. Measured on the case above (exploratory, bisection to 2 MB): the plan names 34.3, 74.7 and 236.2 MB at 1, 4 and 16 threads; the smallest budgets that finished are 174.5, 180.3 and 238.9 MB. The fix is one of two. The plan can use an upper bound from counts known before reading. Or the build can check at the end of `identifiers`, with the real counts, and refuse there with the smallest budget.
- A directed graph whose longest in-list is far longer than its longest out-list is refused after the out-adjacency is written. The cut of the out-adjacency counts no in-degrees, so the in pass's own cut is the first that sees the bucket of the longest in-list. Measured on the case above with `--directed --source curr --target prev -t 4` (exploratory, PR #576): at 120, 140, 160 and 180 MB the build is refused with "needs 139 MB for the largest bucket of lists" after 72 MiB of output, and at 200 and 240 MB it finishes; `main` is refused after the same output at five of these budgets and OOM-killed at 160 MB. The fix counts the in-degrees in the out pass's counting pass (4 bytes a node) and checks the in pass's largest bucket and graph identity at the out cut. Under `--duplicates collapse` or `sum` these counts are an upper bound, so the check there must not refuse what the in pass would fit.
- A directed build at 16 threads is still OOM-killed at some budgets with glibc's allocator, in the command line and in the Python module. glibc raises its mmap and trim thresholds when a large block of the global allocator is freed, and each thread's arena then keeps what it frees, outside the ledger. The budget's pages serve the build's buffers that a ledger counts, but 25 call sites still free blocks of 128 KiB or more of the global allocator: sections parsed whole (the format crate), the columns of a text piece, 5 MB of sampled text, a hash set of std in the command line's plan. Measured on the case above with `--directed` (exploratory, PR #576): at 16 threads and 254–302 MB, 3 of 21 runs were killed (at 256, 262 and 266 MB, anonymous peak 242–250 MiB), and none of 16 with `GLIBC_TUNABLES` holding both thresholds at 128 KiB (peak 183–220 MiB); at 4 threads and 194–302 MB, none of 28. At the peak the thread arenas held 64 MiB, against 11–14 MiB with the tunables. The Python module at 16 threads, with the process budget and `MemoryMax` at 256, 262, 268 and 280 MB, was killed at the first three, and at none with the tunables. `main` refuses these budgets at 16 threads before any work, so the kills are in a range this pull request opened. This waits for {{#f1-22-one-counted-allocator}}, the allocator that the command line and the Python module ship: a prototype whose global allocator maps every block of 128 KiB or more had no kill in 21 runs of the command line at these budgets (peak 182–221 MiB), nor at the four budgets in Python (PR #576).

**Depends on** {{#f1-19-ingest-untracked-memory}}
