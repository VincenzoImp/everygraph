---
title: Every written byte of the product is counted, and the written-pages bound has no gaps
milestone: F2 · Engine on every machine
labels: type:feature, area:foundations, P1, risk:medium, size:S, correctness
---
**Goal.** No path of the product writes through the page cache without counting its bytes, and the edge cases of the written-pages bound that PR #606 left are closed.

**Context.** PR #606 counts the unsynced written bytes of every `everygraph-io` writer in the process budget and writes them back when a write passes the room. Its Tier 2 review and the author's fixes left these (review comment 7438754651, answer 7439370460):
- The CLI table export (`everygraph-cli/src/table.rs`, `write`, `File::create`) writes without the counted writer.
- `Budget::within` reserves the claim before `unclaimed += claim`, so the first give-back counts the whole claim as held (an overcount).
- The room of the written pages is global and is not reset when a root is dropped.
- A write to a pipe or FIFO fails with `ESPIPE`/`EINVAL` from the writeback. The pipe probe in `crates/everygraph-io/tests/written.rs` relies on that error: a fix needs another probe.
- NFS unstable pages are not named in the list of memory outside the ledger.
- Two threads that write one file can pass the room by two pieces, not one.
- No audit yet of callers that hold their own lock across a root's `try_reserve` (it now gives kept memory back after the claim lock).
- The cap of sealed files that keep a handle (a quarter of the soft `RLIMIT_NOFILE`) has no test. A sealed file keeps its slot and its handle until its map is dropped, even after a give-back wrote it back: a merge that holds 256 spill maps at a limit of 1024 makes every later seal wait for the drive (the cap of sealed handles in `io/src/written.rs`; speed only, the bound holds).
- When a give-back holds the file at that moment, `into_file` duplicates the handle (`try_clone`); with no free file handle, `into_file` or `BlockWriter::finish` fails although the data is complete (`Written::into_file`).

**Design.** Route the table export through the counted file writer. Fix the order in `within`. Make the room per root. Treat a non-seekable file as written through (no writeback, count released at once) and change the probe. Name NFS in ADR 0031's list. State the two-piece overshoot in the bound, or fix it if the fix is one lock. Audit the callers of a root's `try_reserve`. Test the cap with a lowered `RLIMIT_NOFILE` in a child process.

**Acceptance criteria**
- [x] A sink releases its claim on a file before it closes the file: today it closes first, so an unlinked file's inode can be reused by another sink of the same process while the stale (dev, ino) claim is still held, and the new sink fails with a spurious `ResourceBusy` ("another sink of this process is writing it"); seen 4 times in about 75 runs of io's `all` binary under `cargo test` (review of PR #850). A correctness finding — PR #882: the claim lives in `Written` and is released first in its drop, in the owner's thread; `a_freed_inode_is_never_held_by_the_claim_of_a_sink_that_ended` (fails 3 of 3 on the base) and the 400-round reopen test of tests/written.rs
- [ ] The EPERM guard of `sys/cache.rs` is reached under a seccomp filter in an unprivileged child (no_new_privs): a test that installs one (the io mutant audit, PR #850)
- [ ] `persist`'s directory sync survives a power cut (a test that cuts between the rename and the sync); `open_alone` has a hook between the open and the lock; `reopen_direct` is tested on a disk file system that refuses O_DIRECT (the io mutant audit, PR #850)
- [ ] Calls that write (a stored result, `export`, `save`, `compact`, a materialized view) check P-5's disk checks before any work: their scratch and output upper bounds against the free space of the directories they write, refused with `InsufficientDisk` (exit status 4) naming the directory and the bytes; the plan shows the scratch and output it counts (P-5, P-18; the ingest's own checks are {{#f1-39-ingest-holds-what-it-plans}}'s; moved from {{#f1-36-planner-v2-leftovers}}, 2026-12-06)
- [x] The table export's bytes count in the budget: a test writes a table under a small budget and the written-pages count rises and falls — PR #881: every format writes through the counted `AppendSink`; `tests/written.rs` shows the count rise and fall
- [ ] Each item of the Context is fixed with a test, or stated in ADR 0031 with its reason
- [x] The audit of `try_reserve` callers is in the pull request: each caller, the locks it holds, and the result — PR #882's body: each caller, its locks and the result (no deadlock; seven places delay others, in plan/LATER.md)
- [ ] A map with no handle (a whole-file map, a settled sealed spill file) releases its claim before its unmap frees the inode of an unlinked file, as a sink now does (PR #882's report) — seen as a flaky ingest test: `resume::a_stop_at_each_phase_continues_to_the_same_bytes_on_every_oracle_graph` fails with `ResourceBusy` "a live MmapSource of this process maps the bytes" (1 of 3 runs on dev, the review of PR #897)
- [ ] A writeback error that a give-back meets is kept and returned by the file's next write, settle or sync, so no sink is renamed as durable after it (`Shelf::give_back` ignores it and `sync_file_range` consumes it on the shared file description; the second review of PR #881). A correctness finding
- [ ] The room told to the written pages never exceeds `limit - held` under concurrent claims, releases and raises: `held()` reads `used` and `unclaimed` apart (a torn read told 430 where the bound was 400, within a second of stress, on dev too) and the last store wins though computed from older state (a blocked `room` left 1,000 beside 400 held); `Shelf::room` in io repeats the pattern. One atomic for held, read again after the store (the review of PR #898). A correctness finding
- [ ] `within`'s `give_back_kept()` is removed (a no-op since PR #898); io's `written.rs` doc and ADR 0031 say the room after the last root is dropped stays the one it told and that `raise_to` and a release into a claim also tell it; the paragraph rewrapped (the review of PR #898)
