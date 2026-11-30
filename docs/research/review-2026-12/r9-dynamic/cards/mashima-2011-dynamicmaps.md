---
id: mashima-2011-dynamicmaps
title: "Visualizing Dynamic Data with Maps"
authors: Daisuke Mashima, Stephen G. Kobourov, Yifan Hu
year: 2011
venue: IEEE PacificVis 2011 (journal version in IEEE TVCG 2012)
doi: 10.1109/PACIFICVIS.2011.5742385
record: crossref:10.1109/pacificvis.2011.5742385 (TVCG 2012 version: 10.1109/tvcg.2011.288)
fulltext: http://www2.cs.arizona.edu/~kobourov/pacvis11.pdf
local: /home/tux/graphlab/papers/dynamic/2011-mashima-dynamic-data-maps.pdf sha256:860327d019669c1ddf384f044fee8ec66887dba45a3d41962f82180ccc10c1ba
code: none
read: partial
read_parts: [§1, §3 pipeline (canonical map, base map, daily frames; Fig. 1), §4 heat map and staged transitions]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [hu-2014-dynamicmaps]
---
**Problem and contract.** Show how a large dataset (last.fm artists) changes over time on
a map that users can keep reading.

**How it works.** One "canonical map" is built from all crawled artists and refreshed
rarely; each frame takes the top 250 artists of a day and places them at their canonical
positions; a heat map and staged appear/disappear transitions show change (§3, Fig. 1).
The authors note that too much stability hides change, hence the explicit change layer.

**Results, with their conditions.** A system and examples; no user study.

**Limits.** The canonical map must be refreshed eventually ("updating a canonical map is
anyway mandatory"), which breaks continuity.

**Takeaways for Everygraph.** The simplest deterministic policy for map updates: keep
the map built at version k as the anchor, place new data on it, and rebuild it on a
schedule or when its quality falls; always show what changed. Deterministic as a
function of (graph, anchor map). It needs the anchor map to stay readable after
compaction — the map file itself is the anchor, so nothing in `.eg` must change.

**Safe claims and do-not-claim.** Safe: "A fixed canonical map with a change layer was
used for daily data (Mashima et al. 2011)." Do not claim it scales beyond its 18,000
artists.

**Citation leads.** TVCG 2012 version; GMap; TwitterScope.

**Decision proposed.** adopt as the baseline policy for map updates (research issue).
