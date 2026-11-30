---
id: gapbs-2026
title: "GAP Benchmark Suite source: NodeID type"
authors: Scott Beamer and contributors
year: 2026
venue: software, https://github.com/sbeamer/gapbs
doi: none
record: git commit 941462c
code: https://github.com/sbeamer/gapbs @ 941462c (BSD-3-Clause)
read: code
read_parts: [src/benchmark.h l. 28–40]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**What the code does.** `typedef int32_t NodeID;` (benchmark.h l. 31), and every graph type
is a template over it. So the suite is generic in principle, but the shipped build is
signed 32-bit, with a limit of 2^31 − 1 nodes. gill-2020-optane could not run wdc12
(3.56 B nodes) with GAP for this reason (§6.1).

**Takeaways for Everygraph.** Templates over the id type keep one source and two builds.
The limit that bit GAP is the signed type; our u32 reaches 4.29 B, which covers wdc12 but
not Software Heritage or Graph500 SCALE 33.

**Decision proposed.** monitor.
