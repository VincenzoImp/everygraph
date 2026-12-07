---
title: Command line: doctor, stopping, completions, piped progress and the binary
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:cli, P0, risk:low, size:M, later
---
**Goal.** The command line of 0.1 is complete: `doctor` says what the machine offers, a stop is always clean, piped output stays usable, and the binary installs with completions. `everygraph map`, `everygraph open`, `g.map()`, `Map.show()` and `m.export` moved to {{#f4-04-map-entry-points}} (2026-12-06), so that F4 runs and dogfoods behind them.

**Context**
- {{#m8-01-cli}} (closed) built `ingest`, `verify`, `run`, `info`, `export` and `compact`, with `clap`, the result store and the three forms of a result (PR #231).
- The review split this issue (audit `issues.md` #247; plan-diff in git `02ef002c`, § 1, M8):
  - `run` through the planner and the registry, directed files, the default threads (D-14, D-16, D-17): {{#f1-08-cli-planner}};
  - piped TSV that escapes tabs and newlines (r12 T6): {{#f1-10-defects}};
  - point queries and k-hop from the registry: {{#f2-07-expose-kernels}}; `query path` comes with {{#m7-02-shortest-paths}}; `--events` JSON Lines: {{#v02-01-cli-events}}.
- The map's entry points and their tests are {{#f4-04-map-entry-points}}'s (2026-12-06).
- There is no machine probe any more (REPORT § 6.7): the planner measures rates during the run. `doctor` shows what the process may use and what the platform supports; it never guesses a storage kind (the runner probe saw one runner label reported as NVMe in one run and HDD in the next).
- Piped output is unbounded and floods agents' contexts; DuckDB added a capped "agent mode" (r12 T7). A bar that stalls near the end feels slowest: final phases keep reporting (r12 T20).

**Design**
- Production practice: ripgrep and clap generate completions and man pages from one definition; DuckDB's CLI caps piped output loudly; GDAL derives its CLI from its algorithm registry.
- `everygraph map`, `everygraph open`, `g.map()` and `Map.show()`: moved to {{#f4-04-map-entry-points}} (2026-12-06).
- `everygraph doctor`: cores and threads the process may use, memory and the cgroup limit, the default budget the planner would take, the scratch directory and its free space, which read modes the platform supports (direct I/O or not). Unknown values are written as unknown, never as 0 (runner probe). Its schema `urn:everygraph:schema:doctor:1`.
- Stopping: SIGINT and SIGTERM during a long command print the stop block (§ 5.4) and, with `--json`, the stop document, and exit with 130 or 143; the work between two checks stays within C-4.
- `--temp-dir` on `run`, `map` and `export`.
- Progress: the piped form (no redraws, one line per finished phase) also under `TERM=dumb` and `--progress=plain`; plain mode uses ASCII symbols (r10 A4); the final phase keeps reporting progress (T20).
- Agents: `--json` is documented as the interface for programs and agents; a piped table longer than its limit ends with "shown X of Y; use --limit or --json" (r12 T7, r10 L3).
- Completions (bash, zsh, fish, PowerShell) and a man page generated from the `clap` definitions, which the registry fills.
- One static binary per platform, also installed by the wheel ({{#m6-02-wheels}}).

**Acceptance criteria**
- The browsable map of a 1 M-edge file, `open` and `Map.show()` on 127.0.0.1 only, and the interruption and `kill -9` tests of `map`: moved to {{#f4-04-map-entry-points}} (2026-12-06).
- [ ] The C-4 test.
- [ ] Every command's `--json` document validates against its closed schema, the stop document included, with exit statuses 130 and 143.
- [ ] The golden transcripts of `tests/golden/` cover `doctor` and pass `docs/tools/check_transcripts.py` (`map` and `open`: {{#f4-04-map-entry-points}}).
- [ ] `doctor` on Linux, macOS and Windows runners prints no 0 for an unknown value (test).
- [ ] Completions and the man page are generated in the build and list every registry operation (test).
- [ ] A toy operation registered in a test appears in the completions with no CLI code (a test). No approved design says how completions are asked for (a command, an option, a file installed): a preview or a row of `design/DECISIONS.md` comes first (moved from {{#f1-08-cli-planner}}, 2026-12-06).
- The time and peak of the 1 M-edge `ingest && map`: moved to {{#f4-04-map-entry-points}} (2026-12-06).
- [ ] `everygraph verify FILE` accepts a `.egmap` as well as a `.eg` (`docs/api-sketch.md` § 5.1): quick and `--deep` run the census of `MapReader::verify`, the report follows the verify schema of § 5.3, and exit status 5 when it is not intact (2026-12-06)
- [ ] `--temp-dir DIR` on `run` and `export` (on `map`: {{#f4-04-map-entry-points}}), as `docs/api-sketch.md` § 5.2 lists it: scratch files go to DIR and the plan shows its free space; a CLI test runs each command with `--temp-dir` and finds its scratch there (from m8-01-cli)

**Depends on** {{#f1-08-cli-planner}}, {{#f2-44-progress-and-stop-checks}}, {{#f4-04-map-entry-points}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** `design/preview/cli.md` and `design/preview/style/terminal.html`; the rows "Reading the command line, with `clap`" and "Short options" of `design/DECISIONS.md`; `docs/ux-contract.md`.
