---
title: The CLI and Python share one copy of their common pieces, and the CLI records when a write finished after it finished
milestone: F2 · Engine on every machine
labels: type:feature, area:cli, P1, risk:low, size:M
---
**Goal.** The command line and Python use one copy of what both need, and the provenance a file records is true.

**Context.** F0's close ({{#f0-11-close}}) found one copy each, in the CLI and in Python, of `now_ns`, the job id, the "made" document and the call text; the two interfaces share no formatters; Python's `top` re-implements the kernels' top-k on a heap the ledger does not count. And a bug: the CLI sets `Provenance.finished` before the write runs (`crates/everygraph-cli/src/ingest.rs` sets `finished: now_ns()` before `native::write`).

**Acceptance criteria**
- [x] `Provenance.finished` is taken after the write; a test checks it is not before the last byte's write. (PR #780: `native::write` sets it after the last section)
- [x] One copy of each shared piece, in `everygraph-host`, used by both (PR #654 moved `now_ns` and `Machine` there); left: the ingest job's own `now_ns` (`crates/everygraph-ingest/src/native/job.rs`), and Python's `Table.top` (`crates/everygraph-py/src/table.rs`, a `BinaryHeap`), which uses the kernels' top-k under the ledger. (PR #785: `now_ns` in `everygraph-io`)
- [x] **Slice 1, first:** one text renderer and one message catalogue for the command line and Python (`docs/ux-contract.md` § 8, H-0; § 9 item 4): `render(events, surface, rendering, width) → text` as a pure function with no clock or probe of its own, in `everygraph-host`; every message string of both surfaces in one catalogue; the two copies of the plan, progress and error text go; the golden transcripts stay byte-identical (2026-12-06). It comes first because {{#f1-38-size-rounding}}, {{#f1-37-explain-preview-gaps}}, {{#f2-31-read-advice}} and {{#f2-44-progress-and-stop-checks}} change that text
- [x] `everygraph_io::storage()` reports the free space (built in PR #730; ticked when its macOS run 47653749268 is green) of the drive on macOS too: the CLI plan lost it there when PR #712 deleted the CLI's own copy of `disk()`
- [ ] The plan shows the free space of both places when scratch and output are on different drives (contract: free disk where scratch and output go; PR #730)
- [x] The read's input summary is an event of the native read, so `eg.read` samples its input once, not twice with `progress=True` (PR #730)
- [x] The CLI and Python measure "long" (the plan block of P-3) the same way, `everygraph run` prints the plan block of a long operation as Python does, and a column error is the same error on both surfaces (exit 2 on the CLI, `InvalidInput` in Python today; PR #730)
- [x] The catalogue entries still owned by one surface move to `everygraph-host`: the Python rewording of engine refusals (`from_plan`), `UnknownNode`, `InvalidInput` about a column, the internal error, the process-budget error, `Unsupported` (PR #730)
- [x] `Table.top` in Python takes the kernels' top-k over a column of values (today the kernels' top-k takes a kernels `Table`, Python's table holds Arrow columns): a top-k over a column in `everygraph-kernels`, then Python uses it (PR #777) (PR #785)
- [x] The host and the CLI use `everygraph_io::now_ns` (the one copy since PR #780) and the CLI drops its own `finished:` line, which `native::write` now sets (PR #785)
- [ ] `kernels::result::top` documents NaN (it ranks above +inf, as `total_cmp` orders), and `degrees([])` either refuses an empty node set as the other node-set parameters do or says that it gives no rows (review of PR #785)
- [ ] `everygraph-io`'s `table::Values::array` copies each result column inside the budget (today outside it, allowed by the lint with that reason) (PR #790)
