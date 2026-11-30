---
id: hahn-2014-stablevoronoi
title: "Visualization of Varying Hierarchies by Stable Layout of Voronoi Treemaps"
authors: Sebastian Hahn, Jonas Trümper, Dominik Moritz, Jürgen Döllner
year: 2014
venue: IVAPP 2014
doi: 10.5220/0004686200500058
record: crossref:10.5220/0004686200500058
fulltext: author PDF (hpi.de), local copy
local: /home/tux/graphlab/papers/dynamic/2014-hahn-stable-voronoi-treemaps.pdf sha256:3c9880b62247710e1e029dc2ee4137619749621fb8cea96fa66b4a0b5a4fb053
code: none
read: partial
read_parts: [§1, §3 path-based unique identifier and hashed initial sites (lines 185–245 of our text copy)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** Voronoi treemaps of software hierarchies that stay similar
across revisions.

**How it works.** Each node's initial site is derived from a hash of its path in the
hierarchy (a unique identifier per path), so the same node gets the same seed in every
revision and the iterative layout converges near the old result (§3).

**Results, with their conditions.** Visual examples only (Chromium revisions).

**Limits.** No metric; depends on stable paths.

**Takeaways for Everygraph.** *Content-derived seeds give stability without storing the
old map.* For new regions in an anchored update, a seed from a hash of a stable region
key keeps placement deterministic and history-light. It requires the stable region key
noted in `hu-2014-dynamicmaps`.

**Safe claims and do-not-claim.** Safe: "Hash-of-path seeds give stable Voronoi treemaps
across revisions (visual evidence only)." Do not claim measured stability.

**Citation leads.** Balzer and Deussen Voronoi treemaps; Sondag.

**Decision proposed.** adopt as an idea for new regions; no measurement.
