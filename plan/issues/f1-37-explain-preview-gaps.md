---
title: A preview for what the text of explain does not yet show
milestone: F2 · Engine on every machine
labels: type:decision, area:engine, P1, risk:low, size:S
---
**Goal.** Every case the text of `explain` meets has an approved form.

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
- [ ] The forms PR #743 left: the usage error for a bad `EVERYGRAPH_MEMORY` (a contract row); the P-16 ways forward when the budget came from the variable (today `--memory`, which still works); the `fits` line of `explain` with the origin `(EVERYGRAPH_MEMORY)` (E8 of § 10, an engine change in `planner/document.rs`); the stale note of preview § 10.1 about `(eg.config)`
- [ ] The reason of a call in the checkpoint band says only what explains the regime: the regime is chosen on what is held until the checkpoint, or no reason is printed until it is counted (`planner/document.rs` `because()`, `planner/mod.rs` `ledger(&stages) <= budget`); due with the first registry entry that has a checkpoint (review of PR #777)
- [ ] The approved previews that draw an estimated count with four digits (`~212.4 M` in `design/preview/cli.md`, `api.md` and the style pages) are redrawn with three, as the contract and the code now say (PR #777)
- [x] E10 (counts at a checkpoint, in words) built: the kernels report the counts the checkpoint counted (PR #777 left it: it needs `everygraph-kernels`) (PR #785)
- [ ] A preview, then the form, of the ways forward that change `EVERYGRAPH_MEMORY`, and of the free space of two drives (PR #777)
- [ ] A way forward rounds its budget up to a near figure, not to the next 100 MB step (100.7 MB is offered as `--memory 200MB` today, `document.rs::step`): the rule of `typed` sizes checked against the contract (check of PR #788)

**Depends on** {{#f1-34-explain}}, {{#f1-25-cli-python-shared-pieces}}
