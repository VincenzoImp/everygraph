---
id: didona-2022-storageapis
title: "Understanding Modern Storage APIs: A systematic study of libaio, SPDK, and io_uring"
authors: Diego Didona, Jonas Pfefferle, Nikolas Ioannou, Bernard Metzler, Animesh Trivedi
year: 2022
venue: SYSTOR 2022
doi: 10.1145/3534056.3534945
fulltext: https://doi.org/10.1145/3534056.3534945 (copy from the earlier review)
local: /home/tux/graphlab/papers/io-memory/2022-didona-storage-apis.pdf sha256:e2ef172b4127e5ef24a5ce9c1e5aec021edaeb501bd4c26fb05c212ce1065ad0
code: none
record: S2:db27308e5b19f75c32a22a07283aa136fcbf1179 (DBLP conf/systor/DidonaPIMT22)
read: full
read_parts: [§§ 1–5, Table 1, Figs. 1–5; reference list skimmed]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [jasny-2026-iouring]
---
**Problem and contract.** Which Linux storage API reaches the device's rate with the least
CPU: libaio, io_uring in three modes (interrupts; completion polling `iou+p`; kernel
submission polling `iou+k`) and SPDK. 4 KiB random reads, `O_DIRECT`, raw block devices,
fio.

**How it works.** Microbenchmarks: one drive with one or two cores and queue depths 1–128
(Fig. 2); system calls per I/O (Fig. 3); five drives with a varying number of cores
(Fig. 4); 1–20 drives with two cores per drive (Fig. 5).

**Results, with their conditions.** 2 × Xeon E5-2630 (20 cores, no HT), 128 GiB, 20 ×
Intel DC P3600 (320 K random-read IOPS each), Linux 5.13 (Table 1). One drive, one core:
SPDK 305 K IOPS, best io_uring 171 K, libaio 145 K; `iou+k` only 13 K because its kernel
poller shares the one core (median latency 8 ms). Two cores: SPDK 313 K, `iou+k` 260 K,
libaio 150 K (§ 3.1). Only SPDK saturates the drive with one core; the others are
CPU-bound. `iou+k` needs about two cores per drive; without them it falls below libaio
(§ 3.2–3.3). At 20 drives SPDK leads the second best by up to 50%.

**Limits.** Small random reads only; no file system; no application; an older drive
(320 K IOPS) than ours.

**Takeaways for Everygraph.**
- Our streamed regime reads large sequential windows (up to 8 MiB), where the per-I/O
  system-call cost is small: P1 measured 0.07 core-s of system time per GB with
  synchronous direct `pread` (synthesis § 1.6). So the API choice does not matter for
  the scans; it matters for the random phases (Leiden level 0, on-demand reads, the
  block cache's `ReadPool`), where requests are 4 KiB to a few pages. Where: #240, m2-02
  follow-ups.
- Kernel submission polling is a trap on a machine whose cores all compute: it needs
  spare cores. Completion polling or plain io_uring is the safe default.
- Cheapest test: the random-read probe of #263 (closed) with io_uring against `pread`
  workers at the block cache's request size, before any change.

**Safe claims and do-not-claim.**
- Safe: for 4 KiB random reads, the per-I/O CPU cost of the API decides throughput on
  fast NVMe; libaio and interrupt-driven io_uring were CPU-bound on one core.
- Do not claim: anything about large sequential reads; the numbers on our drive.

**Citation leads.** Jasny et al. (io_uring in DBMSs, card `jasny-2026-iouring`); Haas
and Leis, "What modern NVMe storage can do" (2023, local copy); Ren and Trivedi, storage
stacks (2023, local copy).

**Decision proposed.** monitor: relevant only when a random-read phase becomes
I/O-API-bound.
