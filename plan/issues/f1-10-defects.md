---
title: Audit defects: each fixed with a test that failed before
milestone: F1 · Foundations
labels: type:feature, area:foundations, P0, risk:low, size:M
---
**Goal.** The defects that the review of 2026-12 found, and that no other issue owns, are fixed. Each fix comes with a test that fails on the code before it.

**Context and fix, one per defect** (ids from `docs/research/review-2026-12/audit/issues.md` § 2 and REPORT § 3.1)
- [ ] **D-05.** Benchmark rows record `cache.mode = "warm"` for runs that evict the data part first; the spec says the first pass is cold (`bench/specs/semi-external.toml` l. 8; default at `crates/everygraph-bench/src/harness/spec.rs` l. 817). Fix: the row records what the command did. Test: a spec case that evicts writes `cold`.
- [ ] **D-18.** Leiden's fast mode allocates its block order without a reservation (`crates/everygraph-community/src/level.rs` l. 612–614, about 0.25 B/node). Fix: reserve it. Test: the planned bound holds against `Budget::peak` in fast mode on the oracle corpus.
- [ ] **D-19.** `Compressed::neighbors` grows a buffer to a degree the file declares with `Vec::resize`, which aborts instead of returning an error; a crafted file of about 5.4 GB can ask for 16 GiB (`crates/everygraph-format/src/adjacency/decode.rs` l. 185–189, 443–452). Fix: bound the buffer by the record length and reserve it against the budget; a list too large returns an error. Test: a crafted small file whose declared degree exceeds its record length is refused with an error, under the counting allocator. Taken from {{#m2-14-verify}}.
- [ ] **D-25.** `Table.to_arrow()` raises a bare `ModuleNotFoundError` when `pyarrow` is missing (`crates/everygraph-py/pyproject.toml` has no dependencies). Fix: the error names the way forward (`pip install pyarrow`) in the form of `docs/api-sketch.md` § 3.10. Test: a Python test with `pyarrow` hidden.
- [ ] **TSV escaping.** Piped TSV output escapes neither tabs nor newlines (`crates/everygraph-cli/src/table.rs` l. 387–400; r12 T6). Fix: escape them as `docs/api-sketch.md` § 5.3 decides; if it does not decide, record the rule in `design/DECISIONS.md` (proposal: `\t`, `\n`, `\\`, as PostgreSQL's text `COPY`). Test: a node key with a tab and a newline round-trips.
- [ ] **`.egmap` unknown element codes.** Readers refuse unknown element codes, against the specification (`crates/everygraph-map/src/egmap/sections.rs` l. 43–51, 240–241; `tools/egmap.py` l. 355; `docs/spec/egmap.md` l. 453–454; r4 F1). Fix: skip them as the spec says, in both readers. Test: a file with an unknown code opens and the known sections read the same.
- [ ] **Oracle zero weights.** The oracle refuses zero weights that the semantics allow (`crates/everygraph-oracle/src/graph.rs` l. 111; r7 E3, `docs/research/review-2026-12/r7-trust/experiments/e3.md`). Fix: allow zero, and let the generators produce it. Test: SSSP with zero-weight edges and a zero-weight cycle in the oracle corpus. Certificates on top are {{#m3-16-metamorphic-oracle}}'s.
- [ ] **Free space written as 0.** When free space or memory is not known (macOS and Windows), the plan writes `"free_bytes": 0` (`crates/everygraph-cli/src/plan.rs` l. 398, 407, 450; r11 runner probe). Fix: an unknown value is absent from the plan, never 0. Test: the plan with the probe stubbed to "unknown".
- [ ] **D-13.** The kernels crate doc names a "triangles" kernel that does not exist (`crates/everygraph-kernels/src/lib.rs` l. 4). Fix the text (or let {{#m3-08-triangles}} make it true first, whichever lands earlier).

**Design.** Small, separate fixes; one pull request is enough. Each fix is the simplest that removes the defect. Defects owned elsewhere: D-01 and D-03 ({{#f1-03-node-array}}), D-14, D-16, D-17 ({{#f1-08-cli-planner}}), D-02 and D-09 ({{#m3-10-no-oom-ci}}), D-04 ({{#f0-11-close}}), D-15 ({{#f0-03-planner-time-model}}), D-22 ({{#m2-32-large-sections}}), D-06 (the aggregation A/B, {{#m4-12-performance-pass}}), D-07 (direct reads in the product path, {{#f1-04-source-seal}}), D-10 and D-11 (leftovers of closed issues: #48's one-pass components for streams, {{#f2-11-pass-counts}}; the Leiden experiments, {{#f3-03-quality-mode}}; the A/A delta calibration, {{#m3-12-perf-tracking}}; the state-on-disk regime of #45, {{#x-scale-02-external-node-state}}; #45's break-even, deleted by {{#f0-03-planner-time-model}}), D-08, D-23, D-24 (records, {{#f1-11-plan-hygiene}}), D-12 and D-21 (ADR amendments with the review), D-20 (the owner).

**Acceptance criteria**
- [ ] A failed scratch read during ingest is reported as a scratch error, not as a failed input read: `From<ReadError> for BuildError` no longer maps every read error to `BuildError::Text(TextError::Read)` (found by PR #518).
- [ ] Each box above ticked with its test name; each test fails on the commit before the fix (shown in the pull request)

**Design reference.** TSV and the `to_arrow` error are seen by users: `docs/api-sketch.md` § 3.10 and § 5.3; `docs/ux-contract.md` § 6.1.
