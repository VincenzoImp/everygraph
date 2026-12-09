---
title: A map is built and opened from the command line and Python: everygraph map and open, g.map(), the Map and Hierarchy objects
milestone: F4 · The map
labels: type:feature, area:cli, P0, risk:medium, size:M
---
**Goal.** A user builds a map with `everygraph map GRAPH` or `g.map()`, opens it with `everygraph open GRAPH` or `m.show()`, shares it with `--out … --reveal` or `m.export(…, reveal=…)`, and reads its tree through `m.hierarchy`. F4's own issues then run behind these entry points, and F4's close dogfoods through them. Split out of {{#m8-12-cli-rest}} on 2026-12-06; m8-12 keeps `doctor`, stopping, `--temp-dir`, the piped progress, the agents' limits, completions and the binary.

**Context**
- The F4 issues run behind `everygraph map`: the export ({{#m5-09-static-export}}), the summary map ({{#m5-15-summary-export}}), and {{#f4-99-close}}'s dogfood pass through the command line and Python. The commands were in {{#m8-12-cli-rest}}, an F5 issue, so F4 could not finish before F5 began.
- `docs/api-sketch.md` § 3.6 (`Hierarchy`: `depth`, `table()`, `siblings()`, `of()`), § 3.8 (`Map`: `file`, `levels`, `hierarchy`, `export`, `show`; `g.map()`), § 5.1 (`map`, `open`) and story 5. `docs/ux-contract.md` § 4.1 fixes the phases of `map` (`communities`, `hierarchy`, `layout`, `tiles`), § 4.4 its result block, § 5 what a stop keeps, § 6.3 the notice of `open`.
- The map's phases are registry entries: `communities` and the map tree in `everygraph-community` ({{#m4-07-map-hierarchy}}), `layout` and `tiles` in `everygraph-map` ({{#m5-01-layout}}, {{#m5-03-tile-builder}}), each with its counted work. The engine does not depend on `everygraph-map` yet.
- After an ingest the hint names `info` until `map` exists (`design/DECISIONS.md`, "A hint after an ingest names `info` until `map` exists"): this issue restores the approved hint.
- The contract does not draw: `open` on a graph with no map, or with a map older than its graph; `open` when the port is taken; the names of the options that choose a label column, a layer and k; `Map`'s text form after an export. Those are `design/preview/map.md` (for the owner's eye).

**Design** (the first four points moved verbatim from {{#m8-12-cli-rest}}). Production practice: `datasette serve`, `jupyter lab` and `tensorboard` (serve on localhost, print the address, open the browser, stop on Ctrl-C); DuckDB's and Neo4j GDS's plans before a long job; tippecanoe's and planetiler's phase lines.
- `everygraph map GRAPH [VIEW] [--out FILE --reveal full|summary]`: commits its `communities`, `hierarchy` and `layout` phases as stored results as each finishes, so a stopped `map` keeps them and a later run shows them as `kept` (`docs/ux-contract.md` § 5.1, C-2); `--out` without `--reveal` is a usage error with the two ways forward (§ 5.2); the result block and its two hints (§ 4.4).
- `everygraph open GRAPH`: serves the map on `127.0.0.1` only, until `Ctrl-C`, with the notice of § 6.3.
- Python: `g.map(...)` runs the same phases through the registry and returns a `Map`; `Map.show()` serves it as `open` does and opens the default browser. (The notebook widget is 0.2: {{#m5-10-jupyter-widget}}.)
- `m.export(path, reveal=…)` is the same export as `map --out`; `m.hierarchy` reads the stored hierarchy as § 3.6 says; `m.file` and `m.levels` from the `.egmap`.
- **One plan for the whole map**: the planner admits the four phases as stages of one plan (ADR 0031), so the plan block's `needs` is the peak over the phases and a refusal names one smallest budget for the whole command; a phase whose result is stored is `kept` and counts nothing.
- **The engine's registry** takes the entries of `everygraph-map` by one line and the dependency; the command line and Python get `map` from the registry and the host's renderer (`everygraph-host`), with no text of their own.
- **The server** of `open` and `Map.show()` is one function of `everygraph-host`: it binds `127.0.0.1` only (`docs/WORKER.md` § 4 for our own runs; the product's rule is § 6.3), serves the working map by range requests and the embedded `viewer.html` ({{#m5-09-static-export}}), and nothing else of the file system.

**Decisions.** No ADR changes: ADR 0032 (the registry), ADR 0031 (one plan) and the contract decide the design. Rows of `design/DECISIONS.md` after the owner's choices in `design/preview/map.md`: § M1 (the label option), § M2 (the layer option), § M3 (k's option), § M5 (`open` with no map, with an older map, on a taken port, and on a `.egmap`), § M7 (`Map`'s text form). A box that needs one of them waits for its row.

**Lane.** Entry points (`docs/ROADMAP.md`, "F3's and F4's lanes"): `everygraph-cli` with `cli-run` and `cli-output`, `everygraph-py`, `everygraph-host`, and the registry line under `engine-run`; when F2's Exposure and Command line lanes do not hold them. After {{#m5-09-static-export}}. The plan of four stages uses the planner as it is (stages, ADR 0031): a change it would need under the `planner` lock is a box of {{#f2-71-planner-memory-findings}}, and this lane hands over (`docs/WORKER.md` § 7).

**Acceptance criteria**
- [ ] `everygraph ingest edges.csv && everygraph map edges.eg && everygraph open edges.eg` gives a browsable map of a 1 M-edge file; a headless-browser test loads it from the served address and finds the viewer (moved from {{#m8-12-cli-rest}}).
- [ ] A test checks that `open` and `Map.show()` listen on 127.0.0.1 only, and that the server answers no path outside the map and the viewer (moved from {{#m8-12-cli-rest}}).
- [ ] The interruption and `kill -9` tests of `map` (ux-contract § 8, "Interruption tests", "Hard stops"): a later run shows the finished phases as `kept` and writes the bytes of an uninterrupted run (moved from {{#m8-12-cli-rest}}).
- [ ] `map` under a budget below its plan's peak is refused before any work with one smallest budget named, and at that budget it runs (the no-OOM suite gains `map` on its graphs); the plan's `needs` is not below the measured peak
- [ ] `g.map()` called twice returns the same map without rebuilding; `m.export` without `reveal` raises with the two ways forward; `Hierarchy.table()`, `siblings()` and `of()` equal the stored hierarchy on the oracle graphs (test).
- [ ] The command line and Python build the same bytes for the same graph and options (the working map's hash), and both list `map` from the registry
- [ ] The golden transcripts of `tests/golden/` cover `map` (a first run, a run with kept phases, `--out` with and without `--reveal`, a refusal) and `open`, and pass `docs/tools/check_transcripts.py`; the hint after an ingest names `map` again.
- [ ] The cases of `design/preview/map.md` § M5 print their decided words (golden transcripts), after their row
- [ ] The time and peak of the 1 M-edge `ingest && map` are recorded in the pull request (exploratory; moved from {{#m8-12-cli-rest}}).

**Depends on** {{#f1-08-cli-planner}}, {{#m4-07-map-hierarchy}}, {{#m5-03-tile-builder}}, {{#m5-05-viewer-core}}, {{#m5-09-static-export}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** `design/preview/cli.md`, `design/preview/style/terminal.html` and `export.html`; "What a shared map reveals" in `design/DECISIONS.md`; `docs/ux-contract.md`. For the owner's eye: `design/preview/map.md`.
