---
title: The CLI and Python share one copy of their common pieces, and the CLI records when a write finished after it finished
milestone: F1 · Foundations
labels: type:feature, area:cli, P1, risk:low, size:M
---
**Goal.** The command line and Python use one copy of what both need, and the provenance a file records is true.

**Context.** F0's close ({{#f0-11-close}}) found one copy each, in the CLI and in Python, of `now_ns`, the job id, the "made" document and the call text; the two interfaces share no formatters; Python's `top` re-implements the kernels' top-k on a heap the ledger does not count. And a bug: the CLI sets `Provenance.finished` before the write runs (`crates/everygraph-cli/src/ingest.rs` sets `finished: now_ns()` before `native::write`).

**Acceptance criteria**
- [ ] `Provenance.finished` is taken after the write; a test checks it is not before the last byte's write.
- [ ] One copy of each shared piece, in `everygraph-host`, used by both (PR #654 moved `now_ns` and `Machine` there); left: the ingest job's own `now_ns` (`crates/everygraph-ingest/src/native/job.rs`), and Python's `Table.top` (`crates/everygraph-py/src/table.rs`, a `BinaryHeap`), which uses the kernels' top-k under the ledger.
- [ ] **Slice 1, first:** one text renderer and one message catalogue for the command line and Python (`docs/ux-contract.md` § 8, H-0; § 9 item 4): `render(events, surface, rendering, width) → text` as a pure function with no clock or probe of its own, in `everygraph-host`; every message string of both surfaces in one catalogue; the two copies of the plan, progress and error text go; the golden transcripts stay byte-identical (2026-12-06). It comes first because {{#f1-38-size-rounding}}, {{#f1-37-explain-preview-gaps}}, {{#f2-31-read-advice}} and {{#f2-44-progress-and-stop-checks}} change that text
- [ ] `everygraph_io::storage()` reports the free space of the drive on macOS too: the CLI plan lost it there when PR #712 deleted the CLI's own copy of `disk()`
