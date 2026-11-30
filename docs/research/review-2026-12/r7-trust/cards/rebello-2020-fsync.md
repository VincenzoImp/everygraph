---
id: rebello-2020-fsync
title: Can Applications Recover from fsync Failures?
authors: Anthony Rebello, Yuvraj Patel, Ramnatthan Alagappan, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
year: 2020
venue: USENIX ATC 2020; extended in ACM TOS 17(2), 2021, doi 10.1145/3450338
doi: none for ATC (USENIX open access; https://www.usenix.org/conference/atc20/presentation/rebello)
record: s2:2423d3b6040c5425c19e92ee58ac1b676c0f6ba9
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2020-rebello-fsync-failures.pdf sha256:81793e13087ca8b5922baa9356cee7c43f51c0c690fe178dc9fedb6f6a1d9c7a
read: partial
read_parts: [abstract, §1–2, §3.3 file-system findings (Table 1), §4.3 application findings (Table 2; LMDB, LevelDB, PostgreSQL), §5 findings #1–#9]
retrieved: 2026-11-30
area: r7-trust
cites: [gunawi-2008-eio, ganesan-2017-cords]
cited_by: []
---
**Problem and contract.** What do ext4, XFS and btrfs do when `fsync` fails, and do five
applications (Redis, LMDB, LevelDB, SQLite, PostgreSQL) recover correctly?

**How it works.** dm-loki injects a write error on chosen blocks (by access pattern, not
time). File systems are studied with micro-workloads; applications with CuttleFS, a FUSE
file system that emulates each file system's post-failure behaviour (page content kept
or reverted, page clean or dirty, error immediate or delayed), with and without page
eviction and application restart.

**Results, with their conditions.** Abstract, §3.3: all three file systems **mark pages
clean after a failed fsync**, so a retry does not write them; ext4 and XFS keep the new
contents in the page cache, btrfs reverts to the previous state; ext4 data=journal may
report the failure late. §4.3, Table 2: Redis ignores fsync errors; LMDB shows
**FalseFailures** — the meta-page sector was persisted though fsync failed on another
sector of that page, the error is reported, and after restart readers see the "failed"
transaction; LevelDB, SQLite, PostgreSQL lose or corrupt data in some modes. §5: #1
behaviour is not uniform; #2 copy-on-write handles failures better; #4 file-system
fault tests do not continue running after the failure; #7 no application retries fsync;
#8 recovery that reads the page cache can use data that is not on disk; #9 application
tests mock return codes instead of injecting block faults.

**Limits.** Linux 5.x, three file systems; single injected fault types; CuttleFS
emulation, not real devices, for the application half.

**Takeaways for Everygraph.**
1. Spec § 8 states the rule (failed write or sync → writer poisoned, sync never retried,
   commit not acknowledged; the protocol relies only on bytes whose sync succeeded).
   `everygraph_io::faults` models both page-cache outcomes (`AfterFailedSync::KeepNew`,
   `Revert`) and `format/tests/faults.rs` l. 148–218 sweeps every operation. Challenge 1g
   is **done**.
2. FalseFailure is real for us too: if the step-4 sync fails, the header may be on disk.
   `a_failed_write_poisons_the_writer_and_the_file_reads_as_before` already expects
   generation 2 when the failure is at the header write or the last sync
   (`tests/container.rs` l. 1268–1276). So the CLI must say "outcome unknown", never
   "not written". Test: a CLI-level fault run that fails the last sync and checks the
   message.
3. Gap (#4, #8): `Faulty::sync` sets `durable = read_all(inner)` after a **successful**
   sync (`faults.rs` l. 200–205). After a KeepNew failure, a later successful sync would
   therefore count never-written pages as durable — the opposite of Linux, where those
   pages are clean and stay unwritten. Our tests stop at the failure (the writer is
   poisoned; the follow-up writer runs on a plain `MemorySource`), so this optimistic
   rule is never exercised. Fix: track "clean but not durable" ranges after a failed
   sync; a later sync makes them durable only if rewritten. Then test: fail sync k, open
   a new writer on the **same** Faulty sink, commit, crash; the crash image must read as
   the new commit or the last good one. The spec argues it holds (a commit rewrites every
   byte past the committed end); this makes it a test.

**Safe claims and do-not-claim.** Safe: "after a failed fsync Linux file systems mark the
pages clean; a retried fsync proves nothing (Rebello et al. 2020)". Do not claim we tested
on real failing devices.

**Citation leads.** PostgreSQL "fsyncgate" thread (2018); Jaffer et al. FAST 2019
(dm-inject); FreeBSD re-dirty behaviour; TOS 2021 extension.

**Decision proposed.** adopt the Faulty durability fix and the continuation test (small).
