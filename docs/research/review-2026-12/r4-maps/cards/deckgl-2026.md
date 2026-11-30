---
id: deckgl-2026
title: "deck.gl: data filtering on the GPU, picking, tile layers"
authors: vis.gl contributors (OpenJS Foundation)
year: 2026
venue: software
doi: none
record: GitHub visgl/deck.gl
fulltext: https://github.com/visgl/deck.gl
local: none
code: https://github.com/visgl/deck.gl @ c9f5951a4fae62fe4b5ddfa82d0b36da290d6b3e (MIT; sparse checkout of modules/extensions/src/data-filter, modules/core/src/lib/picking, modules/geo-layers/src/tile-layer)
read: code
read_parts: [modules/extensions/src/data-filter/data-filter-extension.ts lines 20–175; file lists of picking/ and tile-layer/]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** A WebGL 2 / WebGPU layer framework; this card reads only the
parts that bear on filters as layers and on selection.

**How it works.** `DataFilterExtension` adds per-object filter values as GPU attributes:
`filterSize` 0–4 numeric channels and `categorySize` 0–4 category channels
(lines 95–118). The shader hides objects outside `filterRange` and fades those between
`filterSoftRange` and `filterRange` (size and opacity, lines 56–70). With `countItems`,
it counts the objects that pass, read back asynchronously on WebGPU (lines 79, 111,
169). Filtering never touches the CPU data. Picking is by a colour-coded offscreen
buffer (picking/ module; not read line by line).

**Results.** No numbers read.

**Limits.** Four numeric and four category channels per layer; counts are of drawn
objects, not of the data behind them.

**Takeaways for Everygraph.**
- *Filter as a shader uniform over per-entity attribute columns* is the cheapest way to
  apply a display filter ("PageRank in [a, b]", "label ∈ {A, B}") to everything drawn, at
  frame rate, with a soft range that fades instead of hiding. Where: #71/#72. Cost: one
  attribute column per filter channel per tile; ~20 lines of shader. Our tile columns are
  already typed arrays (spec § 4.2). Test: frame time with 0 vs 4 filter channels on lj's
  densest view under SwiftShader.
- *The count must come from data, not pixels:* deck.gl counts drawn objects; our caption
  needs exact counts of nodes passing the filter, which come from region pre-aggregates
  (static) or the engine (live).
- The bundle-size verdict of the earlier review (deck.gl core 219 KB gz vs our 150 KB
  budget) stands; borrow the idea, not the library.

**Safe claims and do-not-claim.** Safe: API facts above. Do not claim deck.gl counts
filtered data exactly.

**Citation leads.** luma.gl; kepler.gl's filter model; loaders.gl Arrow.

**Decision proposed.** adopt the technique (GPU attribute filter with soft range) for
display filters; keep our renderer.
