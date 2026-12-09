---
title: Freeze .egmap 1.0: the last decisions (adjacency encoding, colour rule, coordinate precision), then the spec frozen
milestone: F4 · The map
labels: type:spec, area:map, P0, risk:medium, size:M
---
**Goal.** The items of the freeze checklist that wait on a measurement or a choice are decided, written into `docs/spec/egmap.md` and built in the three readers (Rust, `tools/egmap.py`, the viewer's TypeScript reader); then the spec is marked 1.0 frozen. The items already decided in the spec text are built by {{#f4-03-egmap-code-to-spec}}. The release ({{#m8-08-release}}) depends on this issue.

**Context.** The freeze checklist is r4 § 2 (`docs/research/review-2026-12/r4-maps/synthesis.md`), checked against `crates/everygraph-map/src/egmap/`. The second reading confirmed F1 in code and resolved two conflicts (`coherence.md` § 3.7, § 3.8). The audit found the freeze assigned to closed #68 while #69, #70, #79, #196 and #308 still change bytes (audit `issues.md`, recommendation 6). {{#f2-26-architecture-review}} decides, before this freeze, what the generalizations of the handoff need from the format (layouts as artifacts, external coordinates, several maps of one graph, completeness metadata): what it adopts is written into the spec here.

**Design.** Production practice: formats that last make unknown parts skippable and reserve names before they are needed (PMTiles v3 directories and tile types; Arrow IPC and Parquet readers skip unknown metadata and fields), and freeze only after a second, independent reader has read every part (PMTiles' JS and Python clients; Parquet's cross-implementation files). The checklist, with who builds each item: F1–F5, F7, F8, F11–F13 by {{#f4-03-egmap-code-to-spec}}; F6, F10, F14, the weak flag of F3, the search arrays and the coordinate precision here, after their inputs exist. Each item:

| # | Decision |
|---|---|
| F1 | Readers skip arrays with unknown element codes (the entry has offset and length); the element set adds u16, i32, i64, f64 (codes 2, 6, 7, 8). The reader fix itself is {{#f1-10-defects}}; this issue checks the readers against a fixture with an unknown code. |
| F2 | Map order through `order.map` (u32, map position → node id), `order.inverse` and `regions.first` (u64, first map position of a region). Never by renumbering the graph: node ids never change (r9 R4; `coherence.md` § 3.7). A region is one interval of map positions; selections are interval lists ({{#f4-02-selection-model}}). |
| F3 | A required `source` object (graph identity digest: the logical identity computed at build that {{#f1-15-eg-identity-and-results}} defines, so a re-encoded graph keeps its maps; node and edge counts, hierarchy result id and digest, layout parameters, engine version, seed) and a `levels` array (modularity, description length, weak flag from {{#f3-04-level-strength}}). A summary map omits the graph digest, paths and modification times: the digest is a fingerprint (r10 P5). |
| F4 | Reserved family `layers.<name>.*`: `node` (by map order), `region` (by region id), `hist` (per-region bins), each described in a `layers` metadata key (name, type, unit, legend bins, provenance). `region` and `hist` hold sufficient statistics (count, sum, mean-centred sum of squares, min, max), so any union of regions gives exact count, mean and variance; quantiles and distinct counts need mergeable sketches or an "approximate" flag. |
| F5 | A second-level table: arrays of one family (`layers.*`, `attributes.*`, `time.*`) listed in one chunked index array; only families sit in the 16 KiB head (each head entry costs 64 B). |
| F6 | `adjacency.*` stays the undirected projection; optional `adjacency.dir` (u8) and `adjacency.weight` reserved. Edge attributes come from the live engine only. The encoding of `adjacency.targets` follows {{#m5-03-tile-builder}}'s measurement in map order (r4 X4). |
| F7 | u32 node and region ids for 1.x, stated; a graph with ≥ 2^32 nodes or regions needs `.egmap` 2.0; the refusal message is written now. |
| F8 | Writers use one directory level; readers accept two. |
| F9 | `r` is geometry, not style; "size by result" is a glyph inside the disc. |
| F10 | The colour rule, decided here (below). |
| F11 | Reserved `time.*` (per-region bucket counts, chunked by region) with its bucket definition in the metadata. |
| F12 | The block number of an optional per-tile layer block (bit 31 clear), readable by 1.0 readers. |
| F13 | `verify` may use O(entities) dense memory, sized from the section table; the spec says how much. |
| F14 | Writer throughput: parallel compression with the same bytes (built in {{#m5-03-tile-builder}}); no format change. |

**F10, the colour rule** (REPORT § 10 row 5; `coherence.md` § 3.8). Decided on 2026-11-30 (`design/DECISIONS.md`, "Region colours: a hue family per top-level region"), with its preview (`viewer.html`, `data.html` § 2) and its dated evidence (fabrikant-2006-regions Exp. 2: 6.8 on a 9-point scale, t(47) = 8.51; one study, 2006, 48 people, point displays: r10 M1, `coherence.md` § 5): a hue family per top-level region, derived from `regions.parent`, nine anchors reused only by regions that do not touch, a neutral for aggregates and unlabelled regions. What the baked `colour` field (§ 3.2, today 0–4 of a five-colour assignment) means under that rule is a choice of this issue, not a visible one. Proposed: **the writer bakes the anchor index** (0–8, and 9 for the neutral) of each region's top-level region, computed with the algorithm of `design/preview/style/viewer-assets/region-family.js` on the top-level discs, so that every reader, a figure export and a later viewer version colour a file alike and a reader without the layout's geometry needs no "touch" graph; the viewer derives lightness by depth from `regions.parent`. The other form, retiring the field and leaving the anchors to each viewer, is taken only if the review of this issue shows the baked index cannot be kept equal to the reference algorithm. Either way the rule goes into the spec (§ 3.2, § 11 emptied) and ADR 0025.

**Also before the freeze**
- the coordinate precision result of {{#m5-17-coordinate-precision}};
- the content of `search.*` as {{#m5-04-search-index}} builds it, in § 5;
- the summary-map rules of {{#m5-15-summary-export}} expressible in the format: § 7 names the `other` kind, the label-only attribution and `summary k`, and a fixture summary map carries each, so that m5-15, which is built after the freeze, changes no byte of the format (a rule it finds missing is a minor version, § 8);
- the label wording of § 3.4 ("the level scheme of Been et al. 2006 § 5, one level per zoom; consistent, not optimal"; r4 § 1.2 item 9);
- what {{#f2-26-architecture-review}} adopts for `.egmap`.

**Also for the selection model.** The selection model's needs ({{#f4-02-selection-model}}; `docs/api-sketch.md` § 3.8, "Materialized form"): map order (F2: `order.map`, `order.inverse`, `regions.first`) for node clauses and for selections as interval lists; `layers.<name>.hist` with the legend's bin edges, so a static `interval` clause is counted per bin and knows when an end falls inside one, `layers.<name>.region` statistics for exact counts over unions of regions, and `layers.<name>.node` for exact counts in a full map (F4); `time.*` with half-open buckets for the time window (F11). A summary map, which has no map order, supports region clauses, `match` on region names and `interval` clauses from bins. The model needs no other name: `predicate` clauses resolve in the engine, and saved selections and highlights are not stored in the file.

**Decisions.** ADR 0018 is amended: `.egmap` 1.0 is frozen, with the encoding of `adjacency.targets` and its measurement, the coordinate frame with the scale it holds to, and the rule for 1.x (what a minor version may add, § 8). ADR 0025 is amended with the baked colour index. Each change that {{#f2-26-architecture-review}} adopts names its own ADR. After the freeze a change to a byte of 1.0 is a major version: the spec header says so, and `docs/tools/check_drift.py` or a test pins the fixtures' hashes so that a pull request that changes a frozen byte is red.

**Lane.** Map, block 4 (`docs/ROADMAP.md`, "F3's and F4's lanes"): `everygraph-map`, `tools/egmap.py`, `tools/check_egmap_readers.py`, `docs/spec/egmap.md`, and by path the reader module of `viewer/`. It is on the critical path to 0.1 and waits for F2's {{#f2-26-architecture-review}}; nothing else of F4 does. Its review is Fable's (a format, frozen for good).

**Acceptance criteria**
- [ ] F6 (from {{#m5-03-tile-builder}}'s measurement), F10 (the colour rule), F14 and the weak flag of F3 are in the spec and built in the three readers; m5-17's result and the content of `search.*` are in the spec
- [ ] The weak flag is per split, as `design/DECISIONS.md` decides ("Weak splits on the map"): the region arrays carry, for each region with children, the `weak` flag and the description length in bits with and without its split ({{#f3-04-level-strength}}), beside F3's per-level values; the viewer's panel and caption read them from there (2026-12-06)
- [ ] Each row above is in `docs/spec/egmap.md` with its decision, § 11 is empty, and the spec header says 1.0 frozen.
- [ ] Fixture files cover every reserved name and the unknown-code case; the Rust reader, `tools/egmap.py`, the viewer's TypeScript reader and the official PMTiles JS and Python clients open them, and the three readers' dumps of every fixture are equal (`tools/check_egmap_readers.py`).
- [ ] A 1.0 reader opens a file written with an array of an unknown element type and a layer family it does not know.
- [ ] A summary map contains no graph digest, path or modification time (test reading every section).
- [ ] The baked colour of every region of the lj and orkut maps equals what the reference algorithm gives on the same discs, and no two top-level regions that touch share an anchor (test); or the field is retired and the spec says so
- [ ] The fixtures' hashes are pinned: a change to a frozen byte fails a check and names this issue's ADR amendment
- [ ] The fuzz target of the payload and the section table covers the new parts ({{#m2-30-fuzz-ci}}).
- [ ] Tier-2 review by Fable (on-disk format)

**Depends on** {{#f2-26-architecture-review}}, {{#f4-03-egmap-code-to-spec}}, {{#f4-02-selection-model}}, {{#m5-17-coordinate-precision}}, {{#m5-03-tile-builder}}, {{#m5-04-search-index}}, {{#m5-05-viewer-core}}, {{#f3-04-level-strength}}, {{#m5-15-summary-export}}

**Design reference.** `design/preview/style/viewer.html` and `data.html` (what the viewer shows from the file); `design/DECISIONS.md` ("Region colours: a hue family per top-level region", "What a shared map reveals").
