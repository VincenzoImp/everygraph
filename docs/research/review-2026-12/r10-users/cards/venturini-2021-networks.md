---
id: venturini-2021-networks
title: "What do we see when we look at networks: visual network analysis, relational ambiguity, and force-directed layouts"
authors: Tommaso Venturini, Mathieu Jacomy, Pablo Jensen
year: 2021
venue: Big Data & Society 8(1)
doi: 10.1177/20539517211018488
record: openalex:W3164053139
fulltext: https://access.archive-ouverte.unige.ch/access/metadata/f98dc537-c127-4d7c-a6c6-61ee6abb260b/download (UNIGE repository, published version, CC BY-NC 4.0; SAGE and HAL copies sit behind bot walls)
local: /home/tux/graphlab/papers/r10-users/2021-venturini-networks.pdf sha256:42a89bd5e51bcf528cb9e174b7f7a3c043d5cfa86a7aa58a2ffdf81ef8b6ef7e
code: https://github.com/tommv/ForceDirectedLayouts (not read)
read: full
read_parts: [all sections, Figs. 3–12, notes]
retrieved: 2026-11-30
area: r10-users
cites: [soni-2018-perception]
cited_by: []
---
**Problem and contract.** An essay with worked examples, not a user study. It documents how
practitioners read force-directed drawings ("visual network analysis", VNA) and argues that the
ambiguity of such drawings is useful for exploration but unfit for confirmation.

**How it works.** A jazz network from Wikidata and Wikipedia (6381 nodes, 85,826 edges)
spatialised in Gephi with ForceAtlas2 (LinLog, gravity 0), then read through size and colour
(§"How to read networks"). Two attempts to measure layout quality: correlation of Euclidean with
graph distances (Fig. 10) and agreement of k-means on positions with Louvain (Fig. 12, Jaccard
on co-clustered pairs).

**Results, with their conditions.**
- Reading rules made explicit: position by connectivity, size by importance, colour by category;
  look for non-circular shapes (polarisation) and density differences (clusters); "no strict
  correlation should be assumed between the geometric distance and the mathematical distance".
- On the jazz layout, Euclidean distance against shortest-path distance gave R² = 0.167, and
  against mean commute time R² = 0.0025 (Fig. 10 caption).
- k-means on positions matched Louvain well on the karate club and poorly on the jazz network,
  which is polarised rather than clustered (Fig. 12, qualitative).
- Community structure is often degenerate (citing Calatayud 2019, Peixoto): many partitions are
  equally valid; a layout's blurry regions may be "more correct than a precise partitioning".
- Even a 4-clique cannot be drawn with equal distances (Fig. 9): distortion is unavoidable.

**Limits.** Argument by example from the authors' practice; no participants; one main network.
The quality metrics are exploratory and the authors call both attempts partial failures. The
claim that ambiguity is an asset is a position, not a finding.

**Takeaways for Everygraph.**
- *Bubbles make every partition look crisp.* A force layout shows fuzzy density; nested discs
  show sharp, closed outlines whether the partition is strong or degenerate. The essay's point
  predicts the main overclaim of a bubbles map: readers take outlines as facts. m5-12 already
  plans a shuffle baseline for modularity per level and to mark weak levels "in the map's
  metadata and in the viewer". The evidence here argues that the viewer mark must be visible on
  the outlines (e.g. lighter or dashed outlines for weak levels), not only in the "About" panel.
  Cost: a style token. Test: show strong and weak levels with and without the mark; ask "are
  these real groups?".
- *Distance is not a measure.* Supports D17's own statement; the jazz R² = 0.167 is one more
  data point that layout distance and graph distance diverge even for a good force layout.
- *The essay's quality metric (Noack's normalised edge length) is r4-maps' territory.*

**Safe claims and do-not-claim.** Safe: "practitioners of visual network analysis read
clusters, centres and bridges from force layouts and warn that distances are not measures".
Do not cite it as evidence of what readers actually perceive: there is no study.

**Citation leads.** Calatayud et al. 2019 (solution landscape of community detection);
Rieder & Röhle 2017 (Gephi users without understanding); Grandjean & Jacomy 2019.

**Decision proposed.** adopt (as the argument for visible weak-level marking in m5-12).
