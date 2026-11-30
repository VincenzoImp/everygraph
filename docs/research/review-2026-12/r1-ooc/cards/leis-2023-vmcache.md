---
id: leis-2023-vmcache
title: Virtual-Memory Assisted Buffer Management
authors: Viktor Leis, Adnan Alhomssi, Tobias Ziegler, Yannick Loeck, Christian Dietrich
year: 2023
venue: PACMMOD 1(1) (SIGMOD 2023)
doi: 10.1145/3588687
fulltext: https://www.cs.cit.tum.de/fileadmin/w00cfj/dis/_my_direct_uploads/vmcache.pdf
local: /home/tux/graphlab/papers/io-memory/2023-leis-vmcache.pdf sha256:a539b4da3ba46f8b0af396c05cd334a5d726242516871603d55bc11ab34e59be
code: https://github.com/viktorleis/vmcache (not read here)
record: S2:4d441bee67d978ff20047770191507abc2a31b85
read: secondary
read_parts: [the earlier review read it in full (sota-io-memory.md rows and § 2)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: []
---
**Problem and contract.** A buffer manager that uses virtual memory for translation but keeps
control of eviction and I/O (and exmap, a kernel module for fast unmapping).

**How it works (secondary).** A large anonymous virtual range for all pages; a page table of
states; explicit reads into the range; `madvise(DONTNEED)` or exmap to evict.

**Results, with their conditions.** Earlier review: io_uring with 256 in flight per thread
saturates 1.58 M IOPS with 3 threads, where blocking `pread` needs 11 (Fig. 9; their
machine).

**Limits.** Needs `mmap`/`madvise`; not portable to wasm (earlier review).

**Takeaways for Everygraph.** None new: our block cache copies into frames and runs over
`ByteSource`, portable to wasm; #263 found a `pread` pool within 1–6% of io_uring on this
drive.

**Safe claims and do-not-claim.** Safe: vmcache combines virtual-memory translation with
explicit buffer management. Do not claim its IOPS numbers for our drive.

**Citation leads.** LeanStore; Umbra; exmap; Calico and uCache (2026).

**Decision proposed.** reject for now (portability); monitor.
