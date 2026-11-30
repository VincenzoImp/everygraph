---
id: roberts-2007-cmv
title: "State of the Art: Coordinated & Multiple Views in Exploratory Visualization"
authors: Jonathan C. Roberts
year: 2007
venue: CMV 2007 (IEEE)
doi: 10.1109/CMV.2007.20
record: unpaywall doi:10.1109/CMV.2007.20 (OA copy at kar.kent.ac.uk)
fulltext: https://kar.kent.ac.uk/14569/1/Coordinated_%26_Multiple.pdf
local: /home/tux/graphlab/papers/r4-maps/2007-roberts-cmv.pdf sha256:d29d3991cb15d80ffe2f5e1aed04e5de82b6aab9d199d89c77fddcadb32b7b06
code: none
read: partial
read_parts: [§3 (dual views: overview+detail, focus+context, small multiples), §4 (exploration techniques, brushing), §5.1 (coordination architectures), §5.2 (toolkits)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A survey of coordinated and multiple views (CMV): view types,
exploration techniques, coordination architectures, open problems.

**How it works / Results.** Brushing is "the principle approach" to linking; tools
"forget the rich aspects of brushing: elements can be removed as well as added …, brush
operations can be compound or determined by some underlying structure" (§4.3). Three
coordination architectures: constraints, data-centric (a database couples the views, as
Snap-Together), and model–view–controller with an abstract coordination model (§5.1).
Overview generation for large data "without biasing the representation" is hard (§3.2).

**Limits.** 2007; no scale numbers.

**Takeaways for Everygraph.**
- *Brushing "determined by underlying structure"* is our case: selecting a region selects
  its subtree. The selection model (synthesis § 3) makes it explicit as a `point` clause
  on a region, with the hierarchy giving the members.
- *Data-centric coordination* (views coupled through the data store) is what Mosaic later
  generalized, and what our engine (live) or the region table (static) can be.
- *Compound brushes* (add, remove, intersect) = the resolution and set operations of the
  proposal.

**Safe claims and do-not-claim.** Safe: the taxonomy and the three architectures. Do not
cite it for performance.

**Citation leads.** North & Shneiderman Snap-Together (AVI 2000); Boukhelifa et al.
coordination model; Wang Baldonado et al. "Guidelines for using multiple views" (AVI
2000); Chen "Compound brushing" (2004); Weaver Improvise (2004).

**Decision proposed.** adopt as background for the selection proposal.
