---
title: The reserve counts what a plan maps and reads through the page cache, for a run and for a build
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:high, size:M, correctness
---
**Goal.** The kernel's terms of the reserve count what a plan holds, not the file's size, and a build counts its files with the same function (ADR 0035, decisions 3 and 4). Then a streamed plan is not refused for page tables and an index that it never holds, a build is not killed by kernel memory that nothing counts, and the smallest budget of a mapped plan does not thrash.

**Context**
- The planner passes the whole graph file as `m` to `everygraph_core::reserve` in every regime (`planner/choose.rs`, `Stage::new`). A graph file of 1 TB is charged 4.26 GB of page tables and index (arithmetic), also by a plan that maps none of it: a refusal of budgets that would run.
- The index term is a bound that a stream does not reach: a direct read of a file of 4 GiB left 4,000 bytes of index, a buffered window about 1 MB, a map 9.8 MB (PR #846 and its review).
- A build calls `reserve` with none of its files: its box below.
- Moved here on 2026-12-08 from {{#f2-48-reports-say-what-ran}} (the index term by regime, the room for file pages) and {{#f2-52-ingest-buffers-reserved}} (the build's kernel memory): one lane on one function, checked by the per-term check of {{#f2-48-reports-say-what-ran}}.

**Design.** `reserve` stays the one function: it takes the bytes the plan maps (page tables) and the bytes it reads through the page cache (the index) in place of the file's size. The constants stay the same on every platform; there is no count per platform (ADR 0035, decision 2). Avoid before count (decision 4): where a charge goes away with the way the engine reads, and an interleaved A/B shows no loss of time, change the read; count only what stays. Memory accounting: one mechanism per pull request (the run's `m`; the build; the room for file pages), each with a Tier-2 review (`docs/WORKER.md` § 7); Fable implements (`CLAUDE.md` § 6).

**Acceptance criteria**
- [ ] A plan's reserve counts the page tables of the bytes it maps and the index of the bytes it reads through the page cache; a part read direct counts in neither, and what a streamed plan still maps (its indexes) is counted. A test for each regime and read mode compares the two terms with the group's `pagetables` and `slab_reclaimable` after a cold run (PR #846's test, extended)
- [ ] The smallest budget that a streamed plan names runs under `MemoryMax` = budget on a cold file several times that budget (com-friendster), and one byte less is refused; a budget between the new and the old smallest of that plan, refused today, runs
- [ ] A build counts the kernel memory of the files it reads and writes: friendster ingest, cold, 4 threads, under MemoryMax = 4.5 GB completed with a kernel peak of 200.7 MB (page tables of the mapped scratch up to 106.4 MB, slab up to 184.8 MB) against a reserve of about 33 MB; it did not fail only because about 1 GB of the budget stayed unused (the review of PR #846). First an A/B of the scratch read by positional reads against its map, and of the input read direct against buffered: what goes away is not counted. A correctness finding
- [ ] A mapped run has counted room for its file pages: at the smallest budget a friendster PageRank run keeps about 16 MB of file pages and the kernel reclaims them about 1,100 times a second (thrash, not OOM) (PR #846). The plan counts the pages its scan needs, or names the stream there
- [ ] The baseline (`tools/baseline.sh`): the plan and `explain` lines change, no result changes, and no budget that ran before is refused
- [ ] `docs/ux-contract.md` P-21 and ADR 0031 say what is built: their sentences on what the planner counts "today" go
- [ ] Tier-2 review of each slice (memory accounting)

**Depends on** {{#f2-48-reports-say-what-ran}}
