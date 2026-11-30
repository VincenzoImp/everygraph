---
id: bornholt-2016-ferrite
title: Specifying and Checking File System Crash-Consistency Models
authors: James Bornholt, Antoine Kaufmann, Jialin Li, Arvind Krishnamurthy, Emina Torlak, Xi Wang
year: 2016
venue: ASPLOS 2016
doi: 10.1145/2872362.2872406
record: crossref:10.1145/2872362.2872406
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2016-bornholt-ferrite.pdf sha256:cef3876c6169527e29dc8032df8236b27d04ce49ff2e8ef653918cab242db148
read: partial
read_parts: [abstract, §1–2, §3 litmus tests (PA, implied-directory-fsync, ARVR, ACVR), §3.5 results (Fig. 3)]
retrieved: 2026-11-30
area: r7-trust
cites: [pillai-2014-alice]
cited_by: []
---
**Problem and contract.** State a file system's crash guarantees precisely, the way
memory models are stated: litmus tests plus formal (axiomatic or operational) models,
checked by enumeration and SMT. Ferrite runs litmus tests on real file systems and can
synthesize the fsyncs a program needs.

**How it works.** A litmus test has an initial part, a main body, and a predicate over
the crash state (`exists?`). Ferrite records block-level I/O of the real file system and
enumerates crash states that the I/O allows (§3, §5).

**Results, with their conditions.** Fig. 3 (Linux 4.1, FreeBSD 10.2, default
configurations): **prefix-append (PA) fails on ext4 data=ordered**, f2fs and ufs2 — after
appending 2500 "a" then 2500 "b", a crash left a 4096-byte file: 2500 "a" and 1596 NULs
(size persisted before data). **Atomic replace-via-rename** without fsync is not
guaranteed by most file systems; **atomic create-via-rename** (destination new) is not
guaranteed even where replace is (ext4's `auto_da_alloc` heuristic covers replace only).
Implied-directory-fsync is tested as its own litmus test.

**Limits.** Default mount options only; enumeration of one recorded trace; 2015 kernels.

**Takeaways for Everygraph.**
1. Our reader trusts the TOC's offsets, never the file length (spec § 7 "Length and
   padding"), so PA's out-of-thin-air zeros after a crash are harmless: they lie past the
   committed end and the header that would point to them is written only after a sync.
   Covered by `a_commit_after_an_abandoned_tail_overwrites_it_and_cuts_it_off`
   (`tests/container.rs` l. 696).
2. Every rename we do must be preceded by fsync of the file (create-via-rename is
   **not** atomic without it) and followed by fsync of the directory. `persist` documents
   "the caller has made the file's content durable first" (`sink.rs` l. 484) — a
   precondition, not a check. Cheapest guard: `persist` takes a token that only a
   finished `Writer::commit` (or an explicit `sync_all`) returns, so the type system
   enforces the order (same idea as Challenge 11's typestate).
3. Litmus tests are the right form for the m2-13 resume protocol: write each guarantee
   ("a phase marked done in the manifest has its files whole") as a litmus predicate
   over the ALICE-style model (pillai-2014-alice takeaway 2).

**Safe claims and do-not-claim.** Safe: "ext4 data=ordered can persist a file's size
before its data (Ferrite, 2500 'a' + 1596 NULs)". Do not claim rename is atomic across
crashes on Linux without fsyncs.

**Citation leads.** Chidambaram et al. "Consistency without ordering" (FAST 2012);
Pillai et al. ALICE; FSCQ (SOSP 2015); Yggdrasil (OSDI 2016).

**Decision proposed.** adopt takeaway 2 (typed precondition) and 3 (litmus form for
resume); 1 is already level.
