---
id: ganesan-2017-cords
title: "Redundancy Does Not Imply Fault Tolerance: Analysis of Distributed Storage Reactions to Single Errors and Corruptions"
authors: Aishwarya Ganesan, Ramnatthan Alagappan, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
year: 2017
venue: FAST 2017 (15th USENIX Conference on File and Storage Technologies); extended in ACM TOS 2017
doi: none for FAST (USENIX open access; https://www.usenix.org/conference/fast17/technical-sessions/presentation/ganesan)
record: s2:4bbd9d77460a14a628119d05332360c5d78df8d3
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2017-ganesan-cords.pdf sha256:228845e4e684d8cdd65e4277ef5363286b6a0c9d9e20b2ae2bbe765dcecf063a
read: partial
read_parts: [abstract, §1, §2.1 (fault model, Table 1), §3 (errfs), §4.2 observations #1–#5, §4.3 file-system implications]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** How do replicated storage systems (Redis, ZooKeeper,
Cassandra, Kafka, RethinkDB, MongoDB, LogCabin, CockroachDB) react to **one** file-system
fault on one node: a block corrupted (zeros or junk), a read EIO, a write EIO or ENOSPC?

**How it works.** errfs, a FUSE file system, injects exactly one fault into one block of
one file per run of a workload (errbench); outcomes are classified locally and globally.

**Results, with their conditions.** §2.1 (cited field data): 8.5% of near-line disks
develop latent sector errors; btrfs and ZFS turn corruption into EIO. §4.2: #2 faults are
often undetected or turn into crashes; #3 redundancy is underused — one fault can cause
data loss or unavailability; **#4 crash and corruption handling are entangled**:
RethinkDB, on a metablock checksum mismatch, runs crash recovery and rolls back an
acknowledged transaction; Kafka treats a corrupt log entry as a crash and truncates all
later data; #5 corruption can spread to intact replicas (Cassandra read repair, Redis
resync).

**Limits.** Single faults only; distributed systems, not single files; 2016 versions.

**Takeaways for Everygraph.**
1. #4 is now handled in our spec: a damaged newest TOC falls back **and says so**, and
   `Writer::update` refuses a recovered file unless `update_recovered` is called (spec
   § 7–8; tests `an_unreadable_newest_table_opens_the_older_commit_and_an_update_needs_consent`
   and `a_crash_while_committing_to_a_recovered_file_leaves_the_older_or_the_new_commit`,
   `tests/container.rs` l. 603, 1170). Challenge 1c and 1d of the earlier review are done.
2. One read EIO on a header block no longer hides the other block
   (`one_unreadable_header_block_does_not_hide_the_other`, l. 573) — CORDS' EIO model.
3. Gap: corruption of a **section** in the newest commit (a lost or damaged section write
   behind an intact TOC) is not a fallback case: the file opens at the newest generation
   and the damage shows only at `verify` or use. That is the right behaviour (no silent
   rollback), but the CLI and Python must report it as damage, never as "older data".
   Test: flip a byte in a section of the newest commit, run every read command, expect a
   typed damage error naming the section.

**Safe claims and do-not-claim.** Safe: "treating corruption as a crash rolls back
acknowledged data (CORDS #4: RethinkDB, Kafka)". Do not claim CORDS tested single-file
formats.

**Citation leads.** Bairavasundaram et al. (latent sector errors, SIGMETRICS 2007;
corruption, FAST 2008); Alagappan et al. "Protocol-aware recovery" (FAST 2018);
Prabhakaran et al. IRON file systems (SOSP 2005).

**Decision proposed.** adopt (done for headers/TOC); add the section-damage reporting test.
