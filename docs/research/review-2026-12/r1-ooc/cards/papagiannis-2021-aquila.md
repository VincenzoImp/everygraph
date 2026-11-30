---
id: papagiannis-2021-aquila
title: "Memory-mapped I/O on steroids (Aquila)"
authors: Anastasios Papagiannis, Manolis Marazakis, Angelos Bilas
year: 2021
venue: EuroSys 2021 (read as Chapter 5 of Papagiannis's PhD thesis, "Memory-Mapped I/O for Fast Storage", University of Crete, 2021)
doi: 10.1145/3447786.3456242
fulltext: https://tpapagian.github.io/files/apapag_phd_thesis.pdf (thesis); https://dl.acm.org/doi/pdf/10.1145/3447786.3456242 (paper, bot wall)
local: /home/tux/graphlab/papers/r1-ooc/2021-papagiannis-thesis.pdf sha256:e3623a6f96723dcf16f7daabec94d97cfae06896990b1d3a8135943e87b1843e
code: not checked
record: S2:73bdaf4ea143e28c173d499a6346f9c3c5294881
read: full (thesis chapter); the EuroSys paper itself was not obtained
read_parts: [thesis Chapter 5 in full (§§ 5.1–5.5, Figs. 5.1–5.11); Chapter 4 (FastMap) cross-checked against the ATC'20 paper; the EuroSys paper's graph (Ligra) experiment is not in the thesis chapter and was not read]
retrieved: 2026-11-30
area: r1-ooc
cites: [papagiannis-2020-fastmap]
cited_by: []
---
**Problem and contract.** Page faults over memory-mapped files cost too much for fast
devices even on a cache hit. Aquila is a library OS: the application runs in VMX non-root
ring 0 (Dune), handles its own page faults, and reaches the device directly (SPDK for
NVMe, DAX for NVM).

**How it works.** No ring switch on a fault (trap 552 against 1,287 cycles); its own DRAM
cache (lock-free hash, per-core and per-NUMA free lists, batched eviction of 512 pages and
batched TLB shootdowns); radix tree for VMAs; 1 GB huge pages; AVX2 copies for NVM (§ 5.2).
About 20 k lines of C and C++.

**Results, with their conditions.** 2 × 8-core Xeon E5-2630 v3, Optane P4800X, kernel
4.14, memory limited by cgroups.
- A Linux page fault costs 5,380 cycles on average; 2,724 cycles (1.13 µs) even without
  device I/O, "comparable to accessing an NVMe device" (§ 5 intro, Fig. 5.1).
- Aquila: 1.83× lower fault cost in memory, 2.06× out of memory (8 GB cache, 100 GB data).
- Random reads, shared file, out of memory: 2.17× Linux at 1 thread, 12.92× at 32 threads
  (Fig. 5.7).
- RocksDB, 32 GB data, 8 GB cache, YCSB C: Linux mmap "performs poorly" (it prefetches
  128 KB for 1 KB reads); on NVMe, Aquila and direct I/O with a user cache are within
  0.96–1.06× of each other, "because throughput is limited by the device itself"
  (Fig. 5.9).

**Limits.** Needs VT-x, Dune, a dedicated device or partition (SPDK) and changes at
application start; system calls cost more. Not usable in a product that runs as a normal
user process.

**Takeaways for Everygraph.**
- Even the best mapped path only **equals** direct I/O plus a user-space cache on an NVMe
  drive when the data does not fit. Direct reads with our own cache are the robust choice;
  this confirms T2/T7 from the side of mmap's best case.
- The cost of a page-cache hit (about 1 µs per 4 KiB fault on Linux) is the per-page form
  of P3's finding that a cached buffered stream still costs CPU (synthesis § 1.6).

**Safe claims and do-not-claim.**
- Safe: in their RocksDB test on NVMe with data 4× the cache, Aquila matched direct I/O
  (0.96–1.06×) and Linux mmap was far slower.
- Do not claim: Aquila's graph-processing results; the EuroSys paper's Ligra section was
  not read.

**Citation leads.** FastMap; Dune; DI-MMAP; TriCache (user-space mmap alternative);
vmcache.

**Decision proposed.** evidence for T7; reject library-OS approaches for the product.
