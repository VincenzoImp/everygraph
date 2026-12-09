---
title: Summary export: k-threshold merging, stripped provenance, a reconstruction test
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:medium, size:M
---
**Goal.** A map written with `reveal="summary"` holds regions of at least k nodes with exact counts and nothing else: from the file alone, no hidden count can be recovered and structure cannot narrow a node to fewer than k. The guarantee is written down, built, and attacked by a test.

**Context.**
- `reveal=` is required when a map is written for sharing, with `"full"` or `"summary"` (`design/DECISIONS.md`, "What a shared map reveals"). The decision is right, but "summary" was not specified, and a map without identifiers is not safe by itself (`docs/research/sota-human-factors.md` § 3):
  - tiles hold individual nodes (id, degree, tree path) and per-node adjacency ({{#m5-02-tile-format}}); without ids that is still a naively anonymized topology, and naive anonymization fails — Narayanan and Shmatikov re-identified 30.8% of the mapped users of an anonymized Twitter graph from Flickr data, at 12.1% error (S&P'09);
  - exact counts with exact parent totals reveal any single hidden child by subtraction;
  - provenance (path as given, modification time, input digest, fine inside a local `.eg`) becomes a leak if "About this map" copies it into a shared `.egmap`; attribute layers ({{#m5-03-tile-builder}}) add a channel, and the time slider of {{#m5-13-attribute-overlays}} will add one in 0.2.
- Decided 2026-11-25, in v0.1, before the tile format freezes (`docs/research/README.md` H1). What a summary map holds is in `docs/spec/egmap.md` § 7 ({{#m5-02-tile-format}}): no node-level entities, no per-node adjacency, no search index, no node attributes; the reader and the writer refuse nodes and node-level arrays when the section table's `summary k` is set. {{#f4-01-egmap-freeze}} freezes the names this issue needs (the `other` kind, the label-only attribution, `summary k`) with a fixture, so this issue changes no byte of the format.
- A table with rule-of-three suppression still had one solution (garfinkel-2019-reconstruction; r10 P2): subtraction is not the only attack. Two summaries of one graph can be differenced (r10 P3; dinur-2003-revealing). The graph identity digest confirms a candidate graph (r10 P5).

**Design.** Production practice: statistical disclosure control for published tables (hundepool-2026-sdchandbook: a threshold rule, a dominance rule, secondary suppression, and an audit that bounds every suppressed cell by a linear program; τ-Argus and the statistical offices' releases work this way). We merge instead of suppressing, so that every number shown stays exact.
- **Merging, not hiding.** Regions with fewer than k nodes are merged into the `aggregate` kind of their parent; a merged group itself holds at least k nodes and at least 2 members, else it is merged upwards (secondary suppression, r10 P1; § 5.3 of the handbook). "Parent = sum of shown children" stays exact and nothing is left to subtract.
- **Pairs.** Inter-region edge aggregates below k are merged into "other", with totals that stay consistent. Blocks of density 0 or 1 (every pair known) and hubs that dominate a small region's volume (the dominance check, § 4.2.1; liu-2008-identity) are merged too.
- **Provenance** reduced to a label; no graph identity digest, path or modification time; the engine version and the map's parameters stay. Attribute layers are off unless asked for, and a layer that is asked for follows the same k on its bins and statistics (a bin under k joins its neighbour; a region's minimum and maximum are dropped, since they are single nodes' values); the rule is written so that 0.2's time slider ({{#m5-13-attribute-overlays}}) follows it with no format change.
- **k** is written in the file's metadata and in the caption. Its default and the option's name are a visible choice: `design/preview/map.md` § M3.
- **One summary per graph version** is the documented rule; re-exporting a summary of the same graph with another k, seed, resolution or version warns (the words in `design/preview/map.md` § M3), because two summaries can be differenced. The working map records which summaries were written (k, seed, parameters; no path).
- **The attacker** is a test written apart from the builder, in the oracle's Python over `tools/egmap.py`: from the file alone it writes every count the file states as a linear constraint over the hidden counts (a small region's size, a node's degree, a pair below k) and bounds each with a linear and an integer program; a hidden count whose feasible interval is a single value, or narrower than the rule allows, is a failure.
- The summary is built by the tile builder's pipeline from the same artifacts as the full map (a content rule of its own, then the same sort, streams and writer); the export path of {{#m5-09-static-export}} calls it.

**Decisions.** A new ADR, "What a summary map guarantees": the claim in the words below, the threat it covers (the file alone) and the ones it does not (linking with outside data, two summaries of one graph), the merge rules, and the attacker test as its check. It is a promise a user relies on, so a change to it follows `CLAUDE.md` § 5. The default k and the option's name are a row of `design/DECISIONS.md` after the owner's choice.

**Lane.** Map, block 5 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with the writer's boxes of {{#m5-09-static-export}}: `everygraph-map`, `tools/egmap.py`; the attacker under `oracle/`.

**Acceptance criteria**
- [x] What a summary map holds, written into `docs/spec/egmap.md` § 7 ({{#m5-02-tile-format}}): no node-level entities, no per-node adjacency, no search index, no node attributes; the reader and the writer refuse nodes and node-level arrays when the section table's `summary k` is set
- [ ] Every leaf, `aggregate` and "other" of a summary map of every oracle graph and of lj holds at least k nodes, and every merged group at least 2 members (test reading the file)
- [ ] Every number shown still adds up: each parent equals the sum of its shown children, "other" included, and the root's totals equal the graph's (test)
- [ ] The attacker fails to recover or to narrow any hidden count on every oracle graph and on lj, at two values of k; a seeded leak (one region left under k, one unmerged pair, a block of density 1) is found by it
- [ ] A summary map of lj contains no node id, no per-node record, no graph identity digest, no path and no modification time, checked by reading every section of the file; a full map carries the engine version, the graph identity and the map parameters
- [ ] A layer asked for in a summary follows k: no bin under k and no minimum or maximum of a region (test); with no layer asked for, the file has none
- [ ] k is in the metadata and in the caption; re-exporting a summary of the same graph with another k, seed, resolution or version warns with the decided words (test through the export function)
- [ ] The ADR and the docs carry the wording (r10 P4 and § 8.1, after hay-2008-resisting Def. 3): "regions of at least k nodes with exact counts; from this file alone, structure cannot narrow a node to fewer than k"; the docs add that linking with outside data can name regions (nilizadeh-2014-community), and withdraw the claim that k-merging is new as a map technique
- [ ] The summary has the same bytes at 1, 4 and 16 threads and at two budgets
- [ ] Tier-2 review (a guarantee, an on-disk format's writer)

**Feeds.** {{#m5-09-static-export}}, {{#m5-12-honest-map}} (the caption), {{#m9-02-mcp-server}} (the reveal level applies to agent sessions), {{#m9-12-dp-map-export}}.

**Pointers.** `docs/research/sota-human-factors.md` § 2 ("Privacy of released graph summaries"), § 3 (the "What a shared map reveals" row), § 4 challenge 1, § 5.

**Depends on** {{#m5-02-tile-format}}, {{#m5-03-tile-builder}}, {{#f4-01-egmap-freeze}}

**Design reference.** `design/DECISIONS.md` ("What a shared map reveals"); `design/preview/style/export.html` § 3 (the shared-map page: "Regions and counts only. Individual addresses are not in this file."); `design/preview/map.md` § M3 (for the owner's eye: k's default, its option and the caption's words).
