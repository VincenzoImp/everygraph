---
title: .egmap reader and writer brought to the spec text: unknown codes, map order, second-level tables, the 16 KiB head
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:medium, size:M
---
**Goal.** The Rust writer and reader of `.egmap` (`crates/everygraph-map/src/egmap/`) and the independent Python reader (`tools/egmap.py`) implement the text of `docs/spec/egmap.md` as it stands after the review, before the layout and the tile builder write files with them and before the viewer reads them. The decisions that still wait on a measurement or a choice stay in {{#f4-01-egmap-freeze}}.

**Context**
- `docs/spec/egmap.md` already holds the freeze decisions of the review (r4 `docs/research/review-2026-12/r4-maps/synthesis.md` § 2, items F1–F14; spec header and § 10). The code implements the version before them; the header says so.
- The layout ({{#m5-01-layout}}) and the tile builder ({{#m5-03-tile-builder}}) write map order and arrays. Built on today's code, they would write the old form and be changed again.
- The viewer ({{#m5-05-viewer-core}}) is built on this issue's fixture files, not on a built map, so that it starts beside the layout and the tile builder. The fixtures are therefore complete: every array, block and metadata key of the spec, at a size a test reads in full.
- Cliff C24 (`docs/research/review-2026-12/audit/cliffs.md`): the root directory and the section table must end within the first 16,384 bytes, so a build with many tiles or arrays is refused. The second-level tables (§ 5.4) and two leaf levels (§ 2.3) remove it.
- The readers' skip of unknown element codes is an audit defect fixed in {{#f1-10-defects}}; this issue adds the wider element set and checks both readers against fixtures.
- The selection model's needs ({{#f4-02-selection-model}}; `docs/api-sketch.md` § 3.8, "Materialized form"): map order (F2: `order.map`, `order.inverse`, `regions.first`) for node clauses and for selections as interval lists; `layers.<name>.hist` with the legend's bin edges, so a static `interval` clause is counted per bin and knows when an end falls inside one, `layers.<name>.region` statistics for exact counts over unions of regions, and `layers.<name>.node` for exact counts in a full map (F4); `time.*` with half-open buckets for the time window (F11). A summary map, which has no map order, supports region clauses, `match` on region names and `interval` clauses from bins. The model needs no other name: `predicate` clauses resolve in the engine, and saved selections and highlights are not stored in the file.

**Design.** Production practice: formats that last make unknown parts skippable and reserve names before they are needed (PMTiles v3 directories; Arrow IPC and Parquet readers skip unknown metadata), and ship a small corpus of files that every reader must open (the Parquet and Arrow integration files). Implement, in the Rust writer and reader and in `tools/egmap.py`, from the spec text alone:
- **F1** (§ 5.1): the element set u16, i32, i64, f64 (codes 2, 6, 7, 8); readers skip arrays of unknown codes.
- **F2** (§ 5.5): `order.map`, `order.inverse` and `regions.first`; node ids never change; a region is one interval of map positions.
- **F3** (§ 2.2): the `source` object and the `levels` array, with the weak flag written when {{#f3-04-level-strength}} provides it.
- **F4, F11** (§ 5.6): the reserved families `layers.<name>.*` and `time.*`, with their metadata keys.
- **F5 and C24** (§ 5.4): second-level tables for families of arrays; only families in the 16 KiB head.
- **F7, F8, F12, F13** (§ 1, § 2.3, § 4.2, § 9): u32 ids with the refusal message for larger graphs; writers use one directory level and readers accept two; the optional per-tile layer block; the validator's dense memory sized from the section table.
- **The fixtures** are written by the crate's example (`egmap_sample`) from the oracle's generator, never committed as bytes: a full map with every array of § 5.3, a layer of each element type, a `time.*` family and the per-tile layer block; a summary map (§ 7); a map with an array of an unknown element code and a family no 1.0 reader knows; a map whose arrays pass the head. `tools/check_egmap_readers.py` compares a dump of every fixture between the Rust reader and `tools/egmap.py`, value by value.

**Decisions.** None new: this issue builds what the spec text decided (ADR 0018; r4 § 2). Where the text is ambiguous or cannot be built as written, the pull request amends the text and says so in its body; a choice that changes a byte the text fixes is {{#f4-01-egmap-freeze}}'s, not this issue's.

**Lane.** Map, block 1 (`docs/ROADMAP.md`, "F3's and F4's lanes"): `everygraph-map`, `tools/egmap.py`, `tools/check_egmap_readers.py`, `docs/spec/egmap.md`; no lock. Ready now.

**Acceptance criteria**
- [ ] Fixture files cover every reserved name, the second-level table, the summary map and the unknown-code case; the Rust reader, `tools/egmap.py` and the official PMTiles JS and Python clients open them, and the two readers' dumps of every fixture are equal (`tools/check_egmap_readers.py`)
- [ ] A file with more arrays than the 16 KiB head can list writes and reads through second-level tables (a test that failed before: C24)
- [ ] `order.map` and `order.inverse` are inverse permutations in every written file, and every region's interval (`regions.first`, `regions.nodes`) holds exactly its nodes; `verify` checks both, and a seeded swap of two positions is caught
- [ ] The reader exposes `source.graph` and a function that compares it with an open `.eg`'s graph identity (`eg-container.md` § 6); a test shows that a map built from one graph does not match another and still matches its graph after the graph file is re-encoded. Nothing reads the digest today; the refusal is {{#m5-08-live-mode}}'s (2026-12-06)
- [ ] `verify` holds dense arrays sized from the section table, reserved from the ledger before the first tile is read; below that size it is refused with the size named (F13)
- [ ] Hostile input: every size a file declares in the new parts (a second-level table, a layer block, the `source` and `levels` keys) is checked against the bytes that hold it before anything is allocated; the container fuzz target of the payload and the section table covers the new parts ({{#m2-30-fuzz-ci}})
- [ ] The writer's fault-injection sweep (`tests/egmap.rs`) covers the new arrays: a failed write at any byte leaves no file that `verify` accepts
- [ ] `tools/mutants.sh file` on the changed files of `egmap/`: no missed mutant left unexplained
- [ ] The spec header no longer says the code implements an older version, except for the items {{#f4-01-egmap-freeze}} still holds
- [ ] The crate still builds for wasm32 (`tools/gate.sh`, `clippy-map-wasm`)
- [ ] Tier-2 review (on-disk format, a reader of untrusted bytes)

**Depends on** {{#f1-10-defects}}
