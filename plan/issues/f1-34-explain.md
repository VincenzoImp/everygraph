---
title: The text of explain and of a refusal, to the approved preview, Leiden's holders included
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** Slice 6 of planner v2, split out of {{#f1-07-planner-v2}}: `explain` before a run shows the stages and their holders with `least` and `most`, the derived representations, the regime, the read mode with its reason and the counted passes, with no seconds, in the text and JSON forms of the approved preview. A refusal offers two budgets.

**Slice** (moved verbatim from {{#f1-07-planner-v2}}). Slice and step numbers below are those of {{#f1-07-planner-v2}}: slice 6 is {{#f1-34-explain}}, slice 7 is {{#f1-35-ingest-planner}}, and the leftovers of slices 2 to 5 are {{#f1-36-planner-v2-leftovers}}.
6. *`explain`* (left): the text form to the approved preview (`design/preview/explain.md`, approved by the owner on 2026-12-05 with the recommended alternatives; `design/DECISIONS.md`, the row of that date on the text of `explain`): stages, holders with `least` and `most`, derived representations, the `plan` line with the regime and its reason, read mode and reason, counted passes, the refusal's two lines (the smallest budget and the budget for the default threads), the plan decided after counting and its refusal; then Leiden's holders, and the snapshot test.

Left to this slice by slices 2, 3 and 5 (sentences of {{#f1-07-planner-v2}} 2b, 3b and 5b, verbatim; the paragraphs are in {{#f1-36-planner-v2-leftovers}}):
- No Python test runs the streamed path end to end (`Shared::stream`, the claim of a streamed plan in `budget_of`, the facts `meta.run.read_mode` and `meta.run.bytes_read`): a Python call cannot reach M < S on a test machine, since the in-memory holders are never larger than a stream's and no test can set the machine's figures; slice 6 (`Force` in Python) or a test-only machine figure closes it.
- When the default is 0 because less than the reserve is free, the command line's build plan says why on its `budget` line; the engine's (`explain`, the Python plan block) does not yet: slice 6.
- The `fits` line of a plan admitted to its checkpoint (`peak between … and … of … budget: decided after counting`) is provisional until slice 6's text form.

**Design** (steps 6 and 7 of {{#f1-07-planner-v2}}, verbatim).
6. **Expert overrides** (`Force`: regime, read mode, threads, raw tier): off by default, always shown by `explain`.
7. **`explain`** before a run: the stages and their holders with `least` and `most`, derived representations to build, regime, read mode and its reason, counted passes. After a run, the measured rates of {{#f1-06-measured-rates}} when they exist. No seconds. A refusal offers two budgets: the smallest (the plan at one thread) and the budget for the default thread count, because the smallest gives the slowest run.

**Acceptance criteria** (met in #673 and #674; the cases the preview has no form for are {{#f1-37-explain-preview-gaps}})
- [x] `explain` lists each stage of a call and its holders with `least`, `most` and `elastic`, for Leiden too ({{#f3-01-leiden-registry}}).
- [x] A refusal offers two budgets: the smallest (one thread) and the budget for the default thread count, in text and JSON, to the approved preview (slice 6).
- [x] `explain` before a run shows stages, holders with `least` and `most`, derived representations, regime, read mode with its reason, counted passes; no seconds (a snapshot test of text and JSON forms, to the preview the owner approved)

**Design reference.** `docs/ux-contract.md` § 3.2–3.6 (fields, text form, refusal, machine-readable form), P-11 (the default budget) and P-22 (the checkpoint refusal), `docs/api-sketch.md` § 3.9 (`Plan`) and Story 8 (an operation that does not fit), `design/preview/cli.md`. The plan gains holders, read mode and its reason, as the `design/DECISIONS.md` row of 2026-11-30 records; the PR updates the ux-contract and api-sketch sections to match. The text of stages, holders and the two-line refusal needs a preview first (slice 6).

**Depends on** {{#f1-01-engine-registry}}, {{#f1-04-source-seal}}
