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
- [x] `everygraph run` plans every call through the engine's planner, and a plan it admits is never refused during its run: before, `run components` on usa-road-d-ny at `--memory 4MB` was accepted and then failed while opening the graph, while the engine's plan names 26,102,501 bytes and runs there (moved from {{#f1-07-planner-v2}}, PR #578; review of PR #551); a test runs every registry call through the CLI at the smallest budget its plan names (PR #654: `cli/tests/commands.rs`, `every_call_runs_at_the_smallest_budget_its_plan_names`).
- [ ] `everygraph ingest --threads N` uses at most N threads, as its help says: when the budget cannot hold one block in flight per thread, the plan chooses fewer threads instead of refusing and suggesting `--threads 1` (found in PR #576).
- [ ] The `degrees` entry declares `weight` (with D-17) and a row selection by nodes, so Python's `degrees` override in `_graph.py` and the `rows=` argument of `Graph.run` go (left by PR #568).
- [x] `everygraph run communities GRAPH` runs Leiden from its registry entry ({{#f3-01-leiden-registry}}, PR #562), with the entry's parameters and facts, and no code for it in `crates/everygraph-cli` (PR #654: no Leiden code in `cli/src`).
- [x] `rg 'Compressed::mapped|Operation::' crates/everygraph-cli/src` finds nothing; the CLI has no code per operation (PR #654)
- [x] A toy operation registered in a test appears in `everygraph run --help` and the JSON usage with no CLI code (PR #654: `operations::tests::a_new_entry_is_a_new_subcommand`). The completions moved to {{#m8-12-cli-rest}} (2026-12-06)
- [ ] `everygraph --json-usage` (or the name `docs/api-sketch.md` § 5 fixes) prints every operation with its parameters; `docs/tools/check_api_sketch.py` checks `docs/api-sketch.md` § 6 against it
- [ ] For each operation, CLI and Python give the same result bits and the same plan on the same file and budget (a test over the registry)
- [x] D-16: `run pagerank`, `run kcore` and `run bfs --direction in` and `both` work on a directed file with in-lists (CLI tests; PR #654: `a_directed_file_runs_what_reads_its_in_lists`)
- [ ] D-17: on a graph with a weight column, `run pagerank` uses it, `--no-weight` ignores it, and `run degrees` reports the `weighted` column (CLI tests)
- [ ] A weight column with negative, NaN or infinite values where an operation needs weights is refused before any work with `InvalidInput`, exit status 3, and the text of `docs/ux-contract.md` § 6.1: `Cannot use COLUMN as a weight: it has negative values.` (or `NaN values`, `infinite values`), decided from the column statistics (moved from {{#m3-04-pagerank}}, closed without it; 2026-12-06)
- [ ] An input whose `NAME.eg` is up to date is opened, not refused or rebuilt: `everygraph ingest` prints the notice of `docs/ux-contract.md` § 6.3 (`transfers.eg is up to date with transfers.parquet: opened, not rebuilt.`) and exits 0, as Python's `eg.read` does (`docs/api-sketch.md` § 2.7); `--overwrite` rebuilds
- [x] `--dry-run` and `explain` print the plan of {{#f1-34-explain}} (PR #654; the golden transcripts of PRs #673 and #674)
- [x] Admission lives in the engine: `Plan::admit(root) -> Grant` is the only claim arithmetic; Python, the bench and the command line call it (`rg budget_of` finds no copy; PR #654). The point queries' own claim arithmetic (`everygraph-query/src/graph.rs`, `admit`) is a box of {{#f2-07-expose-kernels}}.

**Design reference.** `docs/api-sketch.md` § 2.4, § 5.1–5.4; `docs/ux-contract.md` § 2 (generated help), § 3 and § 6; `design/preview/cli.md`; `design/preview/choices.md` (threads). Names and option spellings stay as approved. The JSON usage command is a new user-visible element, recorded in `design/DECISIONS.md`.

**Slices** (`Part of #425`).
1. *Slice 1*: every operation of the registry runs from the CLI through plan and admit, by the path Python takes (`crates/everygraph-host`, one copy for both); the subcommands of `run` and `explain`, their options, the help and `everygraph --json-usage` are derived from the registry (`crates/everygraph-cli/src/operations.rs`); `--dry-run` and `explain` print the plan; D-16; the `weight` of § 2.4 as Python takes it; the hand-written list and `Compressed::mapped` are gone (`design/DECISIONS.md`, rows of 2026-12-05).

*Left after slice 1:*
- Criterion 1, `ingest --json` with its run facts, and criterion 3, `ingest --threads N`: the ingest plan of the CLI moves to the engine with {{#f1-35-ingest-planner}}.
- Criterion 4, `degrees` with `weight` and a row selection: a change of the entry and of Python's `degrees`.
- Criterion 7, the completions: moved to {{#m8-12-cli-rest}}. No approved design says how they are asked for (a command, an option, a file installed); a preview or a row of `design/DECISIONS.md` comes first.
- Criterion 8, `docs/tools/check_api_sketch.py` against `--json-usage`: the docs check would need the built command.
- Criterion 9, the same bits and plan from the CLI and Python on each operation. The CLI's plan counts what the command holds beside the graph for the whole call (the dictionary's resident part, the rows it prints after the run), which a Python call does not count: the test compares the plans net of these, or Python counts its dictionary too.
- Criterion 11, D-17: `pagerank` reading the weight column and `degrees`' `weighted` column need the operations to read weight columns; until then a weight column, declared or named, is `Unsupported` with the way forward `--no-weight`, as in Python.
- `--personalize FILE` (a set of nodes from a file, `docs/api-sketch.md` § 5.2) is not on the command line: a box of {{#f2-07-expose-kernels}} (2026-12-06).
- `run communities --use-direction` (approved in `docs/api-sketch.md` § 5.2) is not on the command line: the `communities` entry does not declare it, and the CLI spells only what an entry declares (`design/DECISIONS.md`, row of 2026-12-01).
- The 8 GB fallback where the system reports no memory figure (`machine::UNKNOWN_FREE_BUDGET`) still applies to `info`, `export` and `verify`, beside `ingest`: they plan through the engine once each has a plan. `export` is Python's `g.save`, "planned" in `docs/api-sketch.md` § 2.4.
- The Design's "the derived CLI prints every domain and type": the table, `printing_bytes` and `rows_total` assume one row per node, and `--out` still refuses a `bool` column (the table writer has no `bool` type).
- The rows the command prints are counted in the plan as held for the whole call, though they are allocated after the run has freed its working memory: the right figure is what the graph holds plus the larger of the run's peak and its result with the rows. The planner has no stage after the run; it gets one, and the host counts the rows there. Until then the smallest budget is higher than it needs to be by up to the rows' bytes (8 B per node with `--top`, plus a batch), never lower.
- On a terminal, `--top N` holds the text of all `N` rows to align them, outside the ledger; the plan counts one batch. A terminal shows few rows, so this is small unless `N` is large; the aligned form gets a bound on `N` or counts it.
- The plan block before a long run (P-3): {{#f2-44-progress-and-stop-checks}} (2026-12-06; {{#f1-34-explain}} closed without it). `explain`'s text without parentheses came with the text form of {{#f1-34-explain}}.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-34-explain}}, {{#f1-18-registry-shape}}, {{#f1-35-ingest-planner}}
