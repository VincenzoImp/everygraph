# r4-maps — synthesis (checkpoint 3)

Status: **checkpoint 3, not saturated.** Checkpoint 1 read the large-graph map systems from
their code, the tile-pipeline tools, the PMTiles specification, the `.egmap` code, and a
first set of visual-analytics papers and tools. Round 2 triaged the first citation graph,
read the owner's downloads, and covered cells against nested discs (§ 10) and whether the
geometry misleads (§ 11). Round 3 triaged the second citation graph (layout and hierarchy
seeds), read in full the five partial cards behind the parallel label rule and the
selection model, and read two new works in full. A late-papers round (2026-11-30, branch
`research/late-papers-b`) read three of the owner's downloads in full: the Graph mapping
journal paper (M4), Been et al. 2010 (M12) and the CMV survey. A second late-papers round
(`research/late-papers-f`) read five more in full: Been et al. 2006 (M11), Wills 1996
(M10), Stolper 2014 (M6), BGS (M2) and the WebGL/WebGPU measurement. 58 cards: 29 read in full,
8 read from code at a commit, 17 partial, secondary or abstract (counted from the cards'
`read:` fields). This is inside the coordinator's
15–25-full-reads target only if code reads are not counted; the 50-read survey scale is
not reached and saturation is not declared (§ 9). Each takeaway's read depth is in § 12.
Earlier work this builds on and does not repeat:
`docs/research/sota-maps.md` (2026-11-25), `$EVERYGRAPH_LIBRARY/sota-2026-11-26/maps.md`,
`$EVERYGRAPH_LIBRARY/review-2026-12/visual.txt` (the coverage audit), and
`docs/research/sota-human-factors.md`.

Numbers below are labelled: **[paper]** an author's number at its table; **[code]** read in
code at the commit of the card; **[arith]** our arithmetic, not measured; **[lab]** an
existing result file of this repository.

## 1. The map pipeline under 16 GiB

### 1.1 What the large-graph map systems do

