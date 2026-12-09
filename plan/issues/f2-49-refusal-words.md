---
title: Refusals and ways forward say the contract's figures, in the approved words
milestone: F2 · Engine on every machine
labels: type:feature, area:cli, P0, risk:low, size:M, correctness
---
**Goal.** Every refusal, way forward and plan line of the command line and Python prints the figures and the words that `docs/ux-contract.md` and the approved previews give. The first two boxes come first: a figure a refusal prints that the contract does not is a correctness finding of the F1 close.

**Context**
- Gathered on 2026-12-08 from the F1 issues that the close moved to F2 (`87465c446a1a:plan/f1-close-plan.md` § D): the text boxes of {{#f1-36-planner-v2-leftovers}} and {{#f1-37-explain-preview-gaps}}, the free space of two drives of {{#f1-25-cli-python-shared-pieces}}, and the message figures of {{#f2-44-progress-and-stop-checks}} (PR #828 and its review), which keeps progress and stops.
- One renderer and one message catalogue serve both surfaces (`everygraph-host`, PR #730); the engine's documents are `crates/everygraph-engine/src/planner/document.rs`.
- A visible change follows an approved preview under `design/preview/`, recorded in `design/DECISIONS.md` (CLAUDE.md § 8): a box that says "preview" waits for the owner's eyes, and the other boxes go on.

**Acceptance criteria**
- [ ] A refusal names the machine's memory as the contract does ("61 GB", `rough_size`, as P-16 already prints with `message/memory.rs`), not "61.0 GB" (`size`): three places of `host/src/message/engine.rs`: `words`, the `above_machine` why and the Python headline (PR #828 and its review)
- [ ] `docs/ux-contract.md` § 3.5's example says "0.5 GB for buffers" where § 2.6 and the code say "500 MB": one form (PR #828)
- [ ] A way forward rounds its budget up to a near figure, not to the next 100 MB step (100.7 MB is offered as `--memory 200MB` today, `document.rs::step`): the rule of `typed` sizes checked against the contract (check of PR #788); the same rule where a refusal while opening names its budget (dogfood of the F1 close: web-Google k-core was offered 100 MB where 36 MB works; friendster components took three tries)
- [ ] A reservation refused in the middle of a run gives the plan's refusal document, not the step error with `when: "checkpoint"`; preview the form first (found in PR #761)
- [ ] A preview, then the words, of a read refused after its plan (P-22 with no named budget; today the words of a refusal before any work) (PR #761)
- [ ] The forms PR #743 left: the usage error for a bad `EVERYGRAPH_MEMORY` (a contract row); the P-16 ways forward when the budget came from the variable (today `--memory …` and `leave out --memory`, PR #761), in the form the preview below approves; the `fits` line of `explain` with the origin `(EVERYGRAPH_MEMORY)` (E8 of § 10, an engine change in `planner/document.rs`); the stale note of preview § 10.1 about `(eg.config)`
- [ ] A preview, then the form, of the ways forward that change `EVERYGRAPH_MEMORY`, and of the free space of both places when scratch and output are on different drives (the contract: free disk where scratch and output go; PRs #730 and #777)
- [ ] The reason of a call in the checkpoint band says only what explains the regime: the regime is chosen on what is held until the checkpoint, or no reason is printed until it is counted (`planner/document.rs` `because()`, `planner/mod.rs` `ledger(&stages) <= budget`); due with the first registry entry that has a checkpoint (review of PR #777)
- [ ] The approved previews that draw an estimated count with four digits (`~212.4 M` in `design/preview/style/notebook.html` and `web.html`; `cli.md` and `api.md` are redrawn) are redrawn with three, as the contract and the code now say (PR #777)
- [ ] `info`, `export` and `verify` take the process's reserve off once at the default budget, not twice (found by PR #772), and the command line's own `UNKNOWN_FREE_BUDGET` (`crates/everygraph-cli/src/machine.rs`) goes: where no figure is reported, these commands follow the engine's default budget (ADR 0031; left by {{#f1-08-cli-planner}})
- [ ] A long call wraps the note of a way forward as the other lines wrap, not one word per line (found by PR #772)
- [ ] `info` says when the dictionary does not fit its budget, instead of showing no identifiers (found by PR #772)

**Depends on** nothing.
