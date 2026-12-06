---
title: Jupyter widget
milestone: 0.2 · Queries and the live map
labels: type:feature, area:viewer, P1, risk:low, size:S, later
---
**Why.** The primary persona lives in notebooks; a map one line away from the analysis is the shortest path to the "first map" metric.

**Scope**
- [ ] `anywidget`-based widget wrapping the viewer; `g.map()` displays inline
- [ ] Two-way selection by the selection model ({{#f4-02-selection-model}}): `m.selection` returns a `Selection` with `.clauses` and `.nodes()` (Arrow); `g.subgraph(m.selection)` makes a view; Python highlights a set of nodes, and a result column is an `interval` clause or a layer, never a highlight
- [ ] The view state readable in Python as `m.view` (level, position, colour mode), not only the selection (r10 W10, batch-2018-visgap); "copy as code" of the viewer ({{#m5-06-viewer-ux}}) produces the same calls
- [ ] Tiles and chunks travel as binary widget messages, not base64 JSON (r12 T16)
- [ ] Works in JupyterLab, VS Code notebooks and Colab (where loopback servers are restricted — use the widget transport, not HTTP)
- [ ] The widget and the cards take styles, fonts and icons from `@everygraph/style` (`design/system/`, {{#m5-14-design-system}}), and the cards' plain-text form reads its styles from `design/system/tokens.json`; no literal colour in the widget's stylesheets (`design/system/tools/lint_colours.py` passes)
- [ ] Progress display for the build ({{#m0-12-ux-contract}})
- [ ] `Table.on_map()` (`docs/api-sketch.md` § 3.4): shows the table's nodes on the graph's map as `g.map().highlight(t)` and returns the map, building it first after printing its plan; `Path.on_map()` draws a path and dims the rest (§ 3.7) (2026-12-06)
- [ ] The cards of `docs/ux-contract.md` § 7, driven only by the events of § 4.6; interrupting the kernel ends the card in the stop block
- [ ] The map's keyboard model (`design/DECISIONS.md`, "The map's keyboard model", 2026-11-25): Esc means "up a level" in the map and "command mode" in JupyterLab, so Esc at the top level, or a documented key, leaves the map's focus; the keyboard is never trapped (WCAG 2.1.2); `/ + - 0` act only while the map has focus

**Acceptance**
- A 1 M-edge CSV becomes an inline map in a fresh notebook in JupyterLab, VS Code and Colab (scripted); the time per phase is recorded
- A selection made in the map and read in Python, and a highlight sent from Python, round-trip exactly (test)

**Depends on** {{#m5-05-viewer-core}}, {{#m6-01-python-api}}, {{#m5-14-design-system}}, {{#f4-02-selection-model}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** Look and contents of the inline map and of the cards around it are in `design/preview/style/notebook.html`: styled cards in notebooks with the same content as plain text in a terminal, the traceback folded under the explanation, the user's own nouns in summaries.
