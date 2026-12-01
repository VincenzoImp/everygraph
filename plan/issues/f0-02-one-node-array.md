---
title: One per-node array type replaces the five per-node containers
milestone: F0 · Rework to the new design
labels: type:feature, area:engine, P0, risk:medium, size:L
---
**Goal.** Every fixed-length array of per-node or per-entry state in product code is one type, in a plain and an atomic form, reserved against the memory budget. Its segment rule is the one the review measured.

**Context**
- Five containers hold per-node state today (REPORT § 6.5; r11 synthesis § 3.1 fact 7; `docs/research/review-2026-12/r2-kernels/primitives.md` § 1):
  - `SegVec` (`crates/everygraph-core/src/seg_vec.rs` l. 63), segmented in allocations of at most `MAX_ALLOCATION_BYTES` = 1 GiB (l. 18);
  - `Vec<Atomic…>` with a separate `Reservation`, in four copies: the `Atomics` alias (`crates/everygraph-kernels/src/lib.rs` l. 93), SSSP's `bits` (`sssp.rs` l. 70, 151), BFS's `distance` and `parent` (`traversal.rs` l. 46–49, 206, 271), components' `size` (`components.rs` l. 217);
  - `NodeCells` (`edge_map/node.rs` l. 179), one `Vec<AtomicU32>`;
  - SCC's `Pieces` (`scc.rs` l. 95), atomics in 1 GiB pieces;
  - community's `Column` (`crates/everygraph-community/src/column.rs` l. 16), one `Vec` per column, refused above 1 GiB on 32-bit targets.
- r8 E1 (exploratory, `docs/research/review-2026-12/r8-scale/experiments/e1.md`): with 1 GiB segments, PageRank runs at 1.00× and union–find at 1.47–1.56× of one allocation. One segment as large as needed on 64-bit native targets runs 2^29-node WCC and PageRank in memory with peaks within 0.3% of the plan. So: one segment on 64-bit native targets (from the page backend of `everygraph-io`), 1 GiB segments on wasm32 only. ADR 0002 records the rule (amended with the review).
- Today's segment limits are the reason every operation is refused above 2^27 nodes (audit C1, D-01, D-03).

**Design.** One array type, as GBBS and NetworKit hold node state in one flat array (`parlay::sequence`, `std::vector`; primitives.md § 1), with what they lack: the budget.
- Fixed length, set when made; made in parallel; every byte reserved in the ledger before it is allocated; the reservation released on drop.
- Plain (`T: Copy`) and atomic forms. Indexing by a branded `Node<'g>` without a bounds check, as `PerNode` and `NodeCells` do today (`edge_map/node.rs`).
- Segment rule: one segment on 64-bit native targets, 1 GiB segments on wasm32, chosen in one place. The hot loops index one slice on 64-bit native targets.
- The API leaves room for what {{#f1-03-node-array}} adds, because REPORT § 6.5 says these are hard to add later: a placement setting (only first touch in this issue) and an index type that can widen to u64 (u32 in this issue).
- `SegVec` stays only where a vector grows (frontier lists, ingest buffers). Both types use the same page backend.
- `Column`, `NodeCells`, `Pieces` and the four `Vec<Atomic>` copies are deleted, with their call sites moved.

Not in this issue: removing the 2^27-node refusals and caps (`run.rs` l. 356–388 and the `#169` notes in `edge_map/`, `kcore.rs`, `view.rs`). They stay until {{#f1-03-node-array}}, which lifts them with tests above 2^27 nodes. No result changes here.

**Acceptance criteria**
- [ ] One per-node array type in `everygraph-core`; `rg 'struct Pieces|struct Column<T>|Vec<Atomic|SegVec::try_with_len' crates` finds no product use outside it (a `SegVec` stays only where a vector grows), and `NodeCells` holds no storage of its own (it stays as the branded view that loads a `Node` without a check, over a `NodeArray`)
- [ ] The determinism grid and the oracle corpus give the same hashes as before
- [ ] The plan's memory bound still holds against `Budget::peak` on the oracle corpus (`crates/everygraph-kernels/tests/planner.rs`)
- [ ] An interleaved A/B on union–find components and PageRank, orkut, 16 threads, before and after: the ratio and its interval in the pull request (exploratory). A slowdown is a finding with its cause, not a silent change
- [ ] A wasm32 test crosses a segment boundary with a small segment size
- [ ] Tier-2 review (unchecked indexing, atomics, memory accounting)

**Slice 1** (`Part of #407`): `everygraph_core::NodeArray` (plain and atomic, the segment rule, first-touch `Placement`, a `usize` index, a parallel fill in the core's one `unsafe` module) and every per-node array of `everygraph-kernels` (the `Atomics` alias, SSSP's `bits`, BFS's `distance`, `parent` and seen bits, components' sizes and numbers, `NodeCells`' storage, `NodeSet`, SCC's `Pieces`, k-core, PageRank, degrees, a view's touched bits), the result columns of `run::Column` and their readers in `everygraph-py` and `everygraph-cli`, and the per-node bits of `everygraph-query`.

**What is left**
- Community: `Column` (`crates/everygraph-community/src/column.rs`) and its call sites, after {{#f3-02-leiden-schedule}} merges.
- Per-entry arrays: the pair weights of `run.rs` (`edge_weights`, `Lanes::weights`), `View::gather` and the view selections of `everygraph-query` (`select`, `Events::kept`). They meet the 1 GiB cap of `SegVec` (C2), which {{#f1-03-node-array}} lifts with tests above 2^27 entries; moving them here would lift it untested.
- Per-node and per-entry arrays of the sources, left while the `Source` rework (#510) settles: `edge_map/view.rs` l. 127 (node and entry bits of a view), 182 (`view degrees`), 241 (`view offsets`), 364 (`View::gather`), 465–466 (`view rank directory`, `view parent ids`); `edge_map/source.rs` l. 547 and 570 (the raw copy's offsets and edges, which also meet the C22 cap of f1-03).
- `everygraph-map`'s verifier (`egmap/verify.rs` l. 51, 118–120: per-region arrays) and the query's hash tables (`seen.rs` l. 128, 162), which are fixed-length per table.
- Fixed-length arrays that are not per node: component sizes and roots (`components::number`), shells, top-k, the frontier runs of `edge_map/mod.rs`, the block cache's maps. They stay `SegVec` until a second slice decides whether "per entry" covers them.
- The allocation rule's advice in the four identical `clippy.toml` files (kernels, community, map, query) still names `SegVec::try_with_len` for a buffer of fixed length; it changes with community's slice.
- Outside this crate set: `everygraph-ingest`'s `Fingerprints` and edge atomics (`build/rows.rs`), when ingest is free.

**Depends on** {{#f0-01-sources}}
