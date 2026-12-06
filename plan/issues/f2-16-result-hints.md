---
title: Hints from stored results: the largest component's share and the level count reach the planner
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:low, size:S
---
**Goal.** Two numbers that the build cannot count reach the planner's view of a graph from results already stored in its file: the share of nodes in the largest component, and the levels of BFS and k-core. When no such result exists they are "unknown", never 0 and never guessed.

**Context**
- This was the second half of {{#f1-05-graph-stats}}, split out so that the statistics written at build do not wait for the result model.
- Why they matter (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 3–4, exploratory): sampled components skip work only on symmetric lists with a giant component (1.036 data parts on sk-2005, 2.00 on a forest with no giant); streamed BFS and k-core read the data part once per level with full scans (BFS 3 to more than 708, k-core 12–195), which sets the safety-net pass bound of {{#f1-07-planner-v2}} and the bytes {{#f2-15-frontier-out-of-core}} expects.
- The owner's rule: a planner input is a count that depends only on the graph and the operation, a rate measured during the run, or the budget (REPORT, "The owner's principles"). A stored result of the same graph identity is such a count.
- Results and their run facts are {{#f1-02-result-model}}'s; the build-time counts are {{#f1-05-graph-stats}}'s.

**Design**
- **Largest component share:** nodes of the largest component ÷ nodes, from a stored `components()` result of the same graph identity.
- **Level hint:** the levels of a stored BFS result and the peeling rounds of a stored k-core result (run facts), the largest seen.
- The planner's graph view gains both as optional values; `explain` shows them with the result they came from.
- Readers: the components form of {{#f2-11-pass-counts}}; the pass bound of {{#f1-07-planner-v2}}; the byte estimate of {{#f2-15-frontier-out-of-core}}.

**Acceptance criteria**
- [x] With no stored components, BFS or k-core result, both values are "unknown" in the planner's view and the plan document (PR #561: `tests/hints.rs::without_kept_results_both_counts_are_unknown`)
- [x] With stored results, the values reach the planner's view and the plan document names their source (PR #561: `tests/hints.rs::kept_results_give_the_counts_and_name_their_source`)
- [x] A result of another graph identity is never used (a test with two files; PR #561: `tests/hints.rs::a_result_of_another_graph_is_never_used`)

**Depends on** {{#f1-02-result-model}}, {{#f1-05-graph-stats}}

**Left after the first slice (PR #561)**, which gives the largest component and the levels of a kept BFS (its `hops` and one; a search cut by `max_hops` gives none) to the planner's view and the plan document:
- [ ] A level count for k-core that the graph and the operation fix: the synchronous peel rounds (each subround peels every node of induced degree at most `k` at once). It is an upper bound on the subrounds of every schedule. The subrounds of the queued peel depend on the schedule and undercount streamed reads 20–40× (roadnet-ca: 5–6 against 112 synchronous rounds; review of #561).
- [ ] BFS levels in practice: `bfs` results are not kept (`Schema::unstored`), so the level hint is unknown until BFS results, or their `hops`, are kept.
- The line of the hints in the text form of `explain` (ux-contract § 3.4), after its preview: a case of {{#f1-37-explain-preview-gaps}}.
