---
id: leblanc-2023-chipmunk
title: "Chipmunk: Investigating Crash-Consistency in Persistent-Memory File Systems"
authors: Hayley LeBlanc, Shankara Pailoor, Om Saran K R E, Isil Dillig, James Bornholt, Vijay Chidambaram
year: 2023
venue: EuroSys 2023
doi: 10.1145/3552326.3567498
record: crossref:10.1145/3552326.3567498
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2023-leblanc-chipmunk.pdf sha256:0dada65d2afc07cf4472751921fd36e6a280105e8e0d027ea0c198b8a4b1160b
read: partial
read_parts: [abstract, §1–2, §3 design (in-flight writes, crash-state construction), §5 observations (Table 2), §5.1.2 subset sizes]
retrieved: 2026-11-30
area: r7-trust
cites: [mohan-2018-crashmonkey]
cited_by: []
---
**Problem and contract.** Find crash-consistency bugs in persistent-memory (PM) file
systems, including crashes in the middle of a system call, with ACE and Syzkaller as
workload generators.

**How it works.** Logs every store, flush and fence to PM (kprobes/uprobes); between two
fences, in-flight writes may persist in any subset; each crash state is the last
persistent state plus a subset of in-flight writes; recovery runs, then an oracle checks
the state and that the file system is still usable.

**Results, with their conditions.** 23 new bugs in five PM file systems (abstract). §5.1.2:
of the 11 bugs needing a crash mid-system-call, **10 appear by replaying a single
in-flight write** onto the last persistent state; the other needs two. So Chipmunk
enumerates subsets in increasing size and caps it (max in-flight seen: 20 writes in some
PMFS calls). Table 2: many bugs are logic/design bugs; **rebuilding volatile state at
recovery** is a frequent source (9 bugs); short workloads suffice.

**Limits.** PM-specific (stores and fences, not blocks); kernel tracing.

**Takeaways for Everygraph.**
1. Our `crash_images` enumerates nothing/everything, prefixes, suffixes, **each write
   alone**, tears, garbage and 12 random subsets per step (`tests/container.rs`
   l. 895–980). Missing relative to Chipmunk: **every pair** of pending writes. A commit
   window has few writes (sections + TOC + set_len), so all pairs cost little. Add them.
2. Recovery-rebuild bugs: our open rebuilds nothing volatile beyond the TOC, so the
   class is small for `.eg`. It will not be small for m2-13 resume (phase state rebuilt
   from the manifest and kept files): test recovery from every crash image of the
   manifest protocol, then crash again.
3. Double crash: `crash_recover_commit_crash` (l. 1145–1167) crashes the second update at
   every step, but takes only two first-crash images (everything written; nothing pending)
   at every second step. Extend to the torn and garbage first-crash images: they leave
   uncommitted bytes past the committed end, which the second commit must overwrite.

**Safe claims and do-not-claim.** Safe: "10 of 11 mid-call PM crash bugs need only one
replayed in-flight write (Chipmunk)". Do not transfer counts to block devices.

**Citation leads.** SquirrelFS (LeBlanc et al. OSDI 2024: typestate for ordering);
Vinter (ATC 2022); Witcher (SOSP 2021); Yat (ATC 2014).

**Decision proposed.** adopt (pairs; wider double-crash images); cost: seconds of test.
