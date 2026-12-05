---
title: Search index inside the map file
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:low, size:S, lab-evidence, later
---
**Why.** "Type an id and fly there" is what makes a map of millions of nodes navigable. Lab: a search index of 64 MB for lj answers a cold lookup in 2 range requests (47 KiB).

**Scope**
- [ ] Exact lookup: external id → (x, y, zoom, tree path) through a sparse index + sorted blocks, 2 range requests cold
- [ ] Prefix search for string ids using the front-coded sorted index from {{#m2-07-id-mapping}}
- [ ] Optional label search over region labels and a chosen node property
- [ ] Search hits show their context: region path and region size, so the user sees what a hit expands to (r10 W7, vanham-2009-doi)
- [ ] Index bytes per node recorded on lj and orkut, for integer and string ids

**Acceptance**
- A cold exact lookup takes the number of range requests the design gives (sparse index, then one sorted block), checked by a request-counting test on lj and on a synthetic map above 10^8 nodes; bytes per lookup recorded
- Works from static hosting with no server code
- Lookups find every node of the oracle maps (test against the id dictionary)

**Depends on** {{#m5-03-tile-builder}}
