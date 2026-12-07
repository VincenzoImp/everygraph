---
title: Sources: six implementations become compressed, raw and view
milestone: F0 · Rework to the new design
labels: type:feature, area:engine, P0, risk:medium, size:L
---
**Goal.** The edge-map framework has three sources: compressed, raw and view. Each hands out the same lists as today.

**Context**
- `crates/everygraph-kernels/src/edge_map/source.rs` (module table, l. 5–12) lists six implementations of `pub unsafe trait Source` (l. 61): `Csr` (raw slices, l. 315), `RawCopy` (an owned raw copy in parts, l. 564), `Compressed` (the codec over a heap buffer or a map, l. 937), `Stream` (raw targets through a `ByteSource`, l. 1196), `CompressedStream` (`compressed_stream.rs` l. 447) and `View` (`view.rs` l. 583).
- `Stream` has no product user. Only tests, `examples/edge_map_bench.rs` and the no-OOM suite use it (`crates/everygraph-memtest/src/ops.rs` l. 471–473). So the no-OOM suite tests a stream that no product path runs (audit defect D-09, `docs/research/review-2026-12/audit/issues.md` § 2).
- `Csr` and `RawCopy` hold the same thing, raw offsets and targets: one borrows slices, one owns parts. `Csr` has product users: Leiden's quotient graphs (`crates/everygraph-community/src/aggregate.rs`) and the oracle.
- `Compressed` and `CompressedStream` decode the same codec. They differ only in where the bytes come from: memory (a heap buffer or a map) or a `ByteSource` read in windows.
- A new required method of the trait touched six implementations in #307 (REPORT § 6.6; r11 synthesis § 3.1 fact 8). Fewer implementations make that cheaper; sealing the trait is {{#f1-04-source-seal}}'s.

**Design.** The form GBBS and Ligra+ use: one edge map over a few graph representations behind one interface (`docs/research/review-2026-12/r2-kernels/primitives.md` § 1).
- **Compressed.** One type over the adjacency codec. Its bytes come from memory (a heap buffer or a map) or from a `ByteSource` read in windows. Today's `Compressed` and `CompressedStream` become its two backings. The read modes (buffered or direct streams) are {{#f1-04-source-seal}}'s; this issue only gives them one home.
- **Raw.** One type over raw offsets and targets, borrowed or owned. Today's `Csr` and `RawCopy` become its two backings.
- **View.** Unchanged, over the two above.
- `Stream` is deleted. Its tests and benchmark arms move to the compressed stream, which is the product's stream. The no-OOM suite's streamed operation then runs the product stream (the first half of D-09; {{#m3-10-no-oom-ci}} owns the rest).

Simplest form: no new behaviour. The same lists, in the same order, from every source.

**A fully resident stream costs what in memory costs.** With the whole data part in memory, the windowed backing still costs 1.22–1.65× of the mapped source on sk-2005 and europe-osm, and 1.15–1.44× on Friendster: a per-node cost of the stream path, largest at few entries per node (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 2, exploratory). With one compressed type, a window that lies in memory is decoded in place through the same per-list path as the memory backing, so the planner never pays that cost for data that is already in memory (ADR 0011).

**Acceptance criteria**
- [x] `source.rs`, `compressed_stream.rs` and `view.rs` define three source types; `Stream` and its file-level code are gone (`rg '\bStream::new|RawCopy|Csr::new|CompressedStream' crates` finds nothing)
- [x] The determinism grid and the oracle's cross-source check give the same hashes as before, on every source and thread count (`crates/everygraph-determinism`, `crates/everygraph-oracle`)
- [x] The no-OOM suite's streamed operation runs the compressed stream (`crates/everygraph-memtest/src/ops.rs`)
- [x] An interleaved A/B, PageRank and WCC on orkut, sk-2005 and europe-osm at 16 threads: the compressed source with every window in memory against the memory backing; the same time within the A/B interval, or the gap recorded with its cause and an issue (exploratory, ratios with intervals in the pull request)
- [x] The pull request states source lines of `edge_map/` before and after
- [x] Tier-2 review (an `unsafe` trait and its implementations, CLAUDE.md § 4)
