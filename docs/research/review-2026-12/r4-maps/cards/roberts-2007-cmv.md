---
id: roberts-2007-cmv
title: "State of the Art: Coordinated & Multiple Views in Exploratory Visualization"
authors: Jonathan C. Roberts
year: 2007
venue: CMV 2007 (IEEE), 61–71
doi: 10.1109/CMV.2007.20
record: unpaywall doi:10.1109/CMV.2007.20 (OA copy at kar.kent.ac.uk)
fulltext: https://kar.kent.ac.uk/14569/1/Coordinated_%26_Multiple.pdf (the owner's download of 2026-11-30 is the same file)
local: /home/tux/graphlab/papers/r4-maps/2007-roberts-cmv.pdf sha256:d29d3991cb15d80ffe2f5e1aed04e5de82b6aab9d199d89c77fddcadb32b7b06
code: none
read: full
read_parts: [§1–8 (references skimmed); §3, §4, §5.1–5.2 read in round 1, §1–2 and §6–8 in the late-papers round]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A survey of coordinated and multiple views (CMV) for exploratory
visualization: data preparation, view generation, exploration techniques, coordination,
tools, human interface, usability.

**How it works / Results.**
- Brushing is "the principle approach" to linking; tools "forget the rich aspects of
  brushing: elements can be removed as well as added …, brush operations can be compound
  or determined by some underlying structure" (§ 4.3).
- Three coordination architectures: constraints, data-centric (a database couples the
  views, as Snap-Together), and model–view–controller with an abstract coordination model
  (§ 5.1). Overview generation for large data "without biasing the representation" is
  hard (§ 3.2). Update models: replace, replicate, overlay (§ 3).
- Large data: "naïve linear search algorithms used in coordination … need to be exchanged
  for better algorithms", or incremental rendering (§ 2).
- Human interface (§ 6): session history is "basic, with naïve history mechanisms, linear
  undo and only basic session save"; showing *which views are linked* (meta-information,
  as Improvise draws it) helps users.
- Usability (§ 7): Wang Baldonado et al.'s eight guidelines (diversity,
  complementarity, decomposition, **parsimony**, space/time trade-off, self-evidence,
  consistency, attention management); user studies in CMV papers "seem to be
  afterthoughts with few test subjects".

**Limits.** 2007; an opinion survey from conference discussions, "not meant to be a
comprehensive review"; no scale numbers, no study of its own.

**Takeaways for Everygraph.** Unchanged by the full read.
- *Brushing "determined by underlying structure"* is our case: selecting a region selects
  its subtree; the selection model (synthesis § 3) makes it explicit as a `point` clause on
  a region.
- *Data-centric coordination* is what Mosaic later generalized and what our engine (live)
  or the region table (static) can be.
- *Compound brushes* (add, remove, intersect) = the set operations of the proposal.
- From §§ 6–7, two cheap rules for the linked views: show which views a selection drives
  (self-evidence), and keep the number of views small (parsimony). Both are design
  guidance, not evidence.

**Safe claims and do-not-claim.** Safe: the taxonomy, the three architectures, and the
guideline list (attributed to Wang Baldonado et al. 2000). Do not cite it for performance
or for user evidence.

**Citation leads.** North & Shneiderman Snap-Together (AVI 2000); Boukhelifa et al.
coordination model (CMV 2003); Wang Baldonado et al. "Guidelines for using multiple views"
(AVI 2000); Chen "Compound brushing" (2004); Weaver Improvise (2004); Plumlee and Ware
(multiple views vs zooming); Convertino et al. 2003 (context switching).

**Decision proposed.** adopt as background for the selection proposal.
