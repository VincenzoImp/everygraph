---
title: Ingest plans through the planner's stages and holders, and the second planner goes
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:high, size:L
---
**Goal.** Slice 7 of planner v2, split out of {{#f1-07-planner-v2}}: ingest plans through the same stages and holders as every call, with basis `sampled` and its cut as the checkpoint, and the engine owns admission for every caller. The second planner is deleted.

**Context**
- Ingest has a second planner: `crates/everygraph-ingest/src/build/estimate.rs` and `crates/everygraph-cli/src/plan.rs` (525 lines, its own `Regime`, hand-written JSON, the placeholders `OUTPUT_BYTES_PER_ENTRY = 3` and `MODEL_COMPRESSION_RATIO = 4`). Admission is in the engine (`Plan::admit`, slice 5); {{#f1-08-cli-planner}} calls it.

**Slice** (moved verbatim from {{#f1-07-planner-v2}}). Slice and step numbers below are those of {{#f1-07-planner-v2}}: slice 6 is {{#f1-34-explain}}, slice 7 is {{#f1-35-ingest-planner}}, and the leftovers of slices 2 to 5 are {{#f1-36-planner-v2-leftovers}}.
7. *Ingest plans through the same stages and holders* (left): basis `sampled`, the cut as its checkpoint; the second planner (`crates/everygraph-ingest/src/build/estimate.rs`, `crates/everygraph-cli/src/plan.rs` with its `Regime`, hand-written JSON and placeholders) deleted; `holders` and `regime.resident_share` in the CLI's and Python's ingest plan, so `AHEAD_OF_CODE` is empty.

Left to this slice by slice 3 (a sentence of {{#f1-07-planner-v2}} 3b, verbatim; the paragraph is in {{#f1-36-planner-v2-leftovers}}):
- A build has no smallest budget before its input is read, so where no figure is reported `eg.read` asks for a budget: slice 7 gives a build the default of its plan; the command line keeps `UNKNOWN_FREE_BUDGET` until {{#f1-08-cli-planner}}.

**Design** (step 8 of {{#f1-07-planner-v2}}, verbatim).
8. **Ingest** plans through the same stages and holders, with basis `sampled`, and its cut (where it has counted the input's distinct identifiers) is its checkpoint.

**Acceptance criteria**
- [ ] Ingest plans through the same stages and holders, basis `sampled`, with the cut as its checkpoint; `crates/everygraph-ingest/src/build/estimate.rs`'s and `crates/everygraph-cli/src/plan.rs`'s own planner, `Regime`, hand-written JSON, `OUTPUT_BYTES_PER_ENTRY` and `MODEL_COMPRESSION_RATIO` are deleted.
- [ ] The plan, refusal and event documents validate against the schemas of docs/ux-contract.md: the tests `plans_and_refusals_are_valid_against_the_closed_schemas` (crates/everygraph-engine/tests/planner.rs) run again (its ignore mark removed), and the Python tests check plans and events again (the early return in `validate`, crates/everygraph-py/tests/conftest.py, removed), and `AHEAD_OF_CODE` in crates/everygraph-cli/tests/support/schema.rs is empty.
- [ ] `for_each_record_chunk` (`ids/build.rs`, called from `Dictionary::open_sections`) reserves its buffer, sized `min(1 MiB, section length)`; then `"id dictionary"` leaves memtest's `INGEST_PHASES` (PR #707)
- [ ] Then the branch `f1-33-process-reserve` lands (`PROCESS_ITSELF` left out of the untracked ledger, so `untracked_peak_bytes` sees heap below the process reserve; test `everygraph-memtest/tests/reserve.rs`), and the CLI test `the_smallest_budget_holds_the_open_graph_and_the_printed_rows` is green: the about 100 KB left after the 1 MiB is found, or the slack is set from the allocator's resolution (PR #707, criterion 3 of {{#f1-33-nightly-no-oom-green}})
- [ ] The reservations before the cut are planned from the read, not a sample: at the admitted least a build is never refused before its cut with its own message (a random sweep found 29 of 240 inputs: id dictionary distinct keys, its write buffers, item counts; and 4,000,000 rows on 4 threads at 48.5 MB, text blocks in flight), and the dictionary's working set has a model, not the 2 MiB estimate (review of PR 704)
- [ ] The transposition's cut (in-adjacency of a directed graph) is a second checkpoint: its smallest budget is exact and works, and the claim is lowered there (PR 704: 4 of 41 budgets just above the least failed at "spill buffers")
- [ ] After the rows are given back at the cut, the build cuts again in the room the plan counted, or a test pins plan and layout equal on that path (`lists.rs::fill_lists`, review round 2 of PR 704)
- [ ] Test names and docs say what they check, not which review found it (`the_reviewed_builds_complete_where_they_went_wrong` and others); `Cut::needs` drops its "# Panics: Never" heading
- [ ] Tier-2 review, and a second review by Fable at medium effort (risk:high)

**Design reference.** `docs/ux-contract.md` § 3.2–3.6 (the plan and its holders, the machine-readable form) and P-22 (the checkpoint refusal); `docs/spec/eg-adjacency.md` for what the build writes.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-04-source-seal}}
