---
id: pillai-2014-alice
title: "All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications"
authors: Thanumalayan Sankaranarayana Pillai, Vijay Chidambaram, Ramnatthan Alagappan, Samer Al-Kiswany, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
year: 2014
venue: OSDI 2014 (11th USENIX Symposium on Operating Systems Design and Implementation)
doi: none (USENIX open access; https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai)
record: s2:69879ca2ae33e5e10855f48ab0fa6c4e17ca3770 (DBLP conf/osdi/PillaiCAAAA14)
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2014-pillai-alice.pdf sha256:44dd92938871b09d3233a09ca1234313e920c451863eb85e5cc719b61ccfc18b
read: partial
read_parts: [abstract, §1, §2.2 (Table 1 persistence properties), §3.2 (APM micro-ops, Table 2), §4.2–4.4 (protocols, Table 3, common patterns)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [bornholt-2016-ferrite, mohan-2018-crashmonkey]
---
**Problem and contract.** Which crash states can an application's update protocol reach
on real file systems, and which of them break it? BOB measures persistence properties
of 16 configurations of 6 Linux file systems; ALICE records an application's system
calls and enumerates crash states under an Abstract Persistence Model (APM).

**How it works.** §3.2: logical operations are split into micro-ops: write block (with
special "zeroes" and "random" contents — an allocated but unwritten block holds garbage),
change file size, create/delete directory entry, stdout. The APM states which micro-ops
are atomic and which may reach disk before which. ALICE builds every state allowed,
runs the application's checker, and maps failures to static source lines.

**Results, with their conditions.** 11 applications (LevelDB 1.10/1.15, LMDB, GDBM,
HSQLDB, SQLite, PostgreSQL, Git, Mercurial, HDFS, ZooKeeper, VMware Player). §4.3: 60
static vulnerabilities (156 dynamic), more than 4000 failing crash states; seven
applications lose data, two return silent errors. §4.4.2: three applications need
appends to be **content-atomic** (appended region with garbage breaks them; zeros
instead of garbage still break them). LMDB, PostgreSQL, ZooKeeper need small (< 200 B)
overwrites to be atomic; LMDB's 106-byte meta-page update (§4.2.1). §4.4.4: seven
applications lose durability; six need `fsync` on **directories**; "safe file flush"
(an fsynced file's directory entry persisted too) is assumed by three. Intro: for 7 of
11, durability users expect is not met, "often due to directory operations not being
flushed".

**Limits.** Default APM is weak on purpose (finds the most); some states may not occur
on a given file system (§4.5 checks that). Single machine, Linux 2014.

**Takeaways for Everygraph.**
1. Our `.eg` model is level with ALICE's single-file APM and stronger in one place:
   unsynced writes may land as garbage (`Fate::Garbage`, `tests/container.rs`
   l. 837–890) and the header block is hashed, so we do not need LMDB's atomic small
   overwrite. A set_len that grows the file is modelled as zeros, but every byte up to
   the TOC's end is then written by a write whose fate may be Garbage, so the ALICE
   "size persisted, data garbage" state is covered.
2. Not covered: anything with the **directory**. `everygraph_io::persist`
   (`sink.rs` l. 499–511) renames and fsyncs the destination's parent; the only test is
   functional (`io/tests/container.rs` l. 148–157). Missing: an ALICE-style model test
   of the multi-file protocols — ingest (`NAME.eg.partial` → `NAME.eg`), compaction in
   place, and the m2-13 scratch directory with `manifest.json` "rewritten atomically at
   each phase boundary" (ux-contract R-5). Resume manifests are **not built yet** (no
   manifest code in `crates/`), so this is the moment to write the model: record create,
   write, set_len, fsync(file), mkdir, rename, unlink, fsync(dir); enumerate states with
   un-fsynced directory operations lost and un-fsynced appends as garbage; check that a
   resume uses only phases whose files and manifest entry are both durable.
3. The scratch directory itself is created by `mkdir`; its own entry in the parent needs
   a parent fsync before any phase is "done" — ALICE's most common durability hole.
Cost: ~200 lines of test, a sink and a directory model in memory. Risk: none.

**Safe claims and do-not-claim.** Safe: "unflushed directory operations are the most
common durability hole in real update protocols (ALICE, 6 of 11 apps need directory
fsyncs)". Do not claim our files are "crash-safe on every file system"; say "tested
against an ALICE-like model".

**Citation leads.** Chidambaram et al. "Optimistic crash consistency" (SOSP 2013);
Pillai et al. CCFS (FAST 2017); Zheng et al. "Torturing databases" (OSDI 2014);
Ferrite; ext4 `auto_da_alloc`.

**Decision proposed.** adopt: write the directory/multi-file model test before m2-13
lands; keep the single-file model as is.
