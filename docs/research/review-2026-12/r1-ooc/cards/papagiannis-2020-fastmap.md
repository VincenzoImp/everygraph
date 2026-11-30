---
id: papagiannis-2020-fastmap
title: "Optimizing Memory-mapped I/O for Fast Storage Devices"
authors: Anastasios Papagiannis, Giorgos Xanthakis, Giorgos Saloustros, Manolis Marazakis, Angelos Bilas
year: 2020
venue: USENIX ATC 2020
doi: none (USENIX)
fulltext: https://www.usenix.org/system/files/atc20-papagiannis.pdf
local: /home/tux/graphlab/papers/r1-ooc/2020-papagiannis-fastmap.pdf sha256:e50850e50e059160ca544515cfc16079f9b0587c1e860f9a5694bb3195f960d9
code: not checked
record: pending (Semantic Scholar HTTP 429 on 2026-11-30); data from the paper
read: full
read_parts: [all 16 pages: §§ 1–7, Tables 1–2, Figs. 1–11 (plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [papagiannis-2021-aquila]
---
**Problem and contract.** Linux `mmap` on fast storage does not scale with cores when the
data does not fit in memory. FastMap is a **kernel module** that replaces the mapped I/O
path for a mount point or block device.

**How it works.** Per-core radix trees and per-core red-black trees for dirty pages instead
of the single `tree_lock`; full reverse mappings per VMA; its own DRAM cache with per-core
clean LRU queues, batched eviction (512 pages) with one TLB shootdown per batch; direct I/O
under the cache (§ 3).

**Results, with their conditions.** 2 × 8-core Xeon E5-2630 v3, Optane P4800X, kernel
4.14; an 80-thread server for scaling; null_blk and pmem to stress software.
- Linux mmap random page faults stop scaling at 8 threads, about 7.6 GB/s (2 M IOPS) on
  null_blk; kernels 4.14 and 5.4 behave alike; with 32 threads on Optane the queue depth is
  27.6 (§ 1, Fig. 1). For reads, almost 80% of Linux's time is in `address_space` work under
  the contended `tree_lock` (Fig. 5).
- FastMap: 3.7× (reads) and 6.6× (writes) Linux at 32 threads; up to 11.8× with
  speculative page faults at 80 threads (Fig. 4).
- Ligra BFS on an 18 GB R-MAT graph (Ligra needs about 64 GB) with 8 GB of memory, heap
  mapped on Optane: 6.42 s with FastMap against 21.3 s with Linux mmap; system time 10.3%
  against 27.4% (§ 5.1, Fig. 7).

**Limits.** Needs a kernel module (root); not a user-space option. The Ligra case maps the
heap, not a graph format designed for streaming. No comparison with explicit direct I/O for
the graph case.

**Takeaways for Everygraph.**
- Confirms Crotty'22 from the kernel side: the Linux mapped path under eviction is bound by
  page-cache locking and low queue depth, not by the drive. The fix exists only **inside
  the kernel**. Everygraph runs without root (CLAUDE.md § 7), so the mapped regime cannot be
  fixed this way; T7 (switch from mapped to streamed direct when it refaults) stands.
- Its design (own cache, per-core structures, batched eviction, direct I/O underneath) is
  what a user-space buffer manager does anyway (vmcache, our block cache).

**Safe claims and do-not-claim.**
- Safe: Linux 4.14/5.4 `mmap` random page faults did not scale beyond 8 threads in their
  null_blk test.
- Do not claim: that `mmap` can be made competitive for Everygraph; FastMap needs a kernel
  module.

**Citation leads.** Aquila (same group, EuroSys'21); Kreon; DI-MMAP; TriCache; vmcache
(user-space alternative).

**Decision proposed.** evidence for T7; reject kernel-side mmap fixes for the product.
