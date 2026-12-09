---
title: Tile pyramid builder: one sort, per-zoom streams, no edge pass, bounded memory
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:medium, size:L, lab-evidence
---
**Goal.** Build the `.egmap` of a 10^9-edge graph under a budget, with the same bytes at any thread count and budget, in a pipeline of stages that each read the previous artifact and can be tested alone.

**Context.**
- The lab builder on Friendster (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` rows 26, 27, 29): 244.5 s and 29.1 GiB anonymous with 56 GiB (847,925 tiles, zmax 11); under 16 GiB with the graph memory-mapped, no finish in 60 minutes. It held every tile in RAM and re-read the graph once per zoom (68–491 s per zoom level).
- Under spec 1.0 tiles hold no edges (`docs/spec/egmap.md` § 3.7), so **tiles need no pass over the edges**. The edge outputs are only `adjacency.*`, `matrix.*` and the region counts; region counts and sibling matrices come from the map tree's sibling graph (r4 § 1.2 item 1). The old box "compute all zooms from one adjacency pass" is stale.
- **One sort orders every zoom**: the PMTiles in-zoom tile id is a Hilbert index and an ancestor's index is the descendant's shifted right by 2 bits per zoom (0 mismatches in 20,000 random cases against the PMTiles reference `zxy_to_tileid`; r4 § 1.2 item 2).
- Builder memory on Friendster without edges: about 3–5 GB (arithmetic, r4 § 1.2 item 3).
- The writer gzips on the caller's thread (`write.rs`, `gzip.rs`); tiles and chunks are independent gzip members, so they can be compressed in parallel and written in order with the same bytes (r4 item 4, F14).
- `adjacency.*` is the largest part of a full map: orkut 619.7 MB gzip, 1.91× its tiles (lab); per-node gaps in the lab CSR's order saved 5.5% on lj (review of #288).
- The validator's census hash maps reserve 64 B per entry: about 4.9 GB for Friendster's entities; dense arrays sized from the section table need about 1.2 GB (arithmetic, r4 item 6, F13; built by {{#f4-03-egmap-code-to-spec}}).
- Labels: the rule is the level scheme of Been et al. 2006 § 5, one level per zoom; consistent, not optimal (r4 item 9). Kyrix-S's partition fix-up makes labels depend on the partition, so on the budget: do not use it (r4 item 3, card `tao-2021-kyrixs`).
- The patent note of {{#m5-02-tile-format}} (`docs/legal/patent-check.md`) holds for the builder: what a tile shows follows from the hierarchy and exact aggregates, not from a per-region quota of ranked nodes; the index stays a plain tile directory.

**Design.** Production practice: planetiler and tippecanoe (content rule → external sort → stream → archive writer; run size a fraction of the heap, workers bounded by the budget; r4 § 1.4).
- Stages: map tree → layout artifact ({{#m5-01-layout}}) → the global frame and map order → entity records → tile content (`zmin`, placement, budget: a pure function, spec § 3) → labels per zoom → Hilbert sort at the deepest zoom → per-zoom streams concatenated in zoom order (PMTiles clustered order) → `MapWriter` (format only). Each stage is a function from one artifact to the next with a test of its own; the format module stays free of builder rules.
- External sort with runs sized from the budget; less memory means more runs and merge passes, not a failure.
- `adjacency.*` in at most one sequential pass, in map order; measure the encoding of `adjacency.targets` in map order with a gap code (r4 X4) and hand the result to {{#f4-01-egmap-freeze}} F6.
- If the per-tile budget binds, decide the deepest zoom first and restrict each coarser tile to entities kept below it (MSAGL.js).
- Parallel gzip in the writer, same bytes (r4 X2).
- Label boxes use the viewer's text widths: a table of advance widths generated from the shipped fonts by `design/system/tools/` ({{#m5-14-design-system}}) and checked in CI, so that the builder needs no font shaper and a label the builder accepts does not collide in the viewer.
- Region names come from {{#m4-16-community-summary-stats}}, by the rule of `design/DECISIONS.md` once `design/preview/map.md` § M1 is chosen; until then a region carries its key (`#3`) and its count.
- Count the label rule's dependence length per zoom on lj (r4 X8): whether parallel labels pay off, and whether a seeded tie-break is needed.
- Zoom level as an integer decision (`ilog2`), `powi(2)` as `x * x` ({{#m2-26-core-math}}).
- Exact omission accounting per tile; importance ranking with stable tie-breaking.
- Written as `NAME.egmap.partial` and renamed when complete; a stop removes the partial file (`docs/ux-contract.md` § 5.1, C-1, C-3).
- An operation of the registry (ADR 0032), as the layout is: one entry in `everygraph-map` with its counted work (bytes per entity, sort scratch, passes); wired to the engine, the command line and Python by {{#f4-04-map-entry-points}}.

**Decisions.** ADR 0018 is amended with the builder's pipeline, its memory holders, and the X2, X3, X4 and X8 results; the encoding of `adjacency.targets` is decided in {{#f4-01-egmap-freeze}} from X4. The per-tile budget guard of the spec (§ 3.5) is a constant of the format: it stays only where the tile sizes it gives are flat across the validation matrix's families, else the spec states it as a count (`CONTRIBUTING.md`, "The validation-matrix rule"). How a user names a layer is a row of `design/DECISIONS.md` after `design/preview/map.md` § M2.

**Lane.** Map, block 3 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with {{#m5-04-search-index}}: `everygraph-map`, `tools/egmap.py`, `docs/spec/egmap.md`. The lab variant (r4 X1) runs in the long-run queue first.

**Acceptance criteria**
- [ ] The lab variant (r4 X1) on lj and orkut, then the product builder: no read of the graph's edges for tiles (counted bytes read).
- [ ] Same file hash at 1, 4 and 16 threads and at two budgets.
- [ ] The census (`MapReader::verify`, dense) over the whole pyramid finds zero on every count; `tools/egmap.py` opens the file; popping in a scripted dive on lj is zero.
- [ ] Every count of the file equals the graph's: the root's nodes, each region's `nodes`, `internal` and `volume` against the map tree, each `matrix.*` entry against the sibling graph, each node's degree, and `adjacency.*` against the graph's undirected projection, checked by `tools/egmap.py` against the `.eg` on the oracle graphs (an independent oracle; a seeded off-by-one is caught)
- [ ] Tile sizes (median, max, gzip) recorded on lj, orkut, roadNet-CA and web-google against the spec's per-tile budget guard; what the guard drops is counted in `omitted`, never dropped silently (test)
- [ ] Friendster end to end (ingest → hierarchy → layout → tiles), cold, under a budget below the lab chain's need, under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`: time, peak and bytes read per phase recorded against the lab's rows above (the commands handed back for the official window). Below the smallest feasible budget, refused with that budget named; at that budget it runs.
- [ ] The plan's peak is not below the measured peak on lj, orkut, roadNet-CA and web-google, at two budgets
- [ ] The X2, X3, X4 and X8 results in FINDINGS.
- [ ] A stop or a failed write at any point leaves no `NAME.egmap` and no partial file (the interruption hook and the fault-injecting sink); a second run gives the bytes of an uninterrupted one
- [ ] The builder writes the attribute layer that colour by attribute reads ({{#m5-06-viewer-ux}}): for a node property or a stored result named at build, `layers.<name>.node`, `layers.<name>.region` (count, sum, m2, min, max) and `layers.<name>.hist` (`docs/spec/egmap.md` § 5, {{#f4-01-egmap-freeze}} F4), so the 0.1 viewer does not wait for {{#m5-13-attribute-overlays}} (0.2); every region's statistics equal a recount from the column (test). How the user names the layer is a visible choice: `design/preview/map.md` § M2 and its `design/DECISIONS.md` row first (2026-12-06)
- [ ] `tools/mutants.sh file` on the builder's files: no missed mutant left unexplained
- [ ] Tier-2 review (an on-disk format's writer, memory accounting)

**Depends on** {{#m5-01-layout}}, {{#m4-16-community-summary-stats}}, {{#f4-03-egmap-code-to-spec}}
