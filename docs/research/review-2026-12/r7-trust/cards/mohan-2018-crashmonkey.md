---
id: mohan-2018-crashmonkey
title: Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing
authors: Jayashree Mohan, Ashlie Martinez, Soujanya Ponnapalli, Pandian Raju, Vijay Chidambaram
year: 2018
venue: OSDI 2018; extended in ACM TOS 2019
doi: none for OSDI (USENIX open access); arXiv 1810.02904
arxiv: 1810.02904
record: s2:2fce5f616140790a8b3de438c3c159a618a53681
fulltext: https://www.usenix.org/conference/osdi18/presentation/mohan (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2018-mohan-crashmonkey.pdf sha256:9c40ba65270483ab7802ffc32acb1860b1f9f19d541309ea721415def2d46128
read: partial
read_parts: [abstract, §1, §3 bug study, §4 B3 bounds and limits, §5 ACE phases, §6.1–6.3 results and performance]
retrieved: 2026-11-30
area: r7-trust
cites: [pillai-2014-alice]
cited_by: [leblanc-2023-chipmunk]
---
**Problem and contract.** Test file systems for crash-consistency bugs without kernel
annotations. Bounded black-box crash testing (B3): enumerate all short workloads in a
bounded space and crash only after persistence points (fsync, fdatasync, sync).

**How it works.** §3: a study of 26 reported bugs: all needed a crash right after a
persistence point; most needed ≤ 3 core operations on a few files from a small initial
image. ACE generates every workload in those bounds (phases: operations, arguments,
persistence points, dependencies); CrashMonkey records block I/O with a wrapper device,
replays it up to each persistence point, and checks only what was explicitly persisted.

**Results, with their conditions.** 3.37 million workloads per file system in two days
on 65 Chameleon nodes (48 h, Linux 4.16); 24 of the 26 known bugs reproduced; 10 new
bugs, all in btrfs and F2FS; none new in ext4 or xfs (abstract, §6.1).

**Limits (§4.4).** No guarantee of finding all bugs; no crash inside an operation (the
authors note 2^n states per n-block operation); kernel module and root needed.

**Takeaways for Everygraph.** Our in-process model already crashes *inside* the write
sequence at every op (stronger than B3's after-persistence-point crashes) and is cheap.
B3's lesson that transfers is the **small scope**: short exhaustive workloads find most
bugs. Our m2-13 resume tests should be exhaustive over short phase sequences (≤ 3 phases,
crash at every op, resume under another thread count and budget), not random long runs.
Not for CI: kernel module.

**Safe claims and do-not-claim.** Safe: "all 26 studied file-system crash bugs needed a
crash after a persistence point; small bounded workloads reproduced 24 (Mohan et al.)".
Do not claim B3-style coverage for our container: we test our protocol, not file systems.

**Citation leads.** Chipmunk; Hydra (Kim et al. SOSP 2019); dm-log-writes; Jaffer et al.
2019.

**Decision proposed.** monitor; adopt the small-scope rule for m2-13 tests.
