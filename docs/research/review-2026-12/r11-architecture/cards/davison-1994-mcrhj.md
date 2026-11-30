---
id: davison-1994-mcrhj
title: Memory-Contention Responsive Hash Joins
authors: Diane L. Davison, Goetz Graefe
year: 1994
venue: VLDB 1994, pp. 379–390
doi: none
record: Semantic Scholar 2b9ade12f758aae5bc76270c392659624ab42005
fulltext: https://www.vldb.org/conf/1994/P379.PDF
local: /home/tux/graphlab/papers/r11-architecture/1994-davison-memory-contention-hashjoin.pdf sha256:d3fdda4aa50257cba4ceeb8dbca24efd8d68988187f91505385f0ddb358f4be1
read: partial
read_parts: [abstract, §1, §3, §5 summaries, §5.3, start of §6]
cites: [pang-1993-pphj, pang-1993-sort]
cited_by: [zhang-1997-mergesort]
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area.

**Problem and result.** Hash joins under changing memory should cut I/O time, not only
I/O volume. The join varies its I/O unit with the memory available, keeping
partition-level spilling and restoring. Simulation: better than fixed I/O units at medium
to high contention; the main rule is "avoid very small cluster sizes" (§5.3).

**Takeaways for Everygraph.** When the budget shrinks, two knobs compete: the stream window
and the resident fraction. Shrink the resident fraction first and keep the window above a
measured floor (cliff C11). Test: read throughput against window size on the lab drive;
never plan a window below the knee.

**Safe claims and do-not-claim.** Simulated; no real-system gains.

**Citation leads.** Davison and Graefe, SIGMOD 1995, the resource broker (missing.md).

**Decision proposed.** experiment (cheap): a window floor from a measured curve.
