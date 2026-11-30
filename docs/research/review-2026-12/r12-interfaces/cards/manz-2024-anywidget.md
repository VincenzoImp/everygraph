---
id: manz-2024-anywidget
title: "anywidget: reusable widgets for interactive analysis and visualization in computational notebooks (JOSS); Any notebook served: authoring and sharing reusable interactive widgets (SciPy 2024)"
authors: Trevor Manz, Nezar Abdennur, Nils Gehlenborg
year: 2024
venue: Journal of Open Source Software 9(102), 6939; Proceedings of SciPy 2024, 247-255 (Crossref)
doi: 10.21105/joss.06939
fulltext: https://www.theoj.org/joss-papers/joss.06939/10.21105.joss.06939.pdf ; https://proceedings.scipy.org/articles/NRPV2311.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2024-manz-anywidget-joss.pdf sha256:c8ddcca5b044bc5e3a4c48cb23fc3059f305b5799749d4c355de35609f854982 ; /home/tux/graphlab/papers/r12-interfaces/2024-manz-anynotebook-scipy.pdf sha256:70e3073497e84ac8ed4c0b2359c63b0935d99152c5ebbb548273ff03ff7cb961
code: https://github.com/manzt/anywidget @ 35160ac08e75918faee008a3b8996ab2a0a16a46 (MIT); packages/types/index.ts:25-41
read: full
read_parts: [JOSS paper in full; SciPy paper §1-5, Fig. 1-5; code: the model's custom-message API]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.21105/joss.06939; doi:10.25080/NRPV2311 (SciPy, per the search result; confirm)
cites: []
cited_by: []
---
**Problem and contract.** Jupyter widgets need front-end code installed on each notebook
platform's web server, which makes them fragile to ship. anywidget specifies a portable
front-end module (an ES module, "AFM") that the kernel serves, so one Python package
carries the widget everywhere.

**How it works.** A widget is a Python class (traitlets) plus an ES module string or file
(`_esm`, `_css`), loaded by the browser's native module system from the kernel (SciPy §3,
Fig. 3). Communication is the Jupyter widget protocol: synced state and custom messages,
both able to carry binary buffers (`send(content, callbacks, buffers)`,
`on("msg:custom", (msg, buffers) => …)`, types/index.ts:28-32). An adapter makes
JupyterLab, Notebook, VS Code and Colab host AFM; marimo adopts AFM natively; Voila,
Panel, Shiny for Python and Solara embed it (SciPy §5).

**Results, with their conditions.** Adoption only: nearly 100 widgets published on PyPI by
2024 (JOSS); data-heavy widgets (Lonboard, Jupyter Scatter, Mosaic) use the binary
transport to avoid JSON (SciPy §5, Fig. 5).

**Limits.** No performance measurements of the transport; message size limits of each
platform are not discussed.

**Takeaways for Everygraph.**
- Confirms m5-10's choice of anywidget and its "widget transport, not HTTP" rule for
  Colab: the viewer's front end ships inside the wheel and is served by the kernel; no
  separate npm install, no server.
- The map's tiles must travel as binary buffers in custom messages, requested by the
  front end tile by tile, never as one JSON state. A 4.1 GB `.egmap` cannot be a synced
  trait. Where: m5-10 scope (state the request/response tile protocol). Test: pan a
  map of lj in VS Code and Colab and count bytes per tile message.
- marimo and Panel give the map a reach beyond Jupyter for free once it is an AFM.

**Safe claims and do-not-claim.** Safe: "anywidget loads one ES module from the kernel
and runs on JupyterLab, VS Code, Colab and marimo". Do not claim throughput numbers;
none are published.

**Citation leads.** Mosaic (Heer and Moritz 2024); Lonboard; ipywidgets message spec;
B2 and mage (notebook interaction).

**Decision proposed.** adopt (already planned); add the tile protocol to m5-10.
