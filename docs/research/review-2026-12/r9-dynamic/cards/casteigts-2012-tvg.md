---
id: casteigts-2012-tvg
title: "Time-Varying Graphs and Dynamic Networks"
authors: Arnaud Casteigts, Paola Flocchini, Walter Quattrociocchi, Nicola Santoro
year: 2012
venue: International Journal of Parallel, Emergent and Distributed Systems 27(5), 2012
doi: 10.1080/17445760.2012.668546
arxiv: 1012.0009
record: crossref:10.1080/17445760.2012.668546; arxiv:1012.0009
fulltext: https://arxiv.org/pdf/1012.0009
local: /home/tux/graphlab/papers/r9-dynamic/2012-casteigts-tvg.pdf sha256:ab4f2e91c20bf08fc21727eb5a8efb29fec1af56b033c8a8231e1ed882c739f5
code: none
read: partial
read_parts: [abstract, §1, §2 the TVG model (presence and latency functions, node presence), §3 journeys (definitions), §3.4 evolving graphs as snapshot sequences]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [latapy-2018-streamgraphs, wu-2014-temporalpaths]
---
**Problem and contract.** A unified model of time-varying graphs from delay-tolerant,
opportunistic and social networks, and a hierarchy of TVG classes by their dynamics.

**How it works.** A TVG is (V, E, T, ρ, ζ): ρ(e, t) says whether edge e is present at t
(presence function), ζ(e, t) how long it takes to cross e starting at t (latency
function); optional node presence and node latency (§2). A *journey* is a sequence of
edges crossed at increasing dates; foremost, shortest and fastest journeys are its
optima (§3). A sequence of static snapshots (an "evolving graph") is a special case
(§3.4).

**Results, with their conditions.** A formal framework.

**Limits.** No storage or algorithmic cost model.

**Takeaways for Everygraph.** The presence/latency pair is the general form of the
"time + duration" reservation of `wu-2014-temporalpaths`: an event with a start and a
latency covers instantaneous contacts (ζ fixed), flights (ζ per event) and intervals.
Use "journey" vocabulary in m7-05's definition, and cite this model as the general case
that Everygraph's event + optional end-time roles approximate.

**Safe claims and do-not-claim.** Safe: "In the TVG model an edge has a presence and a
latency function over time (§2)." Do not claim TVG classes matter for analytics.

**Citation leads.** Xuan, Bui, Ferreira, Jarry (2003, journeys); Holme & Saramäki;
Latapy et al.

**Decision proposed.** monitor; vocabulary only.
