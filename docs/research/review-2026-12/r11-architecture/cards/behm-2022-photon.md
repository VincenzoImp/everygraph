---
id: behm-2022-photon
title: Photon: A Fast Query Engine for Lakehouse Systems
authors: Alexander Behm, Shoumik Palkar, Utkarsh Agarwal, et al. (23 authors)
year: 2022
venue: SIGMOD 2022
doi: 10.1145/3514221.3526054
record: Semantic Scholar 7c902c4fd3d09a988d3a85917dd1c03a7e45338f
fulltext: https://people.eecs.berkeley.edu/~matei/papers/2022/sigmod_photon.pdf
local: /home/tux/graphlab/papers/r11-architecture/2022-behm-photon.pdf sha256:0d1c5a77986ede93eee5cfbac03bff0ef5984e4b28ad77988cae4595ffff8468
read: partial
read_parts: [§2.2, §4.6, §5.3, §5.5]
cites: []
cited_by: [xue-2024-aqe]
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area.

**Memory (§5.3).** Reservations are separate from allocations. A reservation may force any
consumer to spill; to free N bytes the policy sorts consumers by memory held, ascending,
and spills the first that holds at least N. Each batch has a reservation phase, where
spilling may happen, then an allocation phase, where it may not.

**Adaptivity (§4.6, §5.5).** Kernel variants chosen per batch by data properties (no
nulls, ASCII); Photon exports statistics for Spark's stage-boundary re-planning.

**Takeaways for Everygraph.** Reserve at the start of a pass, allocate freely inside it:
no holder shrinks inside a pass, which keeps reclaim simple and away from the arithmetic.
The victim rule (the smallest holder that frees enough) is a cheap, explainable rule for
reclaim. **Safe claims and do-not-claim.** Do not claim Photon introduced AQE.
**Decision proposed.** adopt reserve-then-allocate per pass; monitor the rest.
