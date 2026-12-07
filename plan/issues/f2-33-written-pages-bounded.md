---
title: Written pages not yet on the drive stay within the room beside the ledger
milestone: F1 · Foundations
labels: type:feature, area:foundations, P0, risk:high, size:M
---
**Goal.** On Linux, a process under a cgroup `MemoryMax` equal to its budget is never OOM-killed because of the pages it has written and the drive has not taken yet.

**Context.** The nightly no-OOM job ("no-OOM, nightly sizes", `crates/everygraph-memtest/tests/cgroup.rs`) passed on 2026-11-30 and failed on 2026-12-01 (run 46754306072). `ingest`, `ingest/directed` and `dictionary` on the sparse text identifiers were SIGKILLed at budgets of 181–403 MB. Kernel reports from the GitHub runners (exploratory, diagnostic branches): at the kill, anon 194 MB, file_dirty 18 MB and file_writeback 43 MB, with nothing clean to reclaim (pgscan 2.3 M against pgsteal 13 k), in `ext4_da_write_begin`. Spill files and graph files were written through the page cache, and nothing bounded the bytes not yet on the drive. PR #546 took the harness's 96 MiB slack out of `MemoryMax`, and that exposed the gap. The kills happen on the runners from #551 on, including the branch of #594 (18 of 24 cells killed on one Azure VM). They do not happen on this host, whose NVMe drive keeps up. Production practice: `RocksDB`'s `strict_bytes_per_sync` and `PostgreSQL`'s `backend_flush_after` bound the dirty pages of their writes with `sync_file_range`.

**Design.** Every file that `everygraph-io` writes (`FileSink`, `AppendSink`, `BlockWriter` through the page cache, and `ScratchFile`, the spill files of a job) counts its bytes not yet written back, in one count for the process. `PAGES` counts them with its kept blocks (`everygraph_core::Kept`), so the root budget holds them inside its limit. A reservation that would take the ledger and them above the limit has them written back first. After each change of the ledger, the root gives them the room its limit leaves beside the ledger; the part of a claim not used yet counts as room. A write past half of the room starts the writeback of its file; past the room, the writer waits for the files with the most bytes, down to half of the room. Writeback is `sync_file_range` (data only, not durable). A write is cut into pieces of 256 KiB, which the reserve's term for a thread holds.

**Acceptance criteria**
- [x] On the GitHub runners, the nightly's failing cells complete or refuse, and none is killed.
- [x] The no-OOM suite records the peak of `file_dirty + file_writeback` and fails a run in which the kernel sees more such bytes than the process counts, beyond one piece per thread and the kernel's counter lag. The check fails before the fix.
- [x] A test of `everygraph-io` holds the count within the room on every write path and on every way a file ends, and fails when the writeback or the room is taken out.
- [x] An interleaved A/B of ingest against `main`, on lj and orkut, with intervals.
- [x] ADR 0031 and `docs/ux-contract.md` P-21 state the rule.
