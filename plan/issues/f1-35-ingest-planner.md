---
title: Ingest plans through the planner's stages and holders, and the second planner goes
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:high, size:L
---
**Goal.** Slice 7 of planner v2, split out of {{#f1-07-planner-v2}}: ingest plans through the same stages and holders as every call, with basis `sampled` and its cut as the checkpoint, and the engine owns admission for every caller. The second planner is deleted.

**Context**
- Ingest has a second planner: `crates/everygraph-cli/src/plan.rs` (`crates/everygraph-ingest/src/build/estimate.rs` went with PR #689) (525 lines, its own `Regime`, hand-written JSON, the placeholders `OUTPUT_BYTES_PER_ENTRY = 3` and `MODEL_COMPRESSION_RATIO = 4`). Admission is in the engine (`Plan::admit`, slice 5); {{#f1-08-cli-planner}} calls it.

**Slice** (moved verbatim from {{#f1-07-planner-v2}}). Slice and step numbers below are those of {{#f1-07-planner-v2}}: slice 6 is {{#f1-34-explain}}, slice 7 is {{#f1-35-ingest-planner}}, and the leftovers of slices 2 to 5 are {{#f1-36-planner-v2-leftovers}}.
7. *Ingest plans through the same stages and holders* (left): basis `sampled`, the cut as its checkpoint; the second planner (`crates/everygraph-ingest/src/build/estimate.rs`, `crates/everygraph-cli/src/plan.rs` with its `Regime`, hand-written JSON and placeholders) deleted; `holders` and `regime.resident_share` in the CLI's and Python's ingest plan, so `AHEAD_OF_CODE` is empty.

Left to this slice by slice 3 (a sentence of {{#f1-07-planner-v2}} 3b, verbatim; the paragraph is in {{#f1-36-planner-v2-leftovers}}):
- A build has no smallest budget before its input is read, so where no figure is reported `eg.read` asks for a budget: slice 7 gives a build the default of its plan; the command line keeps `UNKNOWN_FREE_BUDGET` until {{#f1-08-cli-planner}}.

**Design** (step 8 of {{#f1-07-planner-v2}}, verbatim).
8. **Ingest** plans through the same stages and holders, with basis `sampled`, and its cut (where it has counted the input's distinct identifiers) is its checkpoint.

**Acceptance criteria**
- [x] Ingest plans through the same stages and holders, basis `sampled`, with the cut as its checkpoint (`build/estimate.rs` went with PR #689); `crates/everygraph-cli/src/plan.rs`'s own planner, `Regime`, hand-written JSON, `OUTPUT_BYTES_PER_ENTRY` and `MODEL_COMPRESSION_RATIO` are deleted. (PRs #689, #704, #712; `MODEL_COMPRESSION_RATIO` and `MODEL_LINE_BYTES` stay only for a compressed input before its copy, until {{#f1-39-ingest-holds-what-it-plans}} samples it)
- [x] The plan, refusal and event documents validate against the schemas of docs/ux-contract.md: `plans_and_refusals_are_valid_against_the_closed_schemas` (crates/everygraph-engine/tests/planner.rs) runs and the Python tests check plans and events (both already true), and `AHEAD_OF_CODE` in crates/everygraph-cli/tests/support/schema.rs is empty (PR #712 removes it). (PR #712)
- [x] Tier-2 review, and a second review by Fable at medium effort (risk:high) (PR #704: Opus and Fable, then a second Fable round; PRs #689 and #712: Opus)

The build's own reservations that the reviews of PRs #704 and #707 found are {{#f1-39-ingest-holds-what-it-plans}}.

**Design reference.** `docs/ux-contract.md` § 3.2–3.6 (the plan and its holders, the machine-readable form) and P-22 (the checkpoint refusal); `docs/spec/eg-adjacency.md` for what the build writes.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-04-source-seal}}
