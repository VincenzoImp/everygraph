---
title: A preview for what the text of explain does not yet show
milestone: F2 · Engine on every machine
labels: type:decision, area:engine, P1, risk:low, size:S
---
**Goal.** Every case the text of `explain` meets has an approved form.

**Moved to F2 on 2026-12-08** (`87465c446a1a:plan/f1-close-plan.md` § D): every open box is {{#f2-49-refusal-words}}'s; this issue holds none.

**Context.** {{#f1-34-explain}} (PRs #673, #674) built the approved preview and stopped where the preview has no form (the list in PR #673's body):
- a budget from `EVERYGRAPH_MEMORY` or `eg.open(memory=)` has no label on the `fits` line;
- a plan without a bound (strong components) prints no `stages` block;
- the checkpoint sentence "The forward lists of N nodes hold E entries" needs counts in words, but a kernel reports only bytes at its checkpoint (the checkpoints of {{#m3-32-kernel-memory-bounds}});
- `explain` does not say why a default budget is 0;
- forced choices are not shown, and Python's `Force` is not built (the Python test of the streamed path waits for it);
- the line of the result hints (the largest component share and the level hint, with the result they came from; ux-contract § 3.4) is not in the text form; the plan document has them ({{#f2-16-result-hints}}, PR #561);
- lines past 80 columns (`docs/ux-contract.md` § 2.4): the headline lists every parameter (94 columns for PageRank), some step rows and `plan` reasons, the `threads` line with several phases, long Python ways forward.

**Design.** One preview page section under `design/preview/explain.md` with the alternatives, shown to the owner (CLAUDE.md § 8), then the text.

**Acceptance criteria**
- [x] The preview section, seen by the owner, and its row in `design/DECISIONS.md` (PR #728, approved 2026-12-06)
- [x] Each case above prints its approved form, with a snapshot test (PR #777: E8, E9, E12, E14–E17, E19–E21 built; E10 needs the kernels, a box below)
- [x] No line of `explain` passes 80 columns in the golden transcripts, or the contract says which may (PR #777)
- [x] The `plan` line's reason of a build says its cause: "build on disk — the graph is 0.3× the memory budget" is printed when the items go to disk because the other holders take the budget (review of PR #712) (PR #777, E17, with the figure the items may hold)
- [x] The headline of `explain` shows the source as typed, not the node's number in the graph (`everygraph explain bfs ny.eg 1` prints `source 0`; found preparing PR #728) (PR #777)
- The forms PR #743 left: moved to {{#f2-49-refusal-words}} (2026-12-08)
- The reason of a call in the checkpoint band: moved to {{#f2-49-refusal-words}} (2026-12-08)
- Previews with four digits: moved to {{#f2-49-refusal-words}} (2026-12-08)
- [x] E10 (counts at a checkpoint, in words) built: the kernels report the counts the checkpoint counted (PR #777 left it: it needs `everygraph-kernels`) (PR #785)
- Ways forward with `EVERYGRAPH_MEMORY` and two drives: moved to {{#f2-49-refusal-words}} (2026-12-08)
- The rounding of a way forward: moved to {{#f2-49-refusal-words}} (2026-12-08)

**Depends on** {{#f1-34-explain}}, {{#f1-25-cli-python-shared-pieces}}
