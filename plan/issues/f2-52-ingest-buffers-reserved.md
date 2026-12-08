---
title: Every buffer an ingest holds is reserved before it is filled, and the dictionary names the read that failed
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P0, risk:medium, size:M, correctness
---
**Goal.** No buffer of the build, its sample, its reader or its identifier dictionary (build, verification, renumbering) is outside the ledger. And a failed read inside the dictionary says whether the input or the scratch space failed.

**Context**
- Left by {{#f1-39-ingest-holds-what-it-plans}} and {{#f2-12-dictionary-untracked-heap}} (PR #690), split from {{#f2-41-dictionary-leftovers}} on 2026-12-08: there the late refusals, here the reservations.
- {{#f2-12-dictionary-untracked-heap}} left per-thread key buffers of at most 64 KiB in `Dictionary::verify` (used by `verify --deep`) and in `renumber` for the slot layout with variable-width keys; the list of spilled runs is not reserved (about 100 to 250 bytes per spill, so it grows with the input over the budget); ADR 0008's line on the prefix index's key buffer no longer holds.
- {{#f1-10-defects}} (PR #555) sent every scratch read of the build to `BuildError::Scratch`. Inside `crates/everygraph-ingest/src/ids/`, `DictionaryError::Read` still holds both kinds of read, so a user whose scratch disk fails is told that the input could not be read (merged from {{#f2-23-dictionary-read-errors}}, 2026-12-08).

**Design.** Reserve the per-thread key buffers with the call's holders; reserve the spilled-runs list as it grows; amend ADR 0008. Split `DictionaryError::Read` by the file that was read and map the scratch one to `BuildError::Scratch`: no new error kind visible to the user.

**Acceptance criteria**
- [ ] A build counts the kernel memory of the files it reads and writes: friendster ingest, cold, 4 threads, under MemoryMax = 4.5 GB completed with a kernel peak of 200.7 MB (page tables of the mapped scratch up to 106.4 MB, slab up to 184.8 MB) against a reserve of about 33 MB; it did not fail only because about 1 GB of the budget stayed unused (the review of PR #846). A correctness finding
- [ ] The callers of `Sample::of` (py `read.rs`, `read_input` and the plain-copy sample) pass the call's `Memory` (`Sample::within`), so the sample is inside the call's budget (PR #754; memtest's `KNOWN` is empty since the F1 close)
- [ ] The callers of `TextReader::open` in the CLI, the host, Python and `Job::plain` use `open_within` (the reserved layout sample), as memtest does (PR #775)
- [ ] The reader's `Layout` holds its header names inside a reservation after the open (12.5 MB for 500,000 columns today; `Layout::header` is public and the host reads it) (PR #780)
- [ ] The counting-allocator test of a dictionary covers `verify --deep` and `renumber` within its slack
- [ ] The spilled-runs list is reserved; a test with many spills shows it
- [ ] ADR 0008 states the prefix index as built
- [ ] A fault-injection test fails each dictionary read in turn: an input read gives the input error, a scratch read gives `BuildError::Scratch`, and the store is left clean (from {{#f2-23-dictionary-read-errors}})

**Depends on** nothing.
