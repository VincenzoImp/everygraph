---
id: langevin-2015-multiscale
title: "Multi-Scale Community Visualization of Massive Graph Data"
authors: Scott Langevin, David Jonker, David Giesbrecht, Michael Crouch
year: 2015
venue: IEEE VIS 2015 workshop "Graphs at Scale" (short paper; no DOI found)
doi: none (crossref and openalex searched 2026-11-30; the journal version is jonker-2017-graphmapping, DOI 10.1177/1473871616661195, missing)
record: crossref bibliographic search 2026-11-30 (no match); earlier review sota-maps.md
fulltext: uncharted.software/assets/multi-scale-community-visualization.pdf (stored by the earlier review)
local: /home/tux/graphlab/papers/maps/2015-langevin-multiscale-community-tiles.pdf sha256:c55f135245d3783a692c4ab4ca17b960f938a1bd7e83e3e4396c86785331cb2a
code: see jonker-2017-graphmapping (aperture-tiles)
read: full
read_parts: [all 4 pages, Figs. 1–7]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [jonker-2017-graphmapping]
---
**Problem and contract.** The Uncharted pipeline: distributed Louvain hierarchy →
recursive force layout of communities as circles sized by node count, each level inside
its parent → data-tile pyramid → web map client with layers.

**How it works.** Spark GraphX Louvain (§ 3.1); Fruchterman–Reingold per level, top
level first, children constrained to the parent circle (§ 3.2); Avro tiles in HBase;
intra- and inter-community links as separate heat-map layers; links to off-screen nodes
faded by opacity (§ 3.4); community label = child with highest weighted degree.

**Results, with their conditions.** Examples only: Chelsea FC Twitter, 554,430 nodes,
100,700 links; Amazon co-purchase, 2,372,409 nodes, 9,909,551 links, "speed and
interactivity … unchanged" (§ 4.2). No times, memory, or quality numbers. The paper
states that in the recursive layout "the resulting proximity reflects strength of
relationship" (§ 3.2) without a measurement.

**Limits.** No evaluation; the claim about proximity is untested.

**Takeaways for Everygraph.**
- The closest prior art of D17 (prior-art file for m8-10). It does not measure what its
  geometry means; our lab did (m1-07: top-region edges as long as random pairs on lj),
  which contradicts the paper's sentence for the coarse levels. Do not repeat that
  sentence in our docs; m5-12's caption says the opposite where it is measured.
- The label rule (highest weighted-degree member) is a cheap default worth noting for
  region names (m5-06).

**Safe claims and do-not-claim.** Safe: "Uncharted published the same recursive
circles-in-parent design in 2015, with no measurements". Do not cite it for scale or for
"proximity means relation".

**Citation leads.** jonker-2017-graphmapping (journal version, missing M4); Didimo &
Montecchiani 2012 (HC-drawing); Group-in-a-Box (Rodrigues 2011).

**Decision proposed.** reject as evidence; keep as prior art.
