---
title: Direct-I/O bounce buffers are reserved in the ledger
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:S
---
**Goal.** Every buffer that direct I/O allocates is reserved in the process ledger, so a run that reads or writes with `O_DIRECT` stays inside its budget by count, not by the reserve.

**Context.** The second review of PR #546 ({{#m2-19-allocator-policy}}) found two buffers that no reservation covers: the bounce buffer of a direct read (1 MiB per thread, `crates/everygraph-io/src/file.rs`) and the one of a direct write (1 MiB per write, `crates/everygraph-io/src/sink.rs`). At 16 threads that is 16 MiB beside the ledger, which the reserve absorbs today without a count behind it.

**Design.** Take the buffers from the accountant's pages (`AlignedBuf::try_zeroed_in`), as PR #546 does for stream windows; a buffer that does not fit returns the budget error that names the smallest budget.

**Acceptance criteria**
- [ ] The counting allocator shows no heap outside the ledger that grows with threads on a direct-read scan and a direct-write ingest, at 1 and 16 threads.
- [ ] A budget too small for the buffers is refused before the run with the smallest budget.

**Depends on** {{#m2-19-allocator-policy}}
