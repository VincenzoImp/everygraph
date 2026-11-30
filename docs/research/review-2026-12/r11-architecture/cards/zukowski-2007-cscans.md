---
id: zukowski-2007-cscans
title: "Cooperative Scans: Dynamic Bandwidth Sharing in a DBMS"
authors: Marcin Zukowski, Sándor Héman, Niels Nes, Peter Boncz
year: 2007
venue: VLDB 2007, pp. 723–734
doi: none found via Crossref
record: no API record
fulltext: https://www.vldb.org/conf/2007/papers/research/p723-zukowski.pdf
local: /home/tux/graphlab/papers/r11-architecture/2007-zukowski-cscans.pdf sha256:c44df8da56d38ca3aa6167ca492b2354e4a86f4fd0e94077d1e4eb9905052b2f
read: partial
read_parts: [§1, §3 normal, attach and elevator policies, §4 Fig. 3 relevance functions, §5 buffer-capacity experiment (Fig. 6 text)]
retrieved: 2026-11-30
area: r11-architecture
cites: [chou-1985-dbmin]
cited_by: [switakowski-2012-pbm]
---
Read by a helper agent of this area.

**Problem and contract.** Many concurrent scans of one table, served with the fewest
reads. The scan operator accepts chunks in any order.

**How it works.** An active buffer manager chooses which chunk to load, which to hand to
which scan, and which to keep, by relevance functions that favour chunks already loaded
and needed by many scans.

**Results, with their conditions.** Average latency 3× better than LRU ("normal") and 2×
better than shared circular scans ("attach"). With the buffer varied from 12.5% to 100%
of a 2 GB table, the CPU-bound mix stays nearly flat down to 12.5%.

**Limits.** Concurrent scans, 2007 disk array.

**Takeaways for Everygraph.** A pass whose result does not depend on the order of its
blocks (Jacobi PageRank: each node's sum is in one call, and the reduction blocks are
fixed) can process the resident blocks first and the streamed blocks while they arrive.
Our drivers already run tasks in any order (`Settings::alternate`,
`edge_map/mod.rs:392-396`), so the change is the task order, not the arithmetic. It
overlaps reads with compute. It must not be used for kernels whose result depends on
order inside a pass (Leiden's sub-rounds, asynchronous label propagation). Cheapest test:
one pass with resident tasks first against node order, at a fixed resident fraction.

**Safe claims and do-not-claim.** Safe: "relaxing the order lets a scan consume buffered
chunks first." Do not claim single-scan gains from this paper (it measures concurrent
scans).

**Citation leads.** Lang et al., ICDE 2007; Świtakowski et al., PVLDB 2012.

**Decision proposed.** experiment: resident-first task order for order-free passes.
