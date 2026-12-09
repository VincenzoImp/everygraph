---
title: Every buffer an ingest holds is reserved before it is filled, and the dictionary names the read that failed
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P0, risk:medium, size:M, correctness
---
**Goal.** No buffer of the build, its sample, its reader or its identifier dictionary (build, verification, renumbering) is outside the ledger. And a failed read inside the dictionary says whether the input or the scratch space failed.

**Context**
- Left by {{#f1-39-ingest-holds-what-it-plans}} and {{#f2-12-dictionary-untracked-heap}} (PR #690), split from {{#f2-41-dictionary-leftovers}} on 2026-12-08: there the late refusals, here the reservations.
- The two readers that hold heap out of proportion to what they decode came from {{#f2-13-small-untracked-slopes}} (2026-12-08): the readers are one lane. The kernel memory of a build's files moved to {{#f2-57-reserve-counts-what-the-plan-holds}} (2026-12-08).
- {{#f2-12-dictionary-untracked-heap}} left per-thread key buffers of at most 64 KiB in `Dictionary::verify` (used by `verify --deep`) and in `renumber` for the slot layout with variable-width keys; the list of spilled runs is not reserved (about 100 to 250 bytes per spill, so it grows with the input over the budget); ADR 0008's line on the prefix index's key buffer no longer holds.
- {{#f1-10-defects}} (PR #555) sent every scratch read of the build to `BuildError::Scratch`. Inside `crates/everygraph-ingest/src/ids/`, `DictionaryError::Read` still holds both kinds of read, so a user whose scratch disk fails is told that the input could not be read (merged from {{#f2-23-dictionary-read-errors}}, 2026-12-08).

**Design.** One pull request per crate lane: a buffer is reserved when it grows with the input, the columns or the threads (ADR 0035, decision 1). Reserve the per-thread key buffers with the call's holders; reserve the spilled-runs list as it grows; amend ADR 0008. Split `DictionaryError::Read` by the file that was read and map the scratch one to `BuildError::Scratch`: no new error kind visible to the user.

**Acceptance criteria**
- [ ] The callers of `Sample::of` (py `read.rs`, `read_input` and the plain-copy sample) pass the call's `Memory` (`Sample::within`), so the sample is inside the call's budget (PR #754; memtest's `KNOWN` is empty since the F1 close)
- [ ] The callers of `TextReader::open` in the CLI, the host, Python and `Job::plain` use `open_within` (the reserved layout sample), as memtest does (PR #775)
- [ ] The reader's `Layout` holds its header names inside a reservation after the open (12.5 MB for 500,000 columns today; `Layout::header` is public and the host reads it) (PR #780)
- [ ] The text reader holds heap in proportion to what it decodes on damaged zstd input: a 34-byte frame with the dictionary-id flag set holds 2.3 MB with 0 rows today, a valid 22-byte file 10 KB (found by the fuzz heap bound, PR #515).
- [ ] The column reader holds no fixed ~16.7 KB per batch for 1-row batches (255 batches hold 4.27 MB today; PR #515).
- [ ] The counting-allocator test of a dictionary covers `verify --deep` and `renumber` within its slack
- [ ] The spilled-runs list is reserved; a test with many spills shows it
- [ ] ADR 0008 states the prefix index as built
- [ ] A fault-injection test fails each dictionary read in turn: an input read gives the input error, a scratch read gives `BuildError::Scratch`, and the store is left clean (from {{#f2-23-dictionary-read-errors}})
- [ ] The cut's `Holders::items` counts the further parts that core's `scatter` now reserves (PR #871): 40 B per segment end of the resident columns, twice while a list grows; today the sixteenth the cut keeps free holds them (the report of PR #871); and the bucket offsets that `scatter` returns to `build/fill.rs` (8 B per resident bucket, about 0.5 MiB at 2^32 nodes), reserved or shown fixed below ADR 0035's 1 MiB (the review of PR #871)
- [ ] The plain copy of a compressed input is written inside the ledger and the plan: `decompress_into`'s 32 MiB window, a zstd group of up to 16 MiB compressed and 16 times that decoded (twice), the 1 MiB writer (read from the code in PR #877's lane, not measured)
- [ ] Phase B of the dictionary build holds its vectors that grow with keys / 2^15 inside a reservation (4,990 B at 262,144 keys, 16,354 B at 1.1 M, 47,580 to 61,424 B at 4.2 M, above the counting test's 32 KiB bound there; `Mphf::parts` grows by doubling) (PR #877's lane)
- [ ] `renumber`'s staging reservation is exact: a seeded staging without its longest key passes the heap test today, hidden by the staging's 2 MiB slack (PR #877's lane)
- [ ] With the cli/host callers, `TextError::Budget` reaches the user as a memory refusal, not as invalid input (`py/src/error.rs::text`, `cli/src/failure.rs::text`) (PR #877's lane)
- [ ] ADR 0008's 83 M-key figure is measured again after these changes (`heap_peak`'s ignored `above_2_26`, a queue job) (PR #877's lane)

**Depends on** nothing.
