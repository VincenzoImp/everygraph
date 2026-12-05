---
title: The CLI derived from the registry and run through the planner: directed files, weights, threads
milestone: F1 · Foundations
labels: type:feature, area:cli, P0, risk:low, size:L
---
**Goal.** The CLI's `run` subcommands, options, `--help`, shell completions and a JSON usage description are derived from the registry. `everygraph run` plans every operation through the engine, as Python does, and runs what the registry offers. The refusals with false reasons go.

**Context**
- The CLI bypasses the planner: `compute` in `crates/everygraph-cli/src/run.rs` always runs `Compressed::mapped` with default settings, and the CLI keeps its own list of names (`run::NAMES`) and help text (r11 synthesis § 3.1 fact 5; REPORT § 3.3 "Plans first … says exactly why" fails).
- D-14 (the default thread count) is fixed in {{#f1-10-defects}}.
- D-16: the CLI refuses `run pagerank`/`kcore` on every directed file and `bfs --direction in|both`, saying the file lacks the in-adjacency (`cli/src/run.rs`), although ingest writes it by default (`ingest/src/build/transpose.rs`). #274 (directed files in the CLI) is merged here.
- D-17: the CLI refuses PageRank and degrees on every graph with a weight column and has no `--no-weight` (`cli/src/run.rs`); `docs/api-sketch.md` § 2.4 defines `--weight NAME` / `--no-weight`, default weighted.
- `design/DECISIONS.md` rows of 2026-11-26 ("`everygraph run` before the planner", "`smallest_budget_bytes: null` before the planner") describe the state this issue ends; the coordinator's row of 2026-11-30 names this issue as the one that brings the CLI to the planner.
- GDAL derives command-line parsing, help and `--json-usage` from arguments declared once (r11 § 3.2).
- From {{#f1-07-planner-v2}}, with its two criteria at the end of the list: the command-line half of the first criterion needs `everygraph run` to plan ({{#f1-08-cli-planner}}): today it opens the graph and runs without a plan, so its refusals come during the run. Through the engine (Python), every registry call runs at the smallest budget its refusal names (slice 1's evidence).
- The CLI part of #247 that needs the planner is here. `map`, `open` and `doctor` stay in {{#m8-12-cli-rest}}; the query commands are exposed by {{#f2-07-expose-kernels}}; the out-of-core query path comes with {{#m7-02-shortest-paths}} in 0.2; `--events` is {{#v02-01-cli-events}}'s.

**Design.** The CLI is a thin front end over the engine: parse (subcommands, options, help, completions and a JSON usage description derived from the registry listing of {{#f1-01-engine-registry}}), plan ({{#f1-07-planner-v2}}), show the plan or refusal (`docs/ux-contract.md` § 3), run, print the result ({{#f1-02-result-model}}). No per-operation code in the CLI. Threads default to physical cores. Weights follow `docs/api-sketch.md` § 2.4.

The result type is {{#f1-02-result-model}}'s `Table`: the CLI's table, JSON rows and `--out` read it, the summary and `meta` are its facts, and `meta.run` its run facts. Today the table prints the domain `nodes` only and `--out` refuses a `bool` column (the table writer has no `bool` type); the derived CLI prints every domain and type, and takes the run facts the planner fills (`f1-07-planner-v2`) after a planned run.

**Acceptance criteria**
- [ ] `everygraph ingest --json` reports its actual figures as the schema requires (`peak_memory_bytes` and the run facts, `untracked_peak_bytes` included); today it reports none, so the counted allocator's figure reaches ingest only through Python (found with PR #594).
- [ ] `everygraph run` plans every call through the engine's planner, and a plan it admits is never refused during its run: today `run components` on usa-road-d-ny at `--memory 4MB` fails while opening the graph, while the engine's plan names 26,102,501 bytes and runs there (moved from {{#f1-07-planner-v2}}, PR #578); a test runs every registry call through the CLI at the smallest budget its plan names.
- [ ] `everygraph ingest --threads N` uses at most N threads, as its help says: when the budget cannot hold one block in flight per thread, the plan chooses fewer threads instead of refusing and suggesting `--threads 1` (found in PR #576).
- [ ] The `degrees` entry declares `weight` (with D-17) and a row selection by nodes, so Python's `degrees` override in `_graph.py` and the `rows=` argument of `Graph.run` go (left by PR #568).
- [ ] `everygraph run communities GRAPH` runs Leiden from its registry entry ({{#f3-01-leiden-registry}}, PR #562), with the entry's parameters and facts, and no code for it in `crates/everygraph-cli`.
- [ ] `rg 'Compressed::mapped|Operation::' crates/everygraph-cli/src` finds nothing; the CLI has no code per operation
- [ ] A toy operation registered in a test appears in `everygraph run --help`, the completions and the JSON usage with no CLI code (a test)
- [ ] `everygraph --json-usage` (or the name `docs/api-sketch.md` § 5 fixes) prints every operation with its parameters; `docs/tools/check_api_sketch.py` checks `docs/api-sketch.md` § 6 against it
- [ ] For each operation, CLI and Python give the same result bits and the same plan on the same file and budget (a test over the registry)
- [ ] D-16: `run pagerank`, `run kcore` and `run bfs --direction in` and `both` work on a directed file with in-lists (CLI tests)
- [ ] D-17: on a graph with a weight column, `run pagerank` uses it, `--no-weight` ignores it, and `run degrees` reports the `weighted` column (CLI tests)
- [ ] `--dry-run` and `explain` print the plan of {{#f1-34-explain}}
- [ ] A plan admitted by the command line is never refused during its run: today `everygraph run components` on usa-road-d-ny at `--memory 4MB` is accepted and then refused mid-run (found in the review of PR #551); a test runs every registry call at the smallest budget its plan names, through the CLI.
- [ ] Admission lives in the engine: `Plan::admit(root) -> Grant` is the only claim arithmetic; Python, the bench and the command line call it (`rg budget_of` finds no copy).

**Design reference.** `docs/api-sketch.md` § 2.4, § 5.1–5.4; `docs/ux-contract.md` § 2 (generated help), § 3 and § 6; `design/preview/cli.md`; `design/preview/choices.md` (threads). Names and option spellings stay as approved. The JSON usage command is a new user-visible element, recorded in `design/DECISIONS.md`.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-34-explain}}, {{#f1-18-registry-shape}}
