---
id: switakowski-2012-pbm
title: From Cooperative Scans to Predictive Buffer Management
authors: Michał Świtakowski, Peter Boncz, Marcin Zukowski
year: 2012
venue: PVLDB 5(12):1759–1770
doi: 10.14778/2367502.2367515
record: Crossref 10.14778/2367502.2367515
fulltext: https://vldb.org/pvldb/vol5/p1759_michalswitakowski_vldb2012.pdf
local: /home/tux/graphlab/papers/r11-architecture/2012-switakowski-pbm.pdf sha256:aeb9a0308948e26a032681e2833cbddb85aab2489a01ca5f2360d5120294f4d5
read: partial
read_parts: [§1, §3 PBM, §4.1 microbenchmarks (buffer size, I/O bandwidth)]
retrieved: 2026-11-30
area: r11-architecture
cites: [belady-1966-min, zukowski-2007-cscans]
cited_by: []
---
Read by a helper agent of this area.

**Problem and contract.** Approximate the optimal policy for scans without changing their
order.

**How it works.** A page's priority is its estimated time of next use (distance to each
scan's cursor over the scan's speed); evict the page needed last, in groups.

**Results, with their conditions.** Fig. 11 (8 streams, about 1,550 MB of data, buffer
10–100%): LRU falls clearly below 80% buffer; PBM and cooperative scans stay nearly flat
down to 40%; at 10% PBM falls to LRU's level. Above about 2 GB/s of I/O the policies
converge, because the system is CPU-bound.

**Limits.** Multi-stream, Vectorwise.

**Takeaways for Everygraph.** For one cyclic scan the next-use time is exact, and PBM
reduces to keeping what lies farthest behind the cursor: MRU, which is a pinned set. The
bandwidth result matches our own: on Friendster, drive reads fell from 123 to 68 GB and
time only from 51.0 to 46.8 s (synthesis, design note 1). Once the drive is fast, the
policy that saves bytes saves little time; CPU per byte decides.

**Safe claims and do-not-claim.** Safe: "known future positions make near-optimal
replacement practical; policy gains vanish when the system is CPU-bound." Do not claim
gains at a 10% buffer.

**Decision proposed.** adopt as an argument (deterministic next use = pinning for one
scan).
