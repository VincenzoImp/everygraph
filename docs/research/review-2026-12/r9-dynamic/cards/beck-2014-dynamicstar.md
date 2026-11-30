---
id: beck-2014-dynamicstar
title: "The State of the Art in Visualizing Dynamic Graphs"
authors: Fabian Beck, Michael Burch, Stephan Diehl, Daniel Weiskopf
year: 2014
venue: EuroVis 2014 STAR (journal version: Computer Graphics Forum 36(1), 2017)
record: EuroVis 2014 STAR (Eurographics digital library; no DOI found in Crossref search)
fulltext: author PDF, local copy
local: /home/tux/graphlab/papers/dynamic/2014-beck-star-dynamic-graphs.pdf sha256:fb4d7ceeac361c21a76fc3e65e68ae02288ed3b4a1c11806a598ec7a228aa779
code: none
read: partial
read_parts: [§1 taxonomy (animation vs timeline), layout and evaluation sections]
retrieved: 2026-11-30
area: r9-dynamic
cites: [archambault-2014-dynamicgd]
cited_by: []
---
**Problem and contract.** Survey and taxonomy of dynamic graph visualization: animated
diagrams vs static timelines, node-link vs matrix, and their layouts.

**How it works.** A taxonomy and a catalogue of techniques (§1–§5).

**Results, with their conditions.** A survey; no own measurements.

**Limits.** 2014 version read; the CGF 2017 version was not reachable earlier.

**Takeaways for Everygraph.** Timelines (small multiples, "time as a dimension") and
animation are both legitimate; for a whole-graph map, a change layer on one anchored map
plus timelines of community sizes is within the surveyed design space. Pass to r4.

**Safe claims and do-not-claim.** Safe: "Dynamic graph visualizations split into animated
and timeline-based families (Beck et al.)." Nothing else.

**Citation leads.** CGF 2017 version; GraphDiaries; TimeArcs.

**Decision proposed.** monitor (r4 scope).
