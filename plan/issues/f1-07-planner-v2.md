---
title: Planner v2: holders per stage, admission with a checkpoint, the obvious choice, the default budget, explain
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:high, size:L
---
**Goal.** The planner admits a run, in the order production systems use: feasibility from the holders each stage declares, admission in three bands (run, refuse before any work, or run to the first checkpoint and decide there with the exact smallest budget), then the obvious choice of regime and read mode. The ledger's enforcement at allocation is the guarantee against OOM; the plan is admission (ADR 0031, amended 2026-12-01). Ingest plans through the same stages and holders, and the engine owns admission for every caller. The default budget is the smaller of a share of the memory the process may use and the memory available at run start, minus a reserve; on Windows it is also at most the commit charge available. `explain` shows holders, bytes, regime, read mode with its reason, and counted passes. It shows no predicted seconds. Adaptation at pass boundaries is {{#f2-14-planner-adaptation}}'s; the frontier regime is {{#f2-15-frontier-out-of-core}}'s.

**Tracking issue.** The open work of planner v2 is split into one issue per open slice (directive of 2026-12-05, `docs/research/process-review-2026-12/directive.md` § 3 E). This issue closes when they close:
- slice 6, `explain` and the refusal's text to the approved preview: {{#f1-34-explain}};
- slice 7, ingest through the same planner: {{#f1-35-ingest-planner}};
- the leftovers of slices 2 to 5 and the checks of the whole planner (with the Context and the Design steps 1 to 5 of this issue): {{#f1-36-planner-v2-leftovers}};
- the command-line half of admission: {{#f1-08-cli-planner}}.

**Done** (each `Part of #424`; the pull requests hold the evidence):
1. *Holders*, PR #578: every plan lists what it holds at its peak; a refusal of a bounded plan names its smallest budget.
1b. *Stages and ranged holders*, PR #587: holders `{least, most|null, elastic}` per stage; the peak is the largest sum over stages.
4. *Graph statistics*, PR #616: the planner reads the degree counts of `.stats` and the in-lists size of a version-2 record.
2. *The obvious choice*, PR #625: in memory, streamed or mapped from M against S; direct only when M < S and nothing is cached.
3. *The default budget and the memory query*, PR #639: `SystemMemory::default_budget` on Linux, macOS and Windows.
5. *Admission in the engine*, PR #647: `Plan::admit`, the three bands and the checkpoint.
The read-mode rule came with PR #575 ({{#f1-04-source-seal}}).

**Acceptance criteria** (each open criterion moved verbatim to the issue named above)
- [x] The planner tests that read `$EVERYGRAPH_DATA/csr/{lj,orkut,twitter-sym}` read the bench export (`$EVERYGRAPH_DATA/export/…`, PR #558) or the `.eg` files, so `csr/` can be deleted. (PR #616; `rg csr crates/everygraph-engine/tests` finds only a variable name)
- [x] Holders belong to stages and are `{least, most|null, elastic}`; `Holder::dominated`, the 0-byte holders, the branches of `Cost::at_peak`, and `Unbounded` and `Spillable(most)` as special cases are gone (slice 1b). (PR #587; `rg 'Unbounded|Spillable|dominated' crates` finds nothing)
- [x] Admission in three bands: with a fake entry at a budget that holds its `high`, that does not hold what it needs until its checkpoint, and that lies between the two, the run starts, is refused before any work, or goes to its checkpoint and continues or is refused there with `when: "checkpoint"`, the exact smallest budget and the graph file unchanged (`docs/ux-contract.md` P-22). (PR #647: `a_call_with_a_checkpoint_is_admitted_in_three_bands_and_refused_without_a_trace`, `crates/everygraph-engine/tests/planner.rs`)
- [x] `ProcMemoryProbe` is renamed `SystemMemoryProbe` (Linux, macOS, Windows), with its callers (PR #639).
- [x] The in-lists a directed file lacks are planned from the graph statistics ({{#f1-05-graph-stats}}): the builder's bound (`crates/everygraph-engine/src/represent.rs`, `in_lists_bound`) takes the longest in-list and the in-data size from them, in place of `min(nodes, entries)` and `record_bound`, which size the in-lists' readers far above what they hold on a large graph; ingest writes those two counts into `.stats` (PR #616: `planner::Graph::in_size` from the version-2 record, `represent::in_lists_bound` falls back to the bound only without it)

**Depends on** {{#f1-01-engine-registry}}, {{#f1-04-source-seal}}, {{#f1-34-explain}}, {{#f1-35-ingest-planner}}, {{#f1-36-planner-v2-leftovers}}, {{#f1-08-cli-planner}}, {{#f1-39-ingest-holds-what-it-plans}}
