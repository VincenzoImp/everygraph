---
id: papon-2024-cave
title: "CAVE: Concurrency-Aware Graph Processing on SSDs"
authors: Tarikul Islam Papon, Taishan Chen, Shuo Zhang, Manos Athanassoulis
year: 2024
venue: PACMMOD 2 (SIGMOD 2024)
doi: 10.1145/3654928
fulltext: authors' copy (earlier review)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/cave-sigmod24.pdf sha256:5493197cc7fd4d3c04564d5ba5454bafc4d695ab7196937dbda03762641f6319
code: https://github.com/BU-DiSC/CAVE (Apache-2.0 per the earlier review; `Serializer.cpp`, `BlockCache.hpp` read there)
record: S2:b481c322e39717537b6ca15e9406a5319ebfe01a
read: secondary
read_parts: [abstract and § 1 spot-read here (device concurrency k); the earlier review read design, setup and code; result figures not read]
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

**Results, with their conditions.** Not read here (figures). ACGraph used CAVE as a baseline.

**Limits.** 4-byte offsets in the open code (ACGraph § 6.1: it cannot load UK-Union or
ClueWeb12).

**Takeaways for Everygraph.** A device probe that measures k and sets the reader pool's
queue depth (earlier review P4; #263's probe measured 64–256 readers on this drive). Built
for the block cache (#178, `ReadPool`); not yet for the stream (synthesis H2).

**Safe claims and do-not-claim.**
- Safe: CAVE sets I/O concurrency to a measured per-device optimum.
- Do not claim: CAVE's speed-ups (not read).

**Citation leads.** Haas and Leis (modern NVMe); ACGraph; Blaze.

**Decision proposed.** adopted in #178 (queue depth from a probe); read the evaluation in a
later checkpoint.
