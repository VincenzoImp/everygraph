---
id: borovica-2015-smoothscan
title: "Smooth Scan: Statistics-Oblivious Access Paths"
authors: Renata Borovica-Gajic, Stratos Idreos, Anastasia Ailamaki, Marcin Zukowski, Campbell Fraser
year: 2015
venue: ICDE 2015, pp. 315–326 (extended: VLDB Journal 2018, 10.1007/s00778-018-0507-8)
doi: 10.1109/ICDE.2015.7113294
record: Crossref 10.1109/icde.2015.7113294
fulltext: https://infoscience.epfl.ch/bitstreams/224605bc-f886-4f08-8f84-e7139f039d5d/download (EPFL repository)
local: /home/tux/graphlab/papers/r11-architecture/2015-borovica-smoothscan.pdf sha256:4d449d5aae1fa9398e05a1ef5d4b951d8405f178cdc63095b65fe72945e58494
read: partial
read_parts: [abstract, §I–§III (Switch Scan, Smooth Scan modes and morphing policies), §VIII conclusion; the evaluation was scanned for its claims, its figures not read]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Found via the coordinator's citation graph (score 18).

**Problem and contract.** An access path that never makes a binary index-or-scan choice,
so that one more qualifying tuple never causes a large step in time.

**How it works.** Three modes (§III-A): read every tuple of each fetched page; then
"flatten" random reads by also reading adjacent pages; then double the prefetch region
each time the local selectivity exceeds the global one (§III-B). It names the problem
plainly: a Switch Scan that changes strategy at a threshold bounds the worst case but
"even a single extra result tuple can bring a drastically different performance result";
"We refer to the effect of a sudden increase in execution time as a performance cliff".

**Results, with their conditions.** Implemented in PostgreSQL; synthetic and TPC-H.
Motivation (Fig. 1): in a commercial DBMS, tuning changed one access path in TPC-H Q12
and took it from a minute to 11 hours. "Near-optimal performance throughout the entire
range of possible selectivities" (conclusion). Evaluation figures not read here.

**Limits.** Disk-era access paths; selectivity is the only uncertain input.

**Takeaways for Everygraph.**
- Supporting evidence for the shape of O1: a threshold switch between two physical
  strategies is a cliff by construction; a strategy that morphs with a continuous
  parameter is not. Our in-memory/streamed switch at `mod.rs:507-515` is a Switch Scan
  over the budget axis.
- A possible use for frontier kernels in the streamed regime (cliff C12): read the lists
  of a sparse frontier by random reads, and widen to sequential runs as the frontier
  grows, as Smooth Scan's flattening does. This is r1-ooc's question; recorded here as a
  lead.

**Safe claims and do-not-claim.** Safe: "Smooth Scan replaces the index-or-scan switch by
gradual morphing to avoid performance cliffs." Do not quote its speed-ups: the evaluation
was not read.

**Citation leads.** VLDB Journal 2018 version; "Access path selection in main-memory
optimized data systems: should I scan or should I probe?" (SIGMOD 2017).

**Decision proposed.** monitor (supports O1's shape; the frontier idea goes to r1-ooc).
