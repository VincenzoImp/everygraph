---
id: vaziri-2021-memoryfootprint
title: "Controlling Memory Footprint of Stateful Streaming Graph Processing"
authors: Pourya Vaziri, Keval Vora
year: 2021
venue: USENIX ATC 2021
record: usenix:atc21/presentation/vaziri (no DOI; USENIX open proceedings)
fulltext: https://www.usenix.org/system/files/atc21-vaziri.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2021-vaziri-memory-footprint.pdf sha256:89da817e37a3acf9c1c918c8260f6fecef43a86fed3e05430e34b77b6b942da1
code: built in GraphBolt (§1); not cloned
read: partial
read_parts: [abstract, §1 incl. Fig. 1 discussion, §2 selective and minimal stateful models (overview), result summary in §1]
retrieved: 2026-11-30
area: r9-dynamic
cites: [mariappan-2019-graphbolt]
cited_by: []
---
**Problem and contract.** The intermediate state that dependency-driven incremental
systems keep is large; bound it by the memory available while keeping the same results
as the full stateful model (BSP-equivalent).

**How it works.** *Selective stateful model*: keep the per-iteration state of only some
vertices, chosen by how much recomputation each saves, sized to the available memory;
a "selective incremental processing" technique computes correct updates for vertices
without saved state by recomputing them (§1–§2). *Minimal stateful model*: for some
algorithms keep state only for vertices where mutations happen (§2).

**Results, with their conditions.** In GraphBolt, the intermediate state takes at least
2× the memory of the input graph, over 4× for collaborative filtering and over 10× for
label propagation and multi-manifold ranking; three algorithms ran out of 320 GB on one
graph (§1, Fig. 1). Keeping 20% of the state makes the footprint 35–70% smaller; the
minimal model saves 28–58% (§1).

**Limits.** GraphBolt-based; float results are BSP-equivalent in exact arithmetic only
(see `mariappan-2019-graphbolt`).

**Takeaways for Everygraph.**
- *Graceful use of a memory budget for incremental state* — the owner's concern in
  another form: the saved state is a cache whose size follows the budget, and missing
  entries cost recomputation, not failure. If Everygraph ever keeps "updatable" result
  state, it should be such a budgeted cache, owned by the memory arbiter (r1/r11), never
  a fixed requirement.
- The numbers (≥ 2× the graph) also say why updatable state is not stored in `.eg` by
  default: it would dwarf the graph.

**Safe claims and do-not-claim.** Safe: "Incremental state in GraphBolt takes at least 2×
the input graph's memory; keeping 20% of it saves 35–70% of the footprint (Vaziri & Vora
2021)." Do not claim the same ratios for other systems.

**Citation leads.** GraphBolt; DZiG; budget-aware caching (r1).

**Decision proposed.** adopt the principle (budgeted, optional incremental state) for the
m9-04 design note; no code.
