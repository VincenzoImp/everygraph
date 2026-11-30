---
id: rost-2021-bitemporal
title: "Bitemporal Property Graphs to Organize Evolving Systems"
authors: Christopher Rost, Philip Fritzsche, Lucas Schons, Maximilian Zimmer, Dieter Gawlick, Erhard Rahm
year: 2021
venue: arXiv preprint 2111.13499
arxiv: 2111.13499
record: arxiv:2111.13499
fulltext: https://arxiv.org/pdf/2111.13499
local: /home/tux/graphlab/papers/r9-dynamic/2021-bitemporal-property-graphs.pdf sha256:9845df72bc464680fdf6175bbd3538bfc58e7116008265c92360cfba69bc1070
code: none checked (Gradoop TPGM is the earlier open implementation)
read: partial
read_parts: [abstract, §1, §2 TPGM+ model and integrity constraints]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** A bitemporal property graph model (TPGM+), a temporal query
language, continuous event detection, and a prototype database, from an
Oracle–Leipzig project.

**How it works.** Two time domains: valid time (when a fact holds in the world) and
transaction time (when the database learned it). Each vertex, edge and property value
has a closed-open period [t_s, t_e) per domain; integrity rules require an edge's period
to lie inside its endpoints' periods (§2).

**Results, with their conditions.** A model; no measurements in the parts read.

**Limits.** Short summary paper.

**Takeaways for Everygraph.**
- *Valid time vs transaction time* is the standard name for Everygraph's two clocks:
  the event-time column is valid time; the segment number (and the commit's write time
  in provenance) is transaction time. m9-04's design note should use these names and
  say which "as of" each operation means.
- *Closed-open periods* compose without double counting. Everygraph's single window is
  closed at both ends by an approved decision (`design/DECISIONS.md`, "Time windows");
  that is fine for one window, but time buckets and rolling windows (not in 0.1) must be
  half-open so that every event falls in exactly one bucket. Note it for m7-05.

**Safe claims and do-not-claim.** Safe: "Bitemporal graph models keep valid time and
transaction time separately (TPGM+, §2)." Do not claim TPGM+ is a standard.

**Citation leads.** Gradoop TPGM (Rost et al. VLDB J 2022); "Position paper: bitemporal
dynamic graph analytics" (GRADES-NDA 2021; ACM, missing); Snodgrass's temporal
database work.

**Decision proposed.** adopt the vocabulary and the half-open rule for buckets.