| System | Overview object | Passes and memory | What it means for us |
|---|---|---|---|
| Graph Cities ([card](cards.md#abello-2021-graphcities), [CG&A 2022](cards.md#abello-2022-gigacities)) | edge partition by degree peeling, buildings on a spiral; no node positions | Friendster: 29,692 connected fixed points, wave decomposition 501.45 s, render 11.82 s [paper Table 1; machine not stated; peeling and I/O excluded]; "about 2 hours on a 64 GB computer" [README claim, no protocol]; decomposition source not public; no user study | another overview, not a map; core-number layers and size-bucket charts are cheap ideas to take |
| Uncharted Aperture Tiles ([card](cards.md#jonker-2017-graphmapping)) | Louvain hierarchy, nested circles, heat-map tiles | Spark, one stage per level, one task per community with all its edges [code]; edges dropped by length per zoom without accounting [code docs]; Amazon graph (2.3 M nodes): layout 29,300 s on 5 × 32 cores because one hub-made leaf community was one task; delaying hubs cut it by > 90 % for −3 % modularity [paper Tables 1–2] | prior art for our design; a counter-example for silent omission; **measured evidence that the map tree needs a hard child bound** (§ 1.2 item 8) |
| SNAP-tFDP ([card](cards.md#chen-2026-snaptfdp)) | global layout of all nodes | Friendster 4,287 s, 16 threads, 29.48 GB peak, 220 GB machine [paper]; the peak is the doubled edge list, 28.9 GB [arith from code]; racy HOGWILD [code] | semi-external by nature: positions 0.5–1 GB resident, edges streamed per epoch; the only candidate for a second, global view under 16 GiB |
| BGS / Big Graph Surfer ([card](cards.md#zhang-2018-bgs), read in full) | expand/collapse over a cluster hierarchy, Spark backend | Friendster: Louvain 4.2 h on an unstated Spark cluster, about 20 s per expansion [paper, Table 2] | nothing new; a comparison point only |
| Bugscope ([card](cards.md#bugscope-2026)) | live force layout of a query result + Leiden treemap/sunburst | 10,000 edges per view [code] | not a large-graph system; the "bounded query + breadcrumb" pattern for live mode |

No system found builds a node-level, zoomable map of a 10⁹-edge graph under a memory
bound. The tile tools of cartography do build pyramids of 10⁹ features under a bound,
and they are the right model for our builder ([tippecanoe](cards.md#tippecanoe-2026),
[planetiler](cards.md#planetiler-2026)).

### 1.2 Findings on our pipeline

1. **The tile pyramid of spec 1.0 needs no pass over the edges.** Tiles hold no edges
   (spec § 3.7). The lab builder re-read the graph once per zoom because its tiles held
   edges ([lab] FINDINGS § M1-01). Under spec 1.0 the edge-dependent outputs are only
   `adjacency.*`, `matrix.*` and the region counts. The region counts (`internal`,
   `volume`) and the sibling matrices can come from the hierarchy's quotient graphs,
   which community detection computes anyway (FINDINGS § M1-01: the capped Louvain wrote
   42.5 GB of quotient weights that neither layout nor tiles read). So: **zero edge
   passes for tiles, at most one sequential pass for `adjacency.*`.**
   `plan/issues/m5-03-tile-builder.md` still asks to "compute all zoom levels from one
   adjacency pass": that box is stale for spec 1.0.
2. **One sort orders every zoom.** The PMTiles in-zoom tile id is a Hilbert index, and the
   index of an ancestor tile is the descendant's index shifted right by 2 bits per zoom
   (checked: 0 mismatches in 20,000 random cases with the PMTiles reference
   `zxy_to_tileid`). So one sort of node records by their Hilbert key at zoom 16 gives the
   tile order of every zoom. Build each zoom into its own stream and concatenate the
   streams in zoom order: this is PMTiles' clustered order with one open tile per zoom.
   A DFS over the quadtree (the box "per quadtree subtree" of #69) mixes zooms, so it
   needs the same per-zoom streams. If the per-tile budget ever binds, decide the deepest
   zoom first and restrict each coarser tile to entities kept below it: MSAGL.js builds
   its levels this way to keep "V_k ⊆ V_{k+1}", after finding that a greedy per level
   breaks nesting ([card](cards.md#msagljs-2026)).
3. **Builder memory for Friendster is a few GiB without edges [arith].** Per node:
   x, y, r (12 B), region (4 B), degree (8 B), zmin and colour (2 B) ≈ 26 B → 1.7 GB for
   65.6 M nodes; regions 11.3 M × ~27 B ≈ 0.3 GB; sort keys (u64 key + u32 id) ≈ 0.8 GB;
   the label hash of the deepest zoom ≤ 77 M boxes × ~24 B ≈ 1.8 GB in the worst case.
   About 3–5 GB, inside #69's "Friendster under an 8 GiB budget". If the budget is
   smaller, the sort spills (run size = a fraction of the budget, as tippecanoe and
   planetiler do) and the label stage keeps only the boxes of one zoom. The label rule is
   a lexicographically first independent set in a fixed order (labels already on, then
   depth, size, id). It can run in parallel with **the same bytes** for any fixed order
   (Blelloch et al. 2012, Algorithm 3, read in full). Two limits: the O(log² n) round
   bound holds only for a random order, so the speed-up for our order is unknown until
   the dependence length is counted (X8); and zooms stay sequential, because each zoom
   starts from the labels already on. A tile-partitioned builder keeps the bytes only if
   it runs those rounds with an exchange of decided boxes across tile borders.
   **Correction (round 3):** round 2 named Kyrix-S's "cluster partitions in parallel,
   then fix up the borders" as the bounded form. A full read shows its fix-up resolves
   border conflicts in coordinate order, not in the global order, so its result depends
   on the partition, and the partition on the memory per node
   ([card](cards.md#tao-2021-kyrixs) § 6.3). That would make our labels depend on the
   budget, which spec § 3.1 forbids. Do not use that pattern
   ([card](cards.md#blelloch-2012-greedymis)).
4. **The writer is a serial compressor.** `MapWriter::add_tile` and `flush` gzip on the
   caller's thread (`write.rs`, `gzip.rs`, level 6, zlib-rs backend). Friendster has
   about 14.4 GB of raw `adjacency.targets` (3.61 B × 4 B) plus several GB of raw tile
   payload; at 50–150 MB/s per core that is minutes of one core [arith, speed assumed].
   Tiles and chunks are independent gzip members, so they can be compressed in parallel
   and written in order with the same bytes. Cheap test: time `MapWriter` on lj.
5. **`adjacency.*` will be the largest part of a full Friendster map.** [lab] orkut:
   619.7 MB of gzip adjacency, 1.91× its tiles (#69 text). Friendster at orkut's ratio:
   ≈ 4.8 GB of adjacency against ≈ 2.7 GB of tiles [arith, extrapolation from the lab's
   5.79 GB with edges × the 0.46 lj ratio of spec § 10]. #69 already asks to measure a gap
   code in hierarchy order before § 5.3 freezes; this makes that box the one that sets
   the file size.
6. **The validator's memory is dominated by the census hash maps.** `Census` keeps two
   `HashMap<(bool, u32), Seen>` (entities, labels) and reserves 64 B per entry
   (`census.rs`); `verify` adds about 33–41 B per region. For Friendster's ~77 M entities
   that is ≈ 4.9 GB reserved for entities alone, more with labels and during a hash-map
   resize [arith]. The section table gives the node and region counts before the first
   tile, so dense arrays indexed by id (17-bit zoom mask, 64-bit fingerprint, zmin, z_off:
   16 B) would need ≈ 1.2 GB with no resize peak. `verify` also inflates every tile twice.
7. **Tile count is not a constraint for 0.1.** One level of leaves × 65,536 entries ×
   (16,384 B − header − section table) at ~6 B per root entry gives ≈ 107–162 M tiles
   [arith, card pmtiles-2026]; the lab's Friendster map had 847,925.
8. **The map tree's child bound is load-bearing, now with a measurement** [paper].
   Without one, Uncharted's layout of a 2.3 M-node Amazon graph took 29,300 s, 50–100× its
   synthetic graphs of the same size, because a few hubs (degree up to 237,489) built one
   leaf community of hundreds of thousands of nodes and per-community layout is quadratic
   in the children ([card](cards.md#jonker-2017-graphmapping), Table 1). Our map tree
   already splits such communities (`subcommunity`, `aggregate`; spec § 3.2). Keep the
   bound a hard rule of #63, and add a hub-heavy test graph (a few nodes of degree
   ≥ 10^5) to its checks. Their alternative, delaying hubs to higher levels, changes the
   partition (modularity 0.617 → 0.598); our post-hoc split does not, which suits a map
   that must not misstate its regions.
9. **The label rule is sound in the active-range model, without an optimality claim**
   ([card](cards.md#been-2010-activeranges), read in full). Our labels are cones in Been
   et al.'s model (fixed anchor, constant pixel size), so spec § 3.4's "a label once on
   never collides again" holds. Our coarse-to-fine greedy in a fixed importance order is a
   variant of their level-based Algorithm 2 (which adds the smallest label first); none of
   their approximation bounds applies to our order, and maximizing the label count is
   NP-complete even for congruent squares. Proposed wording for § 3.4 (#69): the rule is a
   greedy in a fixed importance order within the active-range model, with no optimality
   claim. No algorithm change.
   **Sharpened (late papers f, `been-2006-dynamiclabeling`, read in full):** our rule is
   Been et al. 2006's level-of-detail scheme (§ 5) with one level per zoom and precedence
   for labels already shown, which they proposed but did not implement. It meets their
   desiderata D1 (relaxed, via `z_off`) to D4. Their optimality lemma (Lemma 1) is for
   Algorithm G: one global priority order and labels that never vanish when zooming in.
   Ours differs: `zmin` depends on radius and parent, so a deeper label shown at a coarser
   zoom can block a shallower one shown later. Wording for § 3.4: "the level scheme of
   Been et al. 2006 § 5, one level per zoom; consistent, not optimal". X8 adds a count of
   labels whose `z_on` Algorithm G would set differently; if it is near zero, keep the
   rule.

### 1.3 Smooth use of the memory budget (the owner's emphasis)

- *Layout:* positions (0.5 GB f32) and the region discs stay resident; member adjacency
  is read in hierarchy order. With the remaining budget, keep the largest communities'
  adjacency resident (hot set) and stream the rest; the fraction follows the budget, not
  a switch. #67 already plans the block cache; the cost model is bytes re-read per depth.
- *Tiles:* the sort's in-RAM run size and the number of parallel workers follow the
  budget (planetiler: chunk ≤ heap/3, workers ≤ budget/chunk [code]). Less memory means
  more runs and merge passes, not a failure.
- *Validator:* dense per-entity arrays sized from the section table; if the budget is
  below them, run the census over a scripted dive or per zoom range.
- *Viewer:* tile and chunk caches sized to the device; the imposter rule (draw the
  nearest cached ancestor) degrades the picture, not the interaction.

### 1.4 Architecture of the pipeline (the owner's emphasis)

The two best bounded tile builders keep the same seams: content rule → sort → stream →
archive writer (planetiler `Profile` / `FeatureGroup` / `ExternalMergeSort` /
`WriteableTileArchive`; tippecanoe parse / `radix` / `traverse_zooms` / output backends).
For us: **hierarchy artifact (#62/#63) → layout (positions and discs, a stored artifact)
→ entity records → tile content (spec § 3: zmin, placement, budget; a pure function) →
labels (per zoom, its own budget) → sort and per-zoom streams → `MapWriter` (format
only)**. Each stage reads the previous artifact, can resume, and can be tested alone; the
format crate stays free of builder rules, as it is today (`egmap/mod.rs`: "the zoom rule
and the label choice of § 3 are the builder's").

## 2. The `.egmap` freeze checklist

Each item: what is open, why it matters, a proposal, and the cost of deciding later.
Checked against `crates/everygraph-map/src/egmap/` at the merge base of this branch.

| # | Item | Evidence | Proposal | If decided later |
|---|---|---|---|---|
| F1 | **Unknown element types break forward compatibility.** § 5.1 says a reader ignores arrays whose names it does not know, but `parse_table` refuses any entry with an unknown element code (`sections.rs`, `Element::from_code`), and so does the independent reader (`tools/egmap.py` line 355). A 1.x writer that adds an array of a new type (i32, i64, f64, u16) makes 1.0 readers refuse the whole file. | code | Either define the element set now (add u16, i32, i64, f64; codes 2, 6, 7, 8) or make readers skip unknown element codes for unknown names (the entry has offset and length, so it can be skipped). Do both. | a major version |
| F2 | **Map order.** Tiles and arrays use graph node ids. Node-level layers, region → member lookups, selections as intervals and member tables all need the nodes of a region to be contiguous. | visual.txt G1, G7; § 3 below | Require node ids in hierarchy DFS order (the graph compacted with `--order`, m1-09), **or** add `order.map` (u32, map position → node id) and `order.inverse`, plus `regions.first` (u64, first map position of a region; its count is `regions.nodes`). | layers and selections need a second file or a rebuild |
| F3 | **Provenance and identity.** § 2.2 has six keys. The About panel, #78 ("weak level"), m5-12 and the live mode need method, parameters, seed, modularity per level, engine version, and the graph identity of the source `.eg` (eg-container § 6, "Graph identity": BLAKE3 over the defining sections). Tile node ids are graph ids: a map opened beside the wrong graph colours the wrong nodes, silently. | visual.txt § C; coverage.txt | Add a required `source` object (graph digest, node and edge counts, hierarchy result id and digest, layout parameters, engine version, seed) and a `levels` array (modularity, shuffle baseline, weak flag). **Corrected in round 2:** a summary map (`reveal="summary"`) must *omit* the graph digest, paths and modification times — the digest is a fingerprint that lets anyone holding a candidate graph confirm the match (r10-users synthesis § 8.1 P5). Checkpoint 1 wrongly said the digest "reveals nothing". Summary maps keep engine version and map parameters. | a minor version can add keys, but readers cannot rely on them: make them required in 1.0, with the summary-map exception written in the spec |
| F4 | **Layers.** No place for results as layers (colour, filter by a result). | visual.txt G1; heer-2025-mosaicselections § 5.3 | Reserve the name family `layers.<name>.*`: `node` (by map order), `region` (by region id), `hist` (per-region bins), each with a JSON description in the metadata (`layers` key: name, type, unit, legend bins, provenance). **Round 3:** `region` and `hist` hold *sufficient statistics* (count, sum, mean-centred sum of squares, min, max), not means, so that any union of regions gives exact count, mean and variance; quantiles and distinct counts need mergeable sketches or an "approximate" flag. | none if names and the statistic set are fixed now; a minor version cannot make old files exact |
| F5 | **The head budget.** Each array costs 64 B of the first 16 KiB; about 230 arrays fit at most, and each lowers the tile ceiling (pmtiles-2026). Layers would multiply arrays. | arith | A second-level table: arrays of one family (`layers.*`, `attributes.*`, `time.*`) listed in one chunked index array; only families sit in the head table. | a major version |
| F6 | **Adjacency semantics.** § 5.3 is the undirected projection: no direction, no multiplicity, no weight. The approved path and connections panels show transfers, amounts and dates (viewer.html). | design/preview | Keep the projection as the 1.0 contract, and reserve optional parallel arrays `adjacency.dir` (u8: out, in, both), `adjacency.weight` (u64 count or f32), named now. State that edge attributes (dates, amounts) come from the live engine only. Decide the encoding of `adjacency.targets` (gap code in map order) by #69's measurement. | direction cannot be recovered from a 1.0 file |
| F7 | **Node ids as u32.** Tiles (`id`, `region`), `adjacency.targets` and `regions.parent` are u32. #114 (m9-07) plans u64 ids. | spec § 4.2, § 5.3 | Keep u32 for 1.x and say so: a graph with ≥ 2³² nodes, or a map tree with ≥ 2³² regions, needs `.egmap` 2.0. Write the refusal message now. | none, if stated |
| F8 | **Directory depth.** One level of leaves gives ≈ 107–162 M tiles. | pmtiles-2026 | Keep one level for 1.0; allow two levels in readers now (the official JS reader follows up to 4), so that 1.x writers may use them. | a major version for > ~10⁸ tiles |
| F9 | **Radius and visibility are baked.** Node `r` (activity^0.3), `zmin` and the pixel thresholds are in the tiles. A "size by result" cannot change `r` (it is layout geometry: containment and packing). | spec § 3.1, § 3.5 | State in § 3 that `r` is geometry, not a style; size by a result is drawn as a glyph inside the disc. Keep the thresholds in the metadata (already). | none |
| F10 | **Region colour is baked** (`colour` 0–4). | spec § 3.2 | Fine as the default layer; colour by result is a view-time layer (F4). | none |
| F11 | **Time.** The approved time strip needs per-region time buckets; spec 1.0 has none (`attributes.*` only named). | visual.txt G8 | Reserve `time.*` (per-region bucket counts, chunked by region) with its bucket definition in the metadata. | none if reserved |
| F12 | **`attributes.*` in tiles or arrays.** #79's "colour by category with no extra requests" conflicts with arrays (a chunk is a request). | visual.txt § D | Allow an optional tile block (bit 31 clear) for per-tile layer values; the tile stays readable by 1.0 readers. Name the block number now. | none (optional blocks are already allowed) |
| F13 | **Validator memory** (§ 1.2 item 6). | code | Specify that `verify` may use O(entities) dense memory and say how much; implement dense arrays. | none (implementation) |
| F14 | **Writer throughput** (§ 1.2 item 4). | code | Parallel compression in the writer, same bytes. | none (implementation) |

## 3. A selection model

**Vocabulary** (one meaning each; today api-sketch § 3.3 and § 3.8 use some of these
words, the viewer preview others):

| Word | What it is | Changes the numbers? | Changes the layout? | Lives in |
|---|---|---|---|---|
| hover | the entity under the pointer | no | no | viewer |
| highlight | a set marked on the map (from Python, a table, a path) | no | no | viewer state, URL |
| selection | the current node set made of clauses; the panel describes it | the panel's | no | viewer state, URL, Python |
| display filter | a predicate that dims or hides what fails it; caption and counts follow it | yes | no | viewer state, URL |
| view | an engine graph defined by text (api-sketch § 3.3); results computed on it | yes (new results) | no, if drawn on the same map | engine |
| subgraph | a new graph with new ids, materialized; it gets its own map | yes | yes (new map) | engine, file |

**Representation.** A selection is a list of *clauses* and a *resolution* (Mosaic
Selections § 4, Vega-Lite § 4, all read in full). A clause is (source, kind, value, views):
`point` (one node or one region), `list` (toggled entities), `interval` (a value range of
a layer or a time window), `match` (text search on labels; Mosaic's third clause type),
`predicate` (an engine filter expression), `set` (a named saved selection). A new clause
from a source replaces that source's previous clause. Resolution: last (the default: a new
gesture replaces the selection, as Vega-Lite's `single`), union, intersect, each with or
without crossfilter (a view ignores its own clauses), plus complement (Vega-Lite's NOT;
Cytoscape.js). Each view also states what an *empty* selection means: a filter shows
everything, a highlight marks nothing (Mosaic Selections `empty`).

**"More like this."** Query relaxation (heer-2008, read in full) maps onto the region
tree: click a node → its leaf region → the parent → …; each step is a `point` clause on a
region, one id interval (F2). Network relaxations (neighbours, component, shortest
paths) are engine operations in live mode; static mode offers neighbours only (adjacency
chunks). The panel captions the *resolved* clause in words: in heer-2008's study, a range
relaxed along a category was read correctly only 39 % of the time (n = 16). The caption
is also the accessible description of the selection (#197).

**Materialized form.** A sorted list of half-open intervals over map order (F2). A region
is one interval; a set of regions is a short list; a list of nodes is a list of unit
intervals (Roaring-style containers above ~10⁴ nodes). Set operations are linear merges.
Counts of region-only selections are exact from the region table. An interval on a layer
resolves exactly in live mode (engine) and through per-region histograms in static mode,
which give exact counts per bin and must say so when the clause boundary falls inside a
bin. Pre-aggregates serve `last` and `intersect` exactly; a `union` of value intervals is
not pre-aggregable (Mosaic Selections § 5.1) and in static mode falls back to the region
approximation, said in the caption.

**Where it travels.** URL: clauses only (compact; the approved viewer already keeps state
in the URL hash). Python: `m.selection` returns a `Selection` whose `.clauses` and
`.nodes()` (Arrow) exist; `g.subgraph(m.selection)` turns it into a view; a `predicate`
clause round-trips to `g.filter(nodes=…)`. Engine: interval lists become a Roaring mask
or id ranges of a View (D10). This fixes the contradiction between api-sketch § 3.8 ("a
table's other columns are not used in 0.1") and m5-10 ("highlight … a result column"):
a column is an `interval` clause or a layer, not a highlight.

**Scale.** At 65.6 M nodes: region clauses cost O(1); explicit node lists stay small
(the viewer cannot show more than a few thousand nodes at once); value intervals are
predicates and are never expanded in the viewer. Latency classes (Fekete §2, Falcon):
hover and brush ≤ 0.1 s from pre-aggregates; a new view ≤ 1 s; recomputation ≤ 10 s or
progressive.

**Cheapest test.** A desk exercise: write the ten user stories of api-sketch with these
clauses; any story that needs more than the five kinds and four resolutions changes the
model. No machine time.

## 4. Representations and interactions: coverage table

Status from visual.txt (IMPL, ADEQ, PART, NONE). "Scale" is the strategy at 10⁹ edges.

| View | Question it answers | What it hides | Scale strategy | Cost | Status | Evidence |
|---|---|---|---|---|---|---|
| Hierarchical map (nested discs) | where is this node, how big are its groups, what contains what | global distances (G1 of sota-2026-11-26), edge mass, exact sizes (area is read poorly) | tiles + `zmin` | built (format) | ADEQ | ADR 0017/0018; § 10–11 |
| Sibling matrix | how tightly do these regions couple | paths, node detail | per-parent quotient, ≤ 64 rows | small | ADEQ | ZAME, Okoe 2017 |
| Selection links on the map | who does this connect to | everything not selected | adjacency chunks | small | ADEQ | D25 |
| Local node-link of a selection | paths and bridges inside a set | context | stress layout of ≤ N nodes (#312) | medium | PART | sigma-2026, bugscope-2026 |
| Icicle of the region tree (linked) | structure: relation of two regions, common ancestor, depth | geometry | region table only | small | NONE (the map is a containment layout, slower for structure tasks) | [woodburn-2019](cards.md#woodburn-2019-hierarchyeval) (treemap ≈ 2× slower than icicle for relation tasks, n = 12), bugscope-2026 |
| Size-bucket chart of regions | which community sizes exist | which region is which | region table | tiny | NONE | abello-2021-graphcities; the peel × log-size glyph map of [abello-2022](cards.md#abello-2022-gigacities) for m6-09 |
| Histogram / CCDF of a result | distribution, outliers, thresholds | where on the map | per-region pre-aggregates; brush → interval clause | small | design only (data.html §8) | imMens, Mosaic, Embedding Atlas |
| Core-number layer | dense core vs periphery | communities | k-core result as a layer | small | NONE | abello-2021-graphcities |
| Timeline strip | when, and how activity changes | structure | `time.*` per region (F11) | medium | PART (#79, M7) | viewer.html |
| Member / edge table | exact rows | the picture | virtualized; map-order ranges (F2) | medium | NONE (mocks) | Embedding Atlas |
| Alluvial between levels, seeds or windows | how partitions differ | layout | contingency table (#64), top-k blocks per column | medium | NONE | [rosvall-2010-alluvial](cards.md#rosvall-2010-alluvial); explicit encoding in [gleicher-2011](cards.md#gleicher-2011-comparison)'s terms — two partitions have no common map, so never juxtapose two separately laid-out maps |
| Diverging map of two results | where a change happens | absolute values | two region layers | small | design only | data.html §3; superposition + explicit difference on the common layout ([gleicher-2011](cards.md#gleicher-2011-comparison)) |
| Edge-density raster | where edge mass lies without selection | single edges | exact per-tile raster | unknown | NONE | datashader-2026 |
| Text / non-visual tree | the same hierarchy for screen readers | geometry | region table | small | PART (#197) | sota-human-factors |
| Geographic view | where on Earth | topology | only with coordinates | — | NONE (not decided) | — |

## 5. Progressive analytics

The contract Fekete–Primet propose (partial results within a quantum, converging, not
necessarily monotone) is weaker than what our pipeline can give: **exact prefixes**.
User evidence that early partial results are worth showing: in a 24-person study,
progressive views gave about the same insight rate as instant views (1.36 vs 1.48 per
minute) and more than blocking ones (1.07); insight *accuracy* was not measured
([zgraggen-2017](cards.md#zgraggen-2017-progressive)). Exact prefixes avoid that open risk.
Each committed community level is exact; the layout is top-down, so a parent's children
are final once placed; tiles of zooms 0–k are final before deeper ones exist. A viewer
that opens a partial `.egmap` (zooms ≤ k present, deeper pending) and a notebook card
that shows level 1 before level 2 are honest without error bars. Approximate kernels
(sampled betweenness, PageRank before convergence) need the opposite: their error bound
shown, and the exact result compared later (moritz-2017-trustverify). Proposal: one
ux-contract rule — partial results are exact prefixes or carry a stated error bound.
**Added (late papers f, `stolper-2014-pva`, read in full):** with exact prefixes the risk
is a changing view, not a wrong value. The rule gains three view clauses from Stolper's
design goals 4–6: new results do not move what the user looks at; a cue says newer results
exist and where; the user refreshes. The evidence is one case study (n = 1).

## 6. Static, live and WASM

- *Static:* everything comes from the file: tiles, region table, pre-aggregated layers
  and histograms, adjacency chunks. Selections resolve on intervals and pre-aggregates.
- *Live:* the engine resolves predicates exactly and streams layers for the tile's node
  ids; throttle to the latest selection (Mosaic §3).
- *WASM:* in-browser engines hit memory walls: Graphia's WASM build caps at 2 GB
  (graphia-2026), DuckDB-WASM ran out of memory at 10⁹ rows in Mosaic's benchmark
  (heer-2024-mosaic §8) and, with its 4 GB limit, at 10⁸ rows for the Gaia and NYC-taxi
  raster views (heer-2025-mosaicselections § 7). So WASM is for graphs up to about 10⁷–10⁸ edges, or for the
  viewer's own state, not for Friendster.
- *Rendering:* keep the own WebGL 2 core (bundle budget). Take three techniques: a GPU
  attribute filter with a soft range (deck.gl), drawing as a pure function of state
  (sigma reducers), and per-channel typed arrays per tile (cosmos.gl). Off-main-thread
  tile decode in workers is still unplanned (visual.txt § H).
  `sengupta-2025-webgpu` (read in full, one machine, compute only) changes nothing for
  drawing; it adds that WebGL loses its context when GPU memory runs out, so the viewer
  sizes GPU caches to the device and handles `webglcontextlost`; any future in-browser
  compute uses WebGPU (setup ≈ 0.2 s).

## 7. Answers to QUESTIONS.md (maps section)

- *Efficient end to end, under 16 GiB?* Not yet shown. The parts that failed in the lab
  (tiles in RAM, one graph pass per zoom) are not needed by spec 1.0 (§ 1.2). Layout under
  16 GiB depends on hierarchy order (m1-09 measurement pending). Builder ≈ 3–5 GB
  [arith]; writer and validator have fixable costs (F13, F14).
- *Honest maps, weak communities, null models:* § 11 (geometry and misreadings, with the
  r10-users evidence); #78's shuffle baseline stands; F3 makes its result part of the
  file.
- *Cells, power diagrams or nested discs:* § 10 — keep nested discs; the m1-07 measurement
  stands and the literature agrees with it.
- *Representations beyond the map:* § 4.
- *Coordinated views, selection, results as data, comparison, progressive:* § 3, § 4, § 5.
- *Static, live, WASM; rendering stack:* § 6.
- *What `.egmap` must decide before its freeze:* § 2.

## 8. Experiments proposed

| # | Experiment | Cost | Decides |
|---|---|---|---|
| X1 | Lab builder variant: Hilbert sort + per-zoom streams, no edge reads; lj and orkut, then Friendster under `MemoryMax=8G` | 1–2 days of lab code; runs of minutes (Friendster ~10 min, coordinated) | #69 design; the 8 GiB acceptance |
| X2 | `MapWriter` throughput on lj's arrays and tiles, serial vs parallel gzip | an hour; one core-minute | F14 |
| X3 | `verify` peak memory on lj and orkut maps, hash maps vs dense arrays | half a day | F13 |
| X4 | `adjacency.targets` in hierarchy order with a gap code (already in #69) | an hour of runs | F6 encoding, file size |
| X5 | Edge-density raster per tile on lj: bytes and build time | 1 day | whether fog becomes a layer |
| X6 | SNAP-tFDP streamed and deterministic on lj under 8 GB, vs DRGraph (only if a global view is reopened) | build of a C++ project: **needs the coordinator's approval** | P7 of sota-2026-11-26 |
| X7 | Selection model desk test on the ten stories | 2 hours, no machine | § 3 |
| X8 | Label dependence length per zoom on lj: run the label rule as Algorithm 2 rounds (lab code, single thread) and count rounds and overlap-component sizes | half a day; seconds of one core | whether parallel labels pay off in #69, and whether a seeded tie-break is needed |

## 9. Open doubts, anti-echo checks and frontier

**Anti-echo-chamber checks (round 3).**
- *Different seeds, different community.* The second citation graph was seeded on layout
  and hierarchy works, not on the progressive/database works of the first; it reached the
  treemap and map-like literature. It added no technique that changes a decision; it
  added two leads with decision value (area balancing, tree colours, both pending).
- *Looking for evidence against our choices.* fiedler-2020 was read to find a study that
  favours cells over discs: none exists. The full reads of blelloch-2012 and
  tao-2021-kyrixs were read for limits of the label plan and found one (§ 1.2 item 3
  correction). heer-2008 was read for user failures of selections and found one (range
  relaxations misread).
- *Same group bias.* Four of the five selection sources come from one lab (Heer, Moritz:
  Vega-Lite, Mosaic, Mosaic Selections, Generalized Selection). The CMV survey
  (roberts-2007, now read in full) is the only independent one read; Wills 1996 (M10), Improvise
  and Snap-Together are not read. The selection model is therefore one school's model,
  and the desk test X7 is the check, not more reading from the same lab.
  **Late papers f:** Wills 1996 (`wills-1996-selection`, read in full) is an independent
  source: his five operations (replace, intersect, add, subtract, toggle) are all
  expressible as our clauses and resolutions. It adds a gesture rule: click = replace,
  modifier = toggle; brush or lasso = replace or add/subtract, never toggle; the full set
  only behind a visible mode.

**Saturation: not declared.** The stopping rule (two passes of different query families
with no decision-changing technique, plus a one-hop snowball from the five most relevant
works) is met for two questions only: cells vs discs (§ 10) and the selection vocabulary
(§ 3). It is not met for the area as a whole: 26 full reads against the 50-read survey
scale, and the frontier below is not expanded.

**Frontier not expanded** (each with its decision in queue.md):
- Labels: Been et al. 2010 (M12) and 2006 (M11) are read in full (§ 1.2 item 9).
- Region area inside the bubble style: Wu et al. 2020 area balancing (M18), variational
  circular treemaps, Wang et al. 2006 circle packing (§ 10 takeaway 3).
- Colour and caption rules: Tree Colors (Tennekes 2014), Ziemkiewicz–Kosara metaphors.
- Viewer navigation and prefetch: Blanch–Lecolinet 2007, ForeCache 2016, publish-time
  optimizations 2025, Kyrix 2019.
- CMV beyond one lab: Snap-Together, Improvise, Wang Baldonado 2000 (Wills 1996 read).
- Group-structure and evaluation surveys: Vehlow 2016 (closed access), Burch 2020.
- Progressive analytics: the 2023 survey (Stolper 2014 read).
- Tory 2007 and 2009 (M13, M14): the controlled studies of points vs landscapes.
- No second reader has checked these takeaways (PROTOCOL rule 3).

## 10. Cells and power diagrams against nested discs (round 2)

**Our own measurement** [lab] (`9f0476a5d069:lab/m1-07-layout-area/results/README.md`, lj and orkut,
same hierarchy, metrics scripts of m1-18): power-diagram cells give node discs 64–66 % of
the map instead of 1.7–1.9 % (39–40×), zmax 7 instead of 10, 8–11× fewer tiles and a
3.1–3.4× smaller tile set, byte-identical at 1 and 8 threads. But they lower every local
and community score (lj NP₁ 0.335 → 0.197; orkut Spearman 0.326 → 0.229), cost 2.4–2.9×
the layout time of `hcls` in lab code, and their nodes leave the drawn bubbles. m1-07
recommended nested discs for m5-01; m9-15 keeps an end-to-end cells experiment for after
0.1.

**What the literature adds** (all read in full in round 2):

| Question | Evidence | Effect on the m1-07 decision |
|---|---|---|
| Is the time penalty of cells intrinsic? | Power diagrams by a lifted 3-D convex hull cost O(k log k) per Lloyd iteration, and a displacement heuristic cuts iterations by about 70 % ([nocaj-2012](cards.md#nocaj-2012-voronoitreemaps) § 4–5). The lab code clips in O(k² · vertices). | **Weakens** the time reason: it is a property of the lab code. m9-15 must use the hull method before timing cells. |
| Can cells keep graph neighbours adjacent? | Neighbourhood-preserving Voronoi treemaps realise 69–83 % of similarity constraints at height 2–3 but **10 % at six levels** with 1,798 constraints; "impossible" for highly connected similarity graphs ([paetzold-2025](cards.md#paetzold-2025-npvoronoi) Table 2, § 4.4). Our top quotient graph links each lj top region to 44 of 70. | **Supports** m1-07: no space-filling layout makes "touching = linked" true for our hierarchies. |
| Does removing empty space mislead? | In filled layouts, unrelated nodes in narrow cells sit closer than related ones, and abutting clusters lose their boundary; the authors add nesting margins ([muelder-2008](cards.md#muelder-2008-treemaplayout) § 4.2, § 4.4). Compaction pulls outliers toward cluster borders ([li-2026-ncp](cards.md#li-2026-ncp) § 5.3.2). | **Supports** m1-07's finding that cells put the next region's nodes among a node's nearest map neighbours. |
| Do users read containment better as cells or as discs? | No study compares nested discs with Voronoi cells: the 2020 survey of 69 treemap user studies lists one study with circular and three with map-like treemaps, none comparing the two ([fiedler-2020](cards.md#fiedler-2020-treemapstudies), read in round 3; it also finds "little that can be reliably derived"). Related: visible nesting outlines raised hierarchy-relation accuracy from 30 % to 72 % (n = 40; [pang-2019](cards.md#pang-2019-mapsvstreemaps)); map-like regions gained accuracy but were slower than nested treemaps (same study, confounded tools); containment (treemap) was about 2× slower than adjacency (icicle) for structure tasks (n = 12; [woodburn-2019](cards.md#woodburn-2019-hierarchyeval)); irregular regions make area comparison harder ([auber-2013](cards.md#auber-2013-gospermap) § 5.1); circle and rectangle areas are judged equally poorly ([kong-2010](cards.md#kong-2010-treemapperception), [heer-2010](cards.md#heer-2010-crowdperception), partial). Design argument, no study: deliberate empty space and contour nesting aid reading ([goertler-2018](cards.md#goertler-2018-bubbletreemaps)). The more map-like a view, the more map-reading rules users apply (r10-users: [hograefer-2020-maplike](../r10-users/cards/hograefer-2020-maplike.md), partial read there). | **Neutral to supportive**: nothing shows cells read better; outlines matter more than the shape. |
| Is the closest prior system measured? | Uncharted (recursive circles in parents) states that "proximity reflects strength of relationship" with no measurement ([langevin-2015](cards.md#langevin-2015-multiscale) § 3.2); our m1-07 shows the opposite at the top levels. GMap and GosperMap are illustrative or n = 6 ([gansner-2010](cards.md#gansner-2010-gmap), [auber-2013](cards.md#auber-2013-gospermap)). | No prior measurement to compare with; ours is the evidence. |

**Takeaways.**
1. **Keep nested discs for 0.1 (D17 and m1-07 unchanged).** Two of m1-07's three reasons
   (local and community scores; the bubble style) gain support from the literature; the
   third (time) is a lab-code artefact and should be stated so in m9-15.
2. **Correct the recorded rationale of V2** (`design/preview/README.md`, "V2 — map
   style"). "A shared border looks like 'related'" rests on two trials
   (fabrikant-2006-regions Exp. 1 subset 6; r10-users M2). "Bubbles show size exactly"
   holds for the encoding, not for the reader: circle and polygon areas are judged
   equally poorly (kong-2010, heer-2010). Better reasons, now with sources: lower local
   scores (m1-07), structure reading depends on visible outlines (pang-2019),
   map-likeness invites map rules (hograefer-2020), irregular areas are harder to compare
   (auber-2013).
3. **More area inside the bubble style is a packing question**, not a layout change:
   `cellsd` showed 0.73 retention per depth with nesting kept (m1-07); compaction passes
   and quotient-affinity sibling order were not measured. That stays in m5-01's tuning.
4. **m9-15, if it runs after 0.1:** implement the O(k log k) hull power diagram with the
   displacement heuristic; measure end to end (layout, tiles, first view, a scripted
   session) as the issue says; and do not ship a "cells" export until a reading test with
   people exists (M13 first).

## 11. Does the geometry mislead users? (round 2)

Yes, in predictable ways, and switching to cells removes none of them. The user evidence
is r10-users' (cited, not duplicated); the design evidence is this area's.

| Misreading | Evidence | Where it bites in our map | Mitigation (owner issue) |
|---|---|---|---|
| Near means related | montello-2003-firstlaw (r10; r = .43–.70 untrained); [lab] m1-07: top-region edges as long as random pairs on lj; langevin-2015 and the journal version jonker-2017 (full) claim the opposite without measuring | distances between top regions; position inside a parent | Caption says what distance means per level (r10 M3; m5-12); never repeat Uncharted's sentence |
| Same colour means related | fabrikant-2006-regions (r10; 6.8 on a 9-point scale, t(47) = 8.51); GMap assigns colours for neighbour contrast only ([gansner-2010](cards.md#gansner-2010-gmap) § 5) | the approved five reused region colours | Legend says colour only separates neighbours, or hue per top ancestor and lightness by depth (r10 M1; DECISIONS, m5-06) |
| Touching means linked | [paetzold-2025](cards.md#paetzold-2025-npvoronoi): adjacency cannot carry a dense similarity graph at depth; our top quotient is nearly complete | sibling discs that touch | Caption; coupling shown explicitly (sibling matrix, ribbons by coupling — r10 M4) |
| Area read as exact size | [kong-2010](cards.md#kong-2010-treemapperception), [heer-2010](cards.md#heer-2010-crowdperception): area underestimated, circles = rectangles; [goertler-2018](cards.md#goertler-2018-bubbletreemaps) Fig. 11: a filled coloured group reads larger than an equal single node | region discs (and node radius = activity^0.3, F9) | Exact counts in labels and tooltips; light or neutral fills; the legend states the radius rule |
| Label size read as importance | [auber-2013](cards.md#auber-2013-gospermap) § 5.2: "the largest labels attracting them regardless of their node characteristics" | labels scale with region size (spec § 3.4) | Legend: label size follows node count only |
| Packing artefacts read as order or outliers | [li-2026-ncp](cards.md#li-2026-ncp): front-chain arcs suggest an order; compaction pulls outliers in; [muelder-2008](cards.md#muelder-2008-treemaplayout): narrow cells place unrelated nodes close | sibling order on the packing front; gaps inside a region | Caption: sibling order and gaps carry meaning only through the stress placement (m5-12) |
| Depth is hard to read in containment | [woodburn-2019](cards.md#woodburn-2019-hierarchyeval) (structure tasks ≈ 2× slower); [auber-2013](cards.md#auber-2013-gospermap); [goertler-2018](cards.md#goertler-2018-bubbletreemaps) | deep hierarchies (7–9 levels on lj/orkut) | Breadcrumb; an icicle of the region tree linked to the map (§ 4 row); outlines kept visible at every zoom ([pang-2019](cards.md#pang-2019-mapsvstreemaps)) |
| Weak structure looks strong | soni-2018-perception, alnaami-2024-saliency (r10 M5) | weak levels drawn like strong ones | Weak level marked on the map itself (#78, m5-12) |
| Ribbon width drives the reading | fabrikant-2004-network (r10 M4) | "strongest links" ribbons | Width by coupling, not raw count |

**Weight of this evidence.** Most studies are small (n = 6–48), on small static
hierarchies, and none tests nested discs at our depth. The rows are cheap caption, legend
and linked-view rules; adopt them on principle (r10-users' § 7 warns that agent-run
"user tests" are not valid evidence), and treat any claim that our map is *easier to
read* than alternatives as unsupported.

**Shared maps (m5-15, m9-12).** r10-users' synthesis § 8.1 (P1–P5) covers what a summary
map reveals; this area adds no new source. Its one format consequence is F3's correction
(no graph digest, paths or modification times in a summary map) and a metadata key that
names the graph version a summary map was made from, so that re-export can warn (P3).

## 12. Read depth behind each takeaway

| Takeaway | Evidence and depth | Status |
|---|---|---|
| § 1.2 items 1, 2, 4–7 (tiles need no edge pass; one Hilbert sort; serial writer; adjacency dominates size; validator memory; tile count) | our code at the merge base, PMTiles reference code (20,000-case check), arithmetic; MSAGL.js code + paper (read in full by the earlier review) | checked in full (code and arithmetic) |
| § 1.2 item 3 (builder memory; parallel label rule) | arithmetic; blelloch-2012 **full** (round 3); tao-2021-kyrixs **full** (round 3) | checked in full; the full reads **corrected** the round-2 claim that Kyrix-S's border fix-up fits our rule; the speed-up of parallel labels is unmeasured (X8) |
| § 1.2 items 8–9 (child bound; label rule in the active-range model) | jonker-2017-graphmapping **full**, been-2010-activeranges **full**, been-2006-dynamiclabeling **full** (late papers); spec text | checked in full; item 9 proposes a wording fix only |
| § 2 F1, F2, F4–F14 | code (`sections.rs`, `tools/egmap.py`, `census.rs`, `write.rs`), spec text; F4 statistic set from heer-2025-mosaicselections (full) | checked in full |
| § 2 F3 | spec text + r10-users' full reads (hay-2008 and others) | corrected in round 2 |
| § 3 selection model | heer-2024-mosaic, satyanarayan-2017-vegalite, heer-2008-generalizedselection, heer-2025-mosaicselections: **full** (round 3); roberts-2007-cmv, wills-1996-selection: **full** (late papers) | sources checked in full; still a design proposal pending the desk test X7; four of five sources from one lab (§ 9) |
| § 4 rows added in round 2 | woodburn-2019, gleicher-2011, abello-2022 (full) | checked in full |
| § 5 progressive rule | fekete-2016 **partial**, moritz-2017 **partial**, zgraggen-2017 full | partial for the contract wording; the user evidence is full |
| § 6 static/live/WASM | graphia-2026 secondary, heer-2024-mosaic and heer-2025-mosaicselections full, deck.gl/sigma/cosmos.gl code | partial; the WASM memory walls are vendor or single-benchmark facts |
| § 10 cells vs discs | m1-07 [lab]; fiedler-2020 (full, round 3); nocaj-2012, paetzold-2025, muelder-2008, li-2026-ncp, pang-2019, woodburn-2019, auber-2013, kong-2010, goertler-2018, langevin-2015, gansner-2010 (full); heer-2010 (partial, not load-bearing) | checked in full; no study comparing discs and cells exists to 2018 (fiedler-2020); M13 is named |
| § 11 misreadings | this area's full reads + r10-users' cards (read depth in their cards) | checked; adopt on principle |

No second reader has checked these takeaways yet (PROTOCOL rule 3).
