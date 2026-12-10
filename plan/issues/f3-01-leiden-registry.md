---
title: Leiden in the operation registry, with counted work, in the CLI
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P0, risk:medium, size:M
---
**Goal.** A user runs community detection like any other operation: `everygraph run communities GRAPH` and `g.communities()`. The registry entry declares the counted work, so the planner checks feasibility and names the smallest budget before the run.

**Context.**
- Leiden is built (`crates/everygraph-community`, PR #232, #294). {{#f1-01-engine-registry}} ported its run path as the registry's design test (REPORT § 7): the entry `communities` (`crates/everygraph-community/src/entry.rs`) runs deterministic Leiden through the engine, on the projection of a directed graph, with `resolution` and `iterations` only and the membership as its one column. PR #562 completed the entry: all parameters, the result schema and the counted work as upper holders from counts (the quotient of every level included), and it lifted the memory-bound exemption. What is left is listed below.
- Leiden's memory today is a hand estimate in no planner (`crates/everygraph-community/src/leiden.rs`); its peak grows with the thread count ({{#m4-19-leiden-thread-budget}}).

**Design.** As Neo4j GDS does for every algorithm (`.estimate`, refuse if it does not fit; REPORT § 6.3 "Why"), the entry states its memory as formulas over the graph statistics (the `.stats` sections, {{#f1-05-graph-stats}}), never as machine constants.
- Parameters, with defaults and the ones that enter the result key, as `docs/api-sketch.md` § 2.4 and § 3.2 name them: `deterministic` (`True` by default; `--deterministic` / `--fast` on the command line; `False` is labelled `fast` wherever the result is printed or stored), `iterations`, `resolution`, `objective` (modularity, CPM, directed modularity), `weight` column, `seed`, `use_direction`, `levels` (all, or one). There is no `mode` parameter: the sketch's `deterministic` wins (2026-12-06).
- Result schema ({{#f1-02-result-model}}): membership per level over the node domain; the community table per level (size, internal weight, volume, cut); modularity per level; `weight_scale`; the hierarchy artifact as stored today (`docs/spec/eg-communities.md`).
- Counted work, per holder: level-0 state bytes per node (labels, volumes, the per-worker tables, which {{#m4-19-leiden-thread-budget}} makes independent of threads); the level-1 quotient as a bound (at most the level-0 entries; the planner learns the real size at the level boundary, {{#m4-04-ooc-leiden}}); sweeps as a maximum, with the real count reported by the executor (REPORT § 6.3 "Open").
- Capability sheet: deterministic (`deterministic=True`), exact objective arithmetic (i64 fixed point, ADR text of {{#m4-02-weights-resolution}}), regimes in memory and streamed, stability tier `experimental` until {{#f3-99-close}}.
- The CLI command and its help, completions and JSON usage are derived from the entry; no per-operation code in `cli` or `py`.

**Decisions.** None new: ADR 0032 (the entry and its counted work) and ADR 0031 (holders as `{least, most, elastic}`) decide the design. The tight plan changes the entry's declared holders (the quotient graphs as elastic holders whose `most` follows the level's counts, the community tables bounded by {{#m4-19-leiden-thread-budget}}), never the planner; a bound that needs a count the planner's view lacks adds that count to the view (the last box). What a user sees of `communities` is decided (`design/DECISIONS.md`, "The parameters and facts of `communities`", 2026-12-01).

**Lane.** Community, block 2 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with {{#m4-19-leiden-thread-budget}}: `everygraph-community`. The box on the planner's view needs the `planner` lock: a box for F2's Planner memory lane ({{#f2-71-planner-memory-findings}}) if this lane cannot take it by path. The stability boxes are measurements: the long-run queue.

**Acceptance criteria**
- Leiden's fast mode outside its plan: moved to {{#m3-32-kernel-memory-bounds}} (2026-12-08: a no-OOM finding on an operation F2 already ships)
- [x] `everygraph run communities` and `g.communities()` exist with no Leiden-specific code outside the community crate and its registry entry (`rg` over `crates/everygraph-cli` and `crates/everygraph-py`). — `crates/everygraph-py/tests/test_operations.py::test_communities_runs_leiden_from_its_entry`; the command line derives `run communities` from the entry (`crates/everygraph-cli/src/operations.rs`, `--deterministic` / `--fast`); no Leiden code in `crates/everygraph-cli/src` or `crates/everygraph-py` outside tests (2026-12-08)
- [x] The monotone-estimate test (r7 E4a, kept in the planner tests) covers Leiden: the estimate never rises when the budget rises; a view never needs more than its parent. — `crates/everygraph-engine/tests/planner/registry.rs::the_estimate_is_monotone_in_the_budget` runs every entry of `everygraph_engine::operations()`, `communities` included; a view against its parent is {{#f2-18-matrix-extensions}}'s for every operation (no planner path plans a view yet)
- The smallest budget named, then run: {{#m3-10-no-oom-ci}}'s box for every registry operation covers `communities` (merged 2026-12-08)
- [ ] The reserved peak of a run is at or below the entry's estimate on every oracle graph and on lj and orkut (test, peaks are load-independent counts).
- [ ] The determinism grid ({{#m3-11-determinism-ci}}) picks up the entry: one hash at 1, 4 and 16 threads on every source.
- [ ] `explain` for Leiden lists holders and bytes, the regime and the bounded sweeps; no seconds.
- [ ] Stability of the map like for like (PR #687, FINDINGS § M1-05): with the same drop set, the lab Leiden of #225 against production Leiden, at T and at T+1; level T measured less stable than in #225 (lj 0.575 against 0.754, orkut 0.696 against 0.831, exploratory) and the levels below T less stable than T: each gap has its cause, or a fix
- [ ] Leiden's plan is tight on the largest graphs: on Friendster the planner names 105 GB on 1 thread and 158 GB on 16 threads, against a measured reserved peak of 25.7 GB on 1 thread and 27.6 GB on 4 threads (`map_bench`, 2026-12-06, comment on #182). Each holder's `most` (quotient graphs 88.3 GB, community tables 16 × 3.5 GB, level state) within a small factor of what the run reserves, or the reason it cannot be
- [ ] The printed and stored result follows `docs/api-sketch.md` § 3.5 and story 1: the summary facts (the number of communities, modularity (printed since {{#f2-53-dogfood-friction}}), disconnected communities, the size of each level, the largest, the median and the singletons, the weight used, the `note` on ignored direction) in the text form and in `meta`; `everygraph run communities` prints the rows of `c.table()` (one row per community), not one row per node; `--deterministic` / `--fast` and the `fast` label (2026-12-06)
- [ ] `use_direction=True` on a directed graph (`docs/api-sketch.md` § 3.2): the projection carries the weights of both arcs of a pair, and the parameter reaches the entry; `Unsupported` on an undirected graph (§ 2.13) (2026-12-06)
- [ ] Stability of the map beyond lj and orkut: the like-for-like stability measurement of the box above on a web graph, a road graph and a weighted graph of the matrix, at T and T+1; each gap has its cause (2026-12-06)
- [ ] Leiden's per-thread community tables do not make the memory grow with the threads beyond what the speed needs: on Friendster 4 threads reserve 27.6 GB and 16 threads pass 44 GiB (killed at `MemoryMax=44G`, 2026-12-06); the plan picks the threads that fit, and the tables are shared or bounded
- [ ] The planner's view carries the lists and entries above a degree (`DegreeProfile::at_least`) that Leiden's bounds read (from {{#f1-36-planner-v2-leftovers}})

**Depends on** {{#f1-01-engine-registry}}, {{#f1-02-result-model}}, {{#f1-05-graph-stats}}

**Design reference.** `docs/api-sketch.md` (the method is `g.communities()`, not `g.leiden()`; repeatable results are the default and the fast mode is labelled, `design/DECISIONS.md` 2026-11-25); the plan card and progress events of `docs/ux-contract.md`; `design/preview/style/terminal.html` for the command's output.

**Where the rest went** (PR of this issue)
- `everygraph run communities` and `g.communities()` come from the entry since the command line and Python are derived from the registry ({{#f1-08-cli-planner}}, {{#f1-14-python-from-registry}}).
- The membership of every level, and the per-level community tables and modularities, need a result of more than one table (ADR 0033 has one): {{#m6-10-communities-python}} reads them from the stored hierarchy.
- The `levels` parameter ("all, or one") is not built: no approved interface has it (`docs/api-sketch.md` § 3.5 gives `communities()` no such parameter), and a run that stops at level 0 is the lab knob `Options::max_levels`, deleted by {{#f0-08-leiden-variants}} (last in commit fb787fbd).
- `use_direction`, and counted edges on a directed graph, need the projection to carry the weights of both arcs of a pair: not built yet.
- The bound is loose where today's code is (exploratory, lj and orkut, 16 threads: reserved 0.10 to 0.16 of planned): a table per worker sized for a row of every node ({{#m4-19-leiden-thread-budget}}), and two quotient graphs of the level-0 entries each, whose real size the planner learns at the level boundary ({{#m4-04-ooc-leiden}}).
