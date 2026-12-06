---
title: Summary export: k-threshold merging, stripped provenance, a reconstruction test
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:medium, size:M, later
---
**Why.** `reveal=` is required when a map is written for sharing, with `"full"` or `"summary"` (`design/DECISIONS.md`, "What a shared map reveals"). The decision is right, but "summary" is not specified, and as the tile format stands it is not safe (`docs/research/sota-human-factors.md` § 3):
- tiles hold individual nodes (id, degree, tree path) and per-node adjacency ({{#m5-02-tile-format}}); without ids that is still a naively anonymized topology, and naive anonymization fails — Narayanan and Shmatikov re-identified 30.8% of the mapped users of an anonymized Twitter graph from Flickr data, at 12.1% error (S&P'09);
- exact counts with exact parent totals reveal any single hidden child by subtraction;
- provenance (path as given, modification time, input digest, fine inside a local `.eg`) becomes a leak if "About this map" copies it into a shared `.egmap`; attribute layers ({{#m5-03-tile-builder}}) add a channel, and the time slider of {{#m5-13-attribute-overlays}} will add one in 0.2.

Decided 2026-11-25, in v0.1, before the tile format freezes (`docs/research/README.md` H1).

**Scope**
- [x] What a summary map holds, written into `docs/spec/egmap.md` § 7 ({{#m5-02-tile-format}}): no node-level entities, no per-node adjacency, no search index, no node attributes; the reader and the writer refuse nodes and node-level arrays when the section table's `summary k` is set
- [ ] Regions with fewer than k nodes merged into the existing `aggregate` region kind — merging, not hiding a number, so "parent = sum of shown children" stays exact and nothing is left to subtract
- [ ] Inter-region edge aggregates below k merged into "other", with totals that stay consistent
- [ ] Provenance reduced to a label; attribute layers off unless asked for; the rule is written so that 0.2's time slider ({{#m5-13-attribute-overlays}}) follows it with no format change
- [ ] k written in the file's metadata and in the caption ("groups under k hidden"); its default and its name chosen here, recorded in `design/DECISIONS.md`
- [ ] The export path of {{#m5-09-static-export}} (`--reveal summary`, `reveal="summary"`) writes exactly this
- [ ] Secondary suppression (r10 P1; hundepool-2026-sdchandbook § 5.3): every merged group itself holds ≥ k nodes and ≥ 2 members, else it is recoverable by subtraction. Detect blocks of density 0 or 1 (every pair known) and hubs that dominate a small region's volume (dominance check, § 4.2.1; liu-2008-identity), and merge them too
- [ ] An adversarial test that tries to reconstruct any hidden count (a small region's size, a node's degree, an edge below k) from the file, by subtraction or from any section, and must fail. It bounds every hidden count with a linear or integer program, a feasibility interval, not only by subtraction: a table with rule-of-three suppression still had one solution (garfinkel-2019-reconstruction; r10 P2)
- [ ] One summary map per graph version is the documented rule; re-exporting a summary of the same graph with another k, seed, resolution or version warns, because two summaries can be differenced (r10 P3; dinur-2003-revealing)
- [ ] A summary map omits the graph identity digest, paths and modification times: the digest is a fingerprint that confirms a candidate graph (r10 P5; {{#f4-01-egmap-freeze}} F3). A full map carries the engine version, the graph identity and the map parameters
- [ ] Wording (r10 P4 and § 8.1, after hay-2008-resisting Def. 3): "regions of at least k nodes with exact counts; from this file alone, structure cannot narrow a node to fewer than k". It must hold for every leaf, `aggregate` and "other". The docs add that linking with outside data can name regions (nilizadeh-2014-community), and withdraw the claim that k-merging is new as a map technique

**Acceptance**
- The reconstruction test fails to recover any hidden count on every oracle graph and on lj
- A summary map of lj contains no node id, no per-node record and no provenance path, checked by reading every section of the file
- Every number shown in a summary map still adds up: each parent equals the sum of its shown children, "other" included

**Feeds.** {{#m5-09-static-export}}, {{#m5-12-honest-map}} (the caption), {{#m9-02-mcp-server}} (the reveal level applies to agent sessions), {{#m9-12-dp-map-export}}.

**Pointers.** `docs/research/sota-human-factors.md` § 2 ("Privacy of released graph summaries"), § 3 (the "What a shared map reveals" row), § 4 challenge 1, § 5.

**Depends on** {{#m5-02-tile-format}}, {{#m5-03-tile-builder}}, {{#f4-01-egmap-freeze}}
