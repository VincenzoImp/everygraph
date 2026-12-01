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
- [ ] The test that no refusal comes after the cut (`build::tests::every_budget_gives_the_same_bytes_or_a_refusal`) also fails when the memory after the reads is overstated by a small factor.

**Left after PR #576**
- The plan's smallest budget leaves out per-node state that it cannot know before the input is read: the index builder, the bucket of the longest list, and the spill buffers of many rounds. An ingest with a budget between the named smallest and the true smallest is refused after `identifiers`. Measured on the case above (exploratory, bisection to 2 MB): the plan names 34.3, 74.7 and 236.2 MB at 1, 4 and 16 threads; the smallest budgets that finished are 174.5, 180.3 and 238.9 MB. The fix is one of two. The plan can use an upper bound from counts known before reading. Or the build can check at the end of `identifiers`, with the real counts, and refuse there with the smallest budget.
- The test above survives a mutant that doubles `Work::after` (`build/lists.rs`): at its sizes the bounds have more margin than that. Tighten it at a size where the margin is small.

**Depends on** {{#f1-19-ingest-untracked-memory}}
