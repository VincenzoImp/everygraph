---
title: The ingest lane's crates hold no open finding that F2's exit needs
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P1, risk:low, size:M
---
**Goal.** One place for the findings on the crates of the Ingest lane (`docs/ROADMAP.md`, "F2's lanes") that F2's exit needs (`CLAUDE.md` § 2): a lane on these crates takes the ready boxes here into its next block. A bug goes to the issue it concerns first; when it lands here, this issue carries the label `correctness` while it holds it.

**Crates.** `everygraph-ingest` and its `ingest-dict` lock.

**Acceptance criteria**
- [x] `crates/everygraph-ingest/tests/heap_peak.rs` (2,267 lines) is split into one module per reader or phase, so that two lanes on ingest touch different test files (the process review of 2026-12-09) — done: PR #947: commit 2; the same 24 test names; `docs/checks.md` names `tests/heap_peak/`.
- [x] The 34 missed mutants of everygraph-ingest in the queue's `mutants diff` at 4b2d094a1 (2026-12-09), each killed or explained: `ids/dict.rs` `open_sections` (573), `verify` (1090, 1105) and `renumber_into` (1222, 1368–1369); `ids/scratch.rs` `in_rounds` (294–341) and `Scatter::finish` (479); `ids/mod.rs` `DictionaryError::source`; `ids/table.rs` `KeyTable::find` → `None`; `parquet/pages.rs` `decompress` (801); `text/decompress.rs` `zstd_decoder` (55–57, the bound of f2-52's heap-test box) — done: PR #947: the log lists 35 lines. Killed (each checked by applying it by hand and running the named test; `tools/mutants.sh file` could not run: the host lock's class `long` was held by the queue's `sizes`):

**Depends on** nothing.
