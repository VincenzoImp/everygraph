---
title: A node is found by its identifier from a static map file: the search index
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:low, size:S, lab-evidence
---
**Goal.** "Type an identifier and fly there" works on a map of any size opened from static hosting: an exact lookup and a prefix search read a few small ranges of the file, never the whole index.

**Context.**
- Lab: a search index of 64 MB for lj answers a cold lookup in 2 range requests (47 KiB).
- `docs/spec/egmap.md` § 5 names `search.*` and leaves its content to this issue; a summary map has none (§ 7).
- The approved viewer shows hits with their context: the region path and the region's size, so the user sees what a hit expands to (`viewer.html`, search; r10 W7, vanham-2009-doi). The search box itself is {{#m5-06-viewer-ux}}'s.
- Region names are searched in every map, summary maps included (the selection model's `match` clause, {{#f4-02-selection-model}}), so they are not part of `search.*`: they are read from the region arrays.

**Design.** Production practice: a sorted string table with a sparse index over prefix-compressed blocks (LevelDB and RocksDB tables; PMTiles' own directories), and static search that fetches index chunks on demand (Pagefind).
- `search.*`: the external identifiers in sorted order, in blocks of a fixed number of entries, each entry front-coded against the one before with a restart at the block's start, and beside each its node id; a sparse index of each block's first key. Integer identifiers are stored as integers in sorted order with the same sparse index. The identifiers come from the graph file's dictionary ({{#m2-07-id-mapping}}), read in its sorted order: no sort in the builder.
- An exact lookup reads the sparse index (one chunk, or one chunk per level when the index has two), then one block; the node id gives its position, tree path and zoom from `positions`, `order.inverse` and the region arrays, which the viewer fetches as for any node. A prefix search reads the same block and its successors up to the result limit, and counts the matches from the sparse index where the prefix spans blocks.
- The block size is a constant of the format: accepted only where bytes per lookup are flat across identifier kinds (integers, hex strings, long strings) on the matrix's graphs, else derived from the identifiers' mean length at build.
- Optional: an index of a chosen node property (a second `search.<name>.*` family with the same layout).
- Built in the tile builder's pipeline as one more stage; its memory is one block and the sparse index.

**Decisions.** The content of `search.*` is written into `docs/spec/egmap.md` § 5 (a part of 1.0: {{#f4-01-egmap-freeze}} waits for it). No ADR changes: ADR 0018 already says search works from a static file.

**Lane.** Map, block 3 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with {{#m5-03-tile-builder}}: `everygraph-map`, `tools/egmap.py`, `docs/spec/egmap.md`.

**Acceptance criteria**
- [ ] A cold exact lookup takes the number of range requests the design gives (the sparse index's levels, then one block), checked by a request-counting test on lj and on a synthetic map above 10^8 nodes; bytes per lookup recorded
- [ ] Lookups find every node of the oracle maps, and a prefix search returns exactly the identifiers with that prefix, in order, with the exact total (test against the id dictionary, through `tools/egmap.py` and the Rust reader)
- [ ] It works from static hosting with no server code: the test serves the file with range requests only
- [ ] Index bytes per node recorded on lj and orkut, for integer and string identifiers, against the lab's 64 MB for lj
- [ ] The fixtures of {{#f4-03-egmap-code-to-spec}} gain a map with `search.*` for string and integer identifiers; every declared size is checked before it is allocated, and the fuzz target covers the blocks ({{#m2-30-fuzz-ci}})
- [ ] A summary map has no `search.*` and the readers refuse one that has (test)

**Depends on** {{#m5-03-tile-builder}}
