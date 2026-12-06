---
title: A map is built and opened from the command line and Python: everygraph map and open, g.map(), the Map and Hierarchy objects
milestone: F4 · The map
labels: type:feature, area:cli, P0, risk:low, size:M, later
---
**Goal.** A user builds a map with `everygraph map GRAPH` or `g.map()`, opens it with `everygraph open GRAPH` or `m.show()`, shares it with `--out … --reveal` or `m.export(…, reveal=…)`, and reads its tree through `m.hierarchy`. F4's own issues then run behind these entry points, and F4's close dogfoods through them. Split out of {{#m8-12-cli-rest}} on 2026-12-06; m8-12 keeps `doctor`, stopping, `--temp-dir`, the piped progress, the agents' limits, completions and the binary.

**Context**
- The F4 issues run behind `everygraph map`: the export ({{#m5-09-static-export}}), the summary map ({{#m5-15-summary-export}}), and {{#f4-99-close}}'s dogfood pass through the command line and Python. The commands were in {{#m8-12-cli-rest}}, an F5 issue, so F4 could not finish before F5 began.
- `docs/api-sketch.md` § 3.6 (`Hierarchy`: `depth`, `table()`, `siblings()`, `of()`), § 3.8 (`Map`: `file`, `levels`, `hierarchy`, `export`, `show`; `g.map()`), § 5.1 (`map`, `open`) and story 5.
- The map's phases (`communities`, `hierarchy`, `layout`, tiles) are registry entries or come from them ({{#m4-07-map-hierarchy}}, {{#m5-01-layout}}, {{#m5-03-tile-builder}}).

**Design** (moved verbatim from {{#m8-12-cli-rest}})
- `everygraph map GRAPH [VIEW] [--out FILE --reveal full|summary]`: commits its `communities`, `hierarchy` and `layout` phases as stored results as each finishes, so a stopped `map` keeps them and a later run shows them as `kept` (`docs/ux-contract.md` § 5.1, C-2); `--out` without `--reveal` is a usage error with the two ways forward (§ 5.2); the result block and its two hints (§ 4.4).
- `everygraph open GRAPH`: serves the map on `127.0.0.1` only, until `Ctrl-C`, with the notice of § 6.3.
- Python: `g.map(...)` runs the same phases through the registry and returns a `Map`; `Map.show()` serves it as `open` does and opens the default browser. (The notebook widget is 0.2: {{#m5-10-jupyter-widget}}.)
- `m.export(path, reveal=…)` is the same export as `map --out`; `m.hierarchy` reads the stored hierarchy as § 3.6 says; `m.file` and `m.levels` from the `.egmap`.

**Acceptance criteria**
- [ ] `everygraph ingest edges.csv && everygraph map edges.eg && everygraph open edges.eg` gives a browsable map of a 1 M-edge file; a headless-browser test loads it from the served address and finds the viewer (moved from {{#m8-12-cli-rest}}).
- [ ] A test checks that `open` and `Map.show()` listen on 127.0.0.1 only (moved from {{#m8-12-cli-rest}}).
- [ ] The interruption and `kill -9` tests of `map` (ux-contract § 8, "Interruption tests", "Hard stops") (moved from {{#m8-12-cli-rest}}).
- [ ] `g.map()` called twice returns the same map without rebuilding; `m.export` without `reveal` raises with the two ways forward; `Hierarchy.table()`, `siblings()` and `of()` equal the stored hierarchy on the oracle graphs (test).
- [ ] The golden transcripts of `tests/golden/` cover `map` and `open` and pass `docs/tools/check_transcripts.py`.
- [ ] The time and peak of the 1 M-edge `ingest && map` are recorded in the pull request (exploratory; moved from {{#m8-12-cli-rest}}).

**Depends on** {{#f1-08-cli-planner}}, {{#m4-07-map-hierarchy}}, {{#m5-03-tile-builder}}, {{#m5-05-viewer-core}}, {{#m5-09-static-export}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** `design/preview/cli.md`, `design/preview/style/terminal.html` and `export.html`; "What a shared map reveals" in `design/DECISIONS.md`; `docs/ux-contract.md`.
