---
id: msagljs-2026
title: "MSAGL.js tile map: per-level node selection, nesting and the memory budget (code)"
authors: Microsoft (Lev Nachmanson and contributors)
year: 2026
venue: software; paper arXiv 2605.17498 read in full by the earlier review
doi: none
record: GitHub microsoft/msagljs
fulltext: https://github.com/microsoft/msagljs
local: /home/tux/graphlab/papers/maps/2026-msagljs-tiles.pdf sha256:43ba0b7cb215def74f26034c0ce197cc1c7f141d6ce7287bfc228252c8961e15
code: https://github.com/microsoft/msagljs @ 51ec8f7115af5eb8c24fa9d63d1b45047a031135 (MIT)
read: code
read_parts: [modules/core/src/layout/core/tileMap.ts lines 40–115 (fields, constructor), 181–300 (buildUpToLevel), 301–470 (selection helpers, skimmed), 625–645 (subdivision test)]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Build a tile pyramid of a laid-out graph in which each level
shows a subset of nodes, with routed edges, for browsing with deck.gl.

**How it works.** `buildUpToLevel` (lines 181–300): fill the finest layer; compute
PageRank (α 0.85); subdivide tiles while a tile holds more than `tileCapacity` (500)
elements (lines 51, 625–635); stop, and **drop the partial level**, when the stored
elements would pass `maxMemoryBytes / BYTES_PER_ELEMENT` (lines 186–197). Node sets are
then chosen **fine to coarse** with an explicit nesting invariant "V_k ⊆ V_{k+1}": the
candidates of level k are the PageRank-sorted prefix of size N / 2^(last−k) restricted
to the nodes accepted at level k+1, and a greedy accepts them by rank unless their scaled
box overlaps an accepted one (`selectTopKWithAdaptiveScale`). The code comment explains
why: a greedy over the raw prefix "does not" keep nesting, because a node squeezed at a
coarse level can return at a finer level and evict lower-ranked nodes (lines ~238–246).
Edges are rerouted per level on the active subset (sleeve routing).

**Results.** Paper (read earlier): ≤ 32,768 nodes; the densest tile 6–8× its nominal
capacity (Table 1).

**Limits.** Whole graph and all levels in memory; edge routing per level is the cost;
selection by an importance prefix (the element our patent note avoids).

**Takeaways for Everygraph.**
- *Nesting must be built, not hoped for*: the authors found the same failure our spec's
  § 3.5 guards against (popping under a budget), and fixed it by building coarse levels
  from the finer level's accepted set. Our `zmin` rule is nested by construction (a pure
  function of geometry and hierarchy); only the per-tile budget can break it, and the
  spec's fallback ("the budget becomes nested") should be implemented the same way:
  decide deepest first, and restrict each coarser tile to entities kept below.
- *Degrade by dropping a level under a memory cap* is a crude budget rule; ours should
  degrade by spilling (tippecanoe-2026, planetiler-2026), not by losing zoom levels.

**Safe claims and do-not-claim.** Safe: the nesting invariant and the memory abort (code).
Do not describe MSAGL.js's selection as geometry-only: it is a PageRank prefix.

**Citation leads.** GraphMaps (2015, read earlier); Been et al. (missing M11, M12);
deck.gl TileLayer.

**Decision proposed.** adopt the deepest-first construction for the nested budget of
spec § 3.5 in #69.
