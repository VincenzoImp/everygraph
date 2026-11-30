---
id: liu-2017-graphene
title: "Graphene: Fine-Grained IO Management for Graph Computing"
authors: Hang Liu, H. Howie Huang
year: 2017
venue: FAST 2017
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/fast17/technical-sessions/presentation/liu
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/graphene-fast17.pdf sha256:3d8b9d5b0140be94ab65e69f8e397481040a260333c2f3265e92563925a94e0b
code: none read
record: S2:1cefc16d33c2edae687ebe38aef12fd2770ee8c2
read: partial
read_parts: [§ 3.3 asynchronous I/O and direct I/O, § 3.4 conclusion of § 3, § 5 huge pages]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph]
cited_by: []
---
**Problem and contract.** Semi-external graph computing on an SSD array: I/O requests at
fine grain, chosen from a bitmap of active vertices.

**How it works.** 512-byte block granularity and bitmap-based I/O management; requests
merged across nearby blocks; kernel AIO (Linux `libaio`), not POSIX AIO, because POSIX AIO
"forks child threads" (§ 3.3). "Graphene leverages direct IO to avoid the OS-level page
cache during AIO", which skips "copying data to system pagecache and further to user
buffer, i.e., double copy" (§ 3.3, § 5). An upper bound on request size keeps submission
cheaper than polling.

**Results, with their conditions.** Bitmap I/O with 512-byte blocks loads "about 21% less"
than the traditional approach; with AIO, "up to 5GB/s" on an SSD array (§ 3.4). Their
machine; not re-checked.

**Limits.** SSD array, raw lists; the bitmap rule is a fixed threshold.

**Takeaways for Everygraph.**
- Direct I/O to avoid the page cache's double copy: direct support for H1 (synthesis
  § 1.3). Where: #46's planner rule. Test: P1.
- Merging requests near each other is built (PR #254, 16 KiB gap).

**Safe claims and do-not-claim.**
- Safe: Graphene uses direct I/O with kernel AIO to avoid the page cache's double copy.
- Do not claim: a measured cost of the page cache from this paper (it gives none on our
  terms).

**Citation leads.** FlashGraph; G-Store; Graphyti; later bitmap-I/O works (CAVE, Blaze).

**Decision proposed.** adopt as evidence for direct reads (P1 decides).
