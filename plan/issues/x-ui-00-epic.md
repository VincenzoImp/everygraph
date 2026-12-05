---
title: 0.x epic: more ways in: browser, Pyodide, agents, query languages, NetworkX, desktop
milestone: 0.x · Interfaces
labels: type:epic, area:interop, P1, later
---
Tracking issue for the later thread "Interfaces".

**Goal.** Reach users who will not install Rust-built packages or write our API: in the browser, in Pyodide, through AI agents, through GQL or Cypher, through NetworkX, and on the desktop (REPORT § 9.4). Every interface is derived from the operation registry; none bypasses the budget.

**Issues, in order of expected value**
1. {{#m9-01-browser-tier}}: drop a file, get a map, nothing installed; a single-threaded fallback.
2. {{#x-ui-01-pyodide-wheels}}: Everygraph in Pyodide, from PyPI.
3. {{#m9-02-mcp-server}}: AI agents question a graph through exact, bounded tools.
4. {{#m1-19-networkx-dispatch}} then {{#m6-06-networkx-backend}}: NetworkX call sites with a lazy graph subclass.
5. {{#m9-16-local-topological-view}}: re-lay a selection by its own links.
6. {{#m9-03-gql-subset}}: read-only GQL or Cypher through an embedded engine, if users ask.
7. {{#m9-06-desktop-app}}: a double-click path.
8. {{#x-ui-02-coupling-matrix-icicle}}: the coupling matrix of a parent's children and a linked icicle of the region tree.

**Exit criteria** (no numeric targets)
- [ ] Each interface that ships lists the registry's operations with no per-operation code, and gives the native build's result bits where it runs our engine.
- [ ] Each interface states what it does not promise (budget, D14) where it goes through another engine.

**Depends on** 0.1 ({{#m8-08-release}}).
