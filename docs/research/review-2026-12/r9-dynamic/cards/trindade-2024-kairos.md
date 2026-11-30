---
id: trindade-2024-kairos
title: "Kairos: Efficient Temporal Graph Analytics on a Single Machine"
authors: Joana M. F. da Trindade, Julian Shun, Samuel Madden, Nesime Tatbul
year: 2024
venue: arXiv preprint 2401.02563
arxiv: 2401.02563
record: arxiv:2401.02563
fulltext: https://arxiv.org/pdf/2401.02563
local: /home/tux/graphlab/papers/r9-dynamic/2024-kairos.pdf sha256:1395e931f9b50dcec91f94fbd0ba0a428dde3571ac0e96143366c7c349ef9854
code: none checked
read: partial
read_parts: [abstract, §1, §2 temporal model (Allen's interval relations, temporal paths), §3 architecture, §3.1 TGER index, §3.2 selective indexing (overview)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [wu-2014-temporalpaths]
cited_by: []
---
**Problem and contract.** Temporal graph analytics (earliest arrival, latest departure,
fastest path, temporal queries) on one shared-memory machine, built on Ligra-style
primitives (a "temporal edgeMap").

**How it works.** Edges carry a validity interval; queries use Allen's interval
relations (§2). A naive temporal CSR filters every neighbour by the time predicate; TGER
("temporal graph edge registry") indexes a vertex's temporal edges with priority search
trees. *Selective indexing*: a cost model, with a cardinality estimator, decides which
vertices get an index and, at run time, which access method to use per vertex (§3,
Fig. 2).

**Results, with their conditions.** 24-core server; up to 60× faster than a
shared-memory approach and orders of magnitude faster than distributed systems on graphs
that fit one server (abstract).

**Limits.** Preprint; in memory; interval edges.

**Takeaways for Everygraph.**
- *Selective, cost-based derived structures.* A per-vertex time index pays only for
  high-degree vertices whose windows are selective; a planner with a cost model picks
  them. This is the "derived representation that pays for itself" question of
  QUESTIONS.md, applied to time. For Everygraph: the per-block min/max of the time column
  (m7-04 zone maps) first; a per-vertex time index only for vertices whose degree times
  window selectivity crosses a break-even, chosen by the planner.
- Same Ligra-style "temporal edgeMap" extension point as Everygraph's edge-map: a time
  predicate on the source of edges, not a new engine.

**Safe claims and do-not-claim.** Safe: "Kairos indexes only some vertices' temporal
edges, chosen by a cost model (arXiv 2024)." Do not quote 60× as peer-reviewed.

**Citation leads.** Priority search trees (McCreight); Tink; TGX; Wu et al. 2014.

**Decision proposed.** experiment later (selective time index); adopt the idea that time
predicates plug into edge-map.
