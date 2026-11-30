---
id: cosmosgl-2026
title: "cosmos.gl: GPU force graph simulation and rendering (engine of Cosmograph)"
authors: cosmos.gl contributors (OpenJS Foundation incubation)
year: 2026
venue: software
doi: none
record: GitHub cosmograph-org/cosmos
fulltext: https://github.com/cosmograph-org/cosmos
local: none
code: https://github.com/cosmograph-org/cosmos @ 8c9d2ca91f77337cc256f56f35e19347389ac67f (MIT)
read: code
read_parts: [README.md opening; src/index.ts public API list (lines 31–1666); src/helper.ts lines 40–90; grep of readPixels uses in src/simulation.ts and src/modules/Points/index.ts]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: [cosmograph-2026]
---
**Problem and contract.** Simulate and draw a force layout of a whole graph on the GPU
("hundreds of thousands of points and links on modern hardware", README).

**How it works.** All state is GPU textures driven through luma.gl 9 (a peer dependency,
shareable with deck.gl). The public API (index.ts) is attribute arrays:
`setPointPositions`, `setPointColors`, `setPointSizes`, `setPointRingColors`,
`setLinkColors`, `setLinkWidths`, `setPointClusters`, pinning, plus queries
`findPointsInRect`, `findPointsInPolygon`, `getNeighboringPointIndices`,
`getConnectedLinkIndices`. Positions return to the CPU by blocking `readPixels`
(helper.ts 80–83, simulation.ts 624). There is no selection object in the engine: the
host application decides what is selected and writes colour or size arrays.

**Results.** None read (vendor claims only).

**Limits.** The whole graph is on the GPU; no tiling, no hierarchy; float blending needs
extensions (earlier review: `EXT_float_blend` missing on iOS).

**Takeaways for Everygraph.**
- *Results as layers are attribute arrays indexed by point.* The engine's whole styling
  API is "give me a typed array per channel". For our viewer, a result layer for the
  nodes of the loaded tiles is a typed array per tile, aligned with the tile's node
  column: the same shape. A region-level layer is an array aligned with region ids.
- *Selection is the host's business*: spatial queries (rect, polygon) and neighbourhood
  queries are engine services; the selection state lives above. The same split fits our
  viewer: the renderer answers "which entities are in this lasso", the selection model
  (clauses) lives in the app state.

**Safe claims and do-not-claim.** Safe: API facts above. Do not quote vendor sizes.

**Citation leads.** Cosmograph app and library (cosmograph-2026); luma.gl 9; deck.gl
interop.

**Decision proposed.** adopt the API shape (per-channel typed arrays; spatial queries as
renderer services); reject the engine (no tiles).
