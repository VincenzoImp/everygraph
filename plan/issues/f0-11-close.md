---
title: F0 close: no unused or duplicated code, simplification pass, report
milestone: F0 · Rework to the new design
labels: type:infra, area:foundations, P0, risk:low, size:M
---
**Goal.** At the end of F0 the product crates hold no unused dependency, no unused public item and no duplicated helper. A simplification pass asks of each module whether it can be smaller. The report records what changed.

**Context**
- Unused dependency: `xxhash-rust` in `crates/everygraph-cli/Cargo.toml` (audit D-04; r7 E8, `docs/research/review-2026-12/r7-trust/experiments/e8.md`).
- Public functions that no product code calls, listed by the sweep of #327 and carried by {{#m2-31-cleanup-audit}}: `Dictionary::renumber`, `Dictionary::is_renumbered`, `Dictionary::range_search` (`ingest/src/ids/dict.rs`), `with_order`, `with_layout` (`ids/build.rs`), `ColumnType::edge_id` (`format/src/columns/mod.rs`), `into_source` (`container/read.rs`), `is_clean` (`columns/stats.rs`). Some may go with {{#f0-07-ingest-ids}}, which the close does not wait for: what the close removes from `ids/` it removes from today's code.
- Two examples that no benchmark spec, tool, CI job or open issue runs: `crates/everygraph-community/examples/map_bench.rs` (the map tree timed in-process; no spec runs it since the lab spec `hierarchy-shaping` was retired, `bench/README.md` "Retired specs") and `crates/everygraph-ingest/examples/build_ab.rs` (an exploratory A/B of #35; `bench/specs/build.toml` measures the build). Each is deleted, or a spec or issue that needs it is named.
- Three buffers allocated outside the memory accountant, marked `TODO(#416)`: the bounce buffer of `SegmentReader` (`core/src/segment.rs`) and the direct-I/O bounce buffers of `FileSource` and `BlockWriter` (`io/src/file.rs`, `io/src/sink.rs`).
- REPORT § 6.13, "How cleanliness is kept": no unused dependency (`cargo machete`), no unused public item, no duplicated helper, no leftover branch or scratch; a simplification pass at the end of every milestone.

**Design**
- Run `cargo machete` and a check for public items with no caller outside tests (for example `cargo +nightly rustdoc` JSON with a small script, or `cargo-udeps`-style tooling that runs on stable). Remove each finding, or record the caller that needs it (a test alone is not a caller). Then add `cargo machete` to the pull-request CI, failing on an unused dependency, so no later milestone brings one back.
- Route the three `TODO(#416)` buffers through the accountant, or record in one place why each is allowed.
- Simplification pass: for each product module, one line in the report: can it be smaller, with fewer types or variants, without losing a needed feature? Each "yes" is fixed here if small, or becomes an issue.
- A light dogfood pass: the commands of `README.md` and the stories of `docs/api-sketch.md` that run today give the same output as before F0, except the removed seconds ({{#f0-03-planner-time-model}}). F0 changes no result, so no official window is planned.
- `docs/reports/F0.md` (CLAUDE.md § 10): each exit criterion of {{#f0-00-epic}} with its evidence; source and test lines per crate before and after F0 (`tools/count_lines.py`); what was deleted, what was kept and why.

**Acceptance criteria**
- [x] No product code cites deleted lab code by a live path: `everygraph-kernels/src/proof.rs`, `everygraph-format/src/adjacency/svb.rs`, `everygraph-community/src/map/upper.rs` and `everygraph-community/examples/map_bench.rs` cite it as `79446ebc88b2:<path>` or no longer need it.
- [x] `cargo machete` reports nothing for product crates; its output in the pull request
- [x] `cargo machete` runs in the pull-request CI and fails on an unused dependency (a CI run on a branch that adds one, linked)
- [x] The unused-public-item check reports nothing, or each item has a named caller
- [x] No `TODO(#416)` left
- [x] The counting allocator shows no heap outside the ledger that grows with threads on a direct-read scan and a direct-write ingest, at 1 and 16 threads (the direct-I/O buffers are 1 MiB per thread for reads and 1 MiB per write; second review of PR #546); a budget too small for them is refused before the run with the smallest budget.
- [x] The simplification table, with an issue for each change not made here
- [x] `docs/reports/F0.md` merged

**Depends on** {{#f0-01-sources}}, {{#f0-02-one-node-array}}, {{#f0-03-planner-time-model}}, {{#f0-04-engine-crate}}, {{#f0-05-frontier-primitive}}, {{#f0-06-block-cache}}, {{#f0-08-leiden-variants}}, {{#f0-09-lab}}, {{#f0-10-tests}}
