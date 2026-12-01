---
title: Copies out of a mapped file read forward, so the kernel reads ahead
milestone: F2 · Engine on every machine
labels: type:feature, area:foundations, P1, risk:low, size:S
---
**Goal.** Copying a range out of a memory-mapped file is as fast into a buffer from the budget's pages as into a heap buffer.

**Context.** Found while fixing PR #576 ({{#f1-20-ingest-many-threads-in-budget}}): `MmapSource::read_at` uses one `memcpy`; glibc copies back to front into a page-aligned destination, and the kernel does not read ahead of a descending access (96,222 of 150,000 major faults one page below the last). Ingest's `checking` phase took 8–12 s against 2 s; `MADV_SEQUENTIAL` made it 23 s. Any allocator that maps large blocks makes the destination page-aligned, so {{#f1-22-one-counted-allocator}} would make the slowdown permanent. A copy page by page, in ascending order, restored 2 s (exploratory; the patch is in PR #576's round-2 comment).

**Acceptance criteria**
- [ ] `read_at` copies in ascending order; the `checking` phase of the PR #576 case takes the time it takes with a heap buffer (interleaved A/B), with a page-aligned destination.
- [ ] Major faults per MiB read stay at the read-ahead rate (a counted test).
