---
title: Command line: map, open, doctor, stopping, completions; g.map().show() in Python
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:cli, P0, risk:low, size:M, later
---
**Goal.** The command line of 0.1 is complete: `everygraph map` and `everygraph open` give a map in the browser, `doctor` says what the machine offers, a stop is always clean, and the binary installs with completions. From Python, `g.map().show()` does the same as `map` and `open`.

**Context**
- {{#m8-01-cli}} (closed) built `ingest`, `verify`, `run`, `info`, `export` and `compact`, with `clap`, the result store and the three forms of a result (PR #231).
- The review split this issue (audit `issues.md` #247; plan-diff § 1, M8):
  - `run` through the planner and the registry, directed files, the default threads (D-14, D-16, D-17): {{#f1-08-cli-planner}};
  - piped TSV that escapes tabs and newlines (r12 T6): {{#f1-10-defects}};
  - point queries and k-hop from the registry: {{#f2-07-expose-kernels}}; `query path` comes with {{#m7-02-shortest-paths}}; `--events` JSON Lines: {{#v02-01-cli-events}}.
- What is left here needs the map ({{#m4-07-map-hierarchy}}, {{#m5-03-tile-builder}}, {{#m5-05-viewer-core}}, {{#m5-09-static-export}}).
- There is no machine probe any more (REPORT § 6.7): the planner measures rates during the run. `doctor` shows what the process may use and what the platform supports; it never guesses a storage kind (the runner probe saw one runner label reported as NVMe in one run and HDD in the next).
- Piped output is unbounded and floods agents' contexts; DuckDB added a capped "agent mode" (r12 T7). A bar that stalls near the end feels slowest: final phases keep reporting (r12 T20).

**Design**
- Production practice: ripgrep and clap generate completions and man pages from one definition; DuckDB's CLI caps piped output loudly; GDAL derives its CLI from its algorithm registry.
- `everygraph map GRAPH [VIEW] [--out FILE --reveal full|summary]`: commits its `communities`, `hierarchy` and `layout` phases as stored results as each finishes, so a stopped `map` keeps them and a later run shows them as `kept` (`docs/ux-contract.md` § 5.1, C-2); `--out` without `--reveal` is a usage error with the two ways forward (§ 5.2); the result block and its two hints (§ 4.4).
- `everygraph open GRAPH`: serves the map on `127.0.0.1` only, until `Ctrl-C`, with the notice of § 6.3.
- Python: `g.map(...)` runs the same phases through the registry and returns a `Map`; `Map.show()` serves it as `open` does and opens the default browser. (The notebook widget is 0.2: {{#m5-10-jupyter-widget}}.)
- `everygraph doctor`: cores and threads the process may use, memory and the cgroup limit, the default budget the planner would take, the scratch directory and its free space, which read modes the platform supports (direct I/O or not). Unknown values are written as unknown, never as 0 (runner probe). Its schema `urn:everygraph:schema:doctor:1`.
- Stopping: SIGINT and SIGTERM during a long command print the stop block (§ 5.4) and, with `--json`, the stop document, and exit with 130 or 143; the work between two checks stays within C-4.
- `--temp-dir` on `run`, `map` and `export`.
- Progress: the piped form (no redraws, one line per finished phase) also under `TERM=dumb` and `--progress=plain`; plain mode uses ASCII symbols (r10 A4); the final phase keeps reporting progress (T20).
- Agents: `--json` is documented as the interface for programs and agents; a piped table longer than its limit ends with "shown X of Y; use --limit or --json" (r12 T7, r10 L3).
- Completions (bash, zsh, fish, PowerShell) and a man page generated from the `clap` definitions, which the registry fills.
- One static binary per platform, also installed by the wheel ({{#m6-02-wheels}}).

**Acceptance criteria**
- [ ] `everygraph ingest edges.csv && everygraph map edges.eg && everygraph open edges.eg` gives a browsable map of a 1 M-edge file; a headless-browser test loads it from the served address and finds the viewer.
- [ ] A test checks that `open` and `Map.show()` listen on 127.0.0.1 only.
- [ ] The interruption and `kill -9` tests of `map` (ux-contract § 8, "Interruption tests", "Hard stops"); the C-4 test.
- [ ] Every command's `--json` document validates against its closed schema, the stop document included, with exit statuses 130 and 143.
- [ ] The golden transcripts of `tests/golden/` cover `map`, `open` and `doctor` and pass `docs/tools/check_transcripts.py`.
- [ ] `doctor` on Linux, macOS and Windows runners prints no 0 for an unknown value (test).
- [ ] Completions and the man page are generated in the build and list every registry operation (test).
- [ ] A toy operation registered in a test appears in the completions with no CLI code (a test). No approved design says how completions are asked for (a command, an option, a file installed): a preview or a row of `design/DECISIONS.md` comes first (moved from {{#f1-08-cli-planner}}, 2026-12-06).
- [ ] The time and peak of the 1 M-edge `ingest && map` are recorded in the PR (exploratory).

**Depends on** {{#f1-08-cli-planner}}, {{#m4-07-map-hierarchy}}, {{#m5-03-tile-builder}}, {{#m5-05-viewer-core}}, {{#m5-09-static-export}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** `design/preview/cli.md` and `design/preview/style/terminal.html`; the rows "Reading the command line, with `clap`" and "Short options" of `design/DECISIONS.md`; `docs/ux-contract.md`.
