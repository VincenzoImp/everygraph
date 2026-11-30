---
id: papon-2024-cave
title: "CAVE: Concurrency-Aware Graph Processing on SSDs"
authors: Tarikul Islam Papon, Taishan Chen, Shuo Zhang, Manos Athanassoulis
year: 2024
venue: PACMMOD 2(3), art. 125 (SIGMOD 2024)
doi: 10.1145/3654928
fulltext: authors' copy (earlier review)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/cave-sigmod24.pdf sha256:5493197cc7fd4d3c04564d5ba5454bafc4d695ab7196937dbda03762641f6319
code: https://github.com/BU-DiSC/CAVE (Apache-2.0 per the earlier review; `Serializer.cpp`, `BlockCache.hpp` read there)
record: S2:b481c322e39717537b6ca15e9406a5319ebfe01a
read: partial
read_parts: [abstract, § 1, § 6 passages on cache size (Fig. 7, Fig. 11) and on the number of concurrent I/Os (Fig. 9 and the concurrency sweep); the earlier review read design, setup and code]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph]
cited_by: [chen-2025-acgraph]
---
**Problem and contract.** Graph traversals on SSDs that issue enough concurrent I/O to use
the device's parallelism.

**How it works.** A device has an "optimal concurrency k, which is the number of I/Os the
device can perform concurrently without hurting latency per request" (§ 1). CAVE traverses
several paths at once, a blocked adjacency format, a concurrent CLOCK cache pool, blocking
`pread64` with `O_DIRECT` at concurrency k (earlier review: k_r = 60 for a PCIe P4510, 6
for an Optane P4800X, 25 for a SATA S4610).

**Results, with their conditions.** § 6 (their machine; PCIe and SATA SSDs; cache sizes as a
share of the dataset): against GraphChi, GridGraph and Mosaic, speed-ups of 7–984×, 1.1–22×
and 0.1–5.2× for PBFS at a 3% cache (Fig. 10(A)). On Friendster (65 M nodes, 32 GB in their
format) the **blocked** implementation "remains unaffected by the cache size", because every
edge block is read once per iteration; the non-blocked one gains as the cache grows, up to
5.1× over GridGraph at large caches (Fig. 7(A)). The concurrency sweep: time falls as
concurrent I/Os rise until the device saturates (16–32 for the SATA SSD, consistent with its
k of 25), then degrades from thread overhead. On the dense SD dataset GridGraph beat CAVE
by 1.6× (Fig. 11(B)).

**Limits.** 4-byte offsets in the open code (ACGraph § 6.1: it cannot load UK-Union or
ClueWeb12).

**Takeaways for Everygraph.** A layout that reads each block once per iteration makes the
cache size irrelevant for that kernel, as our scans do: more memory buys nothing there
(synthesis § 2.3, f* = 0 when I/O hides behind compute). A device probe that measures k and sets the reader pool's
queue depth (earlier review P4; #263's probe measured 64–256 readers on this drive). Built
for the block cache (#178, `ReadPool`); not yet for the stream (synthesis H2).

**Safe claims and do-not-claim.**
- Safe: CAVE sets I/O concurrency to a measured per-device optimum.
- Do not claim: CAVE's speed-ups as ours; they are against GraphChi, GridGraph and Mosaic on their machine.

**Citation leads.** Haas and Leis (modern NVMe); ACGraph; Blaze.

**Decision proposed.** adopted in #178 (queue depth from a probe); evidence for § 2.
