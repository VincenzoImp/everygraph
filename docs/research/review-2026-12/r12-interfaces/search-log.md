# r12-interfaces: search log

All on 2026-11-30. "Web" is the WebSearch tool; "fetch" is WebFetch; "curl" is a direct
download of an open PDF; "Crossref", "arXiv" are their public APIs (scripts in
`/home/tux/graphlab/scratch/r12/`: `cr.py`, `crdoi.py`, `ax.py`, `wheels.py`,
`mkbib.py`). Code was read from shallow clones under
`/home/tux/graphlab/scratch/competitors/`. OpenAlex was not queried by this area: its
keyless budget was spent for the day, and the coordinator runs the graphs with the key.
The planned subagents for code reading could not start (the session's subagent limit was
reached), so all reading below is this agent's own.

## Pass 1: seeds, reference systems, API usability core

| # | Tool | Terms or target | Hits | Kept | Why |
|---|---|---|---|---|---|
| R1 | repo | docs/api-sketch.md, docs/ux-contract.md (headings, § 1-9), design/preview/api.md, cli.md, choices.md D5-D7, design/DECISIONS.md, ADR 0019, 0020, 0022, plan issues of M6, M8, m1-19, m5-10, m7-06, m7-09, m9-01, m9-06, crates/everygraph-py, -cli, -wasm | — | — | the area's starting material |
| R2 | repo | docs/research/sota-coverage.md, sota-review-2026-11.md, README.md, sota-human-factors.md, sota-ingest-query.md (grep for interface topics); r6 card networkx-backends-2026; r10 scope | — | — | earlier reviews and neighbouring areas |
| C1 | git clone | networkx, python-igraph, scikit-network, anywidget, duckdb-python, nx-cugraph, ripgrep, maturin, arro3, narwhals, rustworkx, petgraph, duckdb-wasm, ipywidgets | 14 repos | 14 | reference systems; commits in the cards |
| C2 | code | existing clones: polars, duckdb, networkit, igraph, graph-tool, python-graphblas, nx-parallel, graphblas-algorithms | 8 | 6 | API, interruption, configuration, errors; graph-tool and graphblas only skimmed (pending) |
| Q1 | Crossref | 20 seed titles (bibliographic query) | 20 | 17 resolved | 3 rate-limited (HTTP 429), resolved later by other routes |
| Q2 | arXiv | 11 title queries | 11 | 4 ids | the rest are not on arXiv; later arXiv queries hit HTTP 429 |
| Q3 | web | anywidget paper PDF | 9 | 2 | JOSS paper and SciPy 2024 paper |
| Q4 | fetch | cs.cmu.edu/~NatProg/apiusability.html | 1 page | 5 PDFs | Myers 2016, Stylos 2007, Murphy 2018, Stylos 2007 design space, Horvath 2019 |
| Q5 | web | Python array API standard SciPy 2023 | 10 | 1 | the paper (DOI -001; -029 is the talk; seed corrected) |
| Q6 | web | Mosaic architecture PDF | 10 | 0 | owned by r4-maps (heer-2024-mosaic) |
| Q7 | PyPI JSON | 22 packages (wheels.py) | 22 | 13 rows | wheel sizes and tags for m6-02 |
| Q8 | fetch | peps.python.org PEP 803, 783, 740; pyo3.rs free-threading guide | 4 | 4 | packaging state |
| Q9 | fetch | gdal.org programs index, syntax page, RFC 104 | 3 | 3 | unified CLI |
| Q10 | fetch | clig.dev; git-scm.com git-status | 2 | 2 | CLI conventions, porcelain |
| Q11 | fetch | rust-lang.github.io/api-guidelines checklist | 1 | 1 | Rust API heuristics |
| Q12 | fetch | arrow.apache.org PyCapsule interface | 1 | 1 | ADR 0019 basis |
| Q13 | Crossref | 12 DOIs of cards (crdoi.py) | 12 | 12 | verified records; Lux year corrected to 2021 |
| Q14 | curl | open PDFs of 25 papers to /home/tux/graphlab/papers/r12-interfaces/ | 25 | 25 | four first URLs failed (HTML or empty) and were replaced |

## Citation graph

| # | Tool | Seeds | Status |
|---|---|---|---|
| G1 | citegraph.py (OpenAlex) | `citegraph/seeds.txt`, 27 seeds, copied to `/home/tux/graphlab/review-2026-12/citegraph/r12-interfaces-seeds.txt` for the coordinator's `run-all.sh` | pending: not run by this area (budget, then the coordinator runs the graphs one at a time) |
