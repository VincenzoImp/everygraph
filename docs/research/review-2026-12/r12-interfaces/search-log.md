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

## Pass 2: notebooks, Wasm, API evolution, CLI and graph-library code

A different query family from pass 1: by failure modes and practice (notebook pain,
breaking changes, progress perception, agent readers) rather than by system name.

| # | Tool | Terms or target | Hits | Kept | Why |
|---|---|---|---|---|---|
| P1 | web | "What's wrong with computational notebooks" PDF | 10 | 1 | author copy found |
| P2 | curl | Barik 2017, Hagberg 2008 (two URLs), Harrison 2010, Astrauskas 2020, Rule 2018 author URLs | 6 | 0 | empty or HTML; listed in missing.md or rejected |
| P3 | curl | Harrison 2007, Palkar 2019, Haas 2017, Chattopadhyay 2020, Treinish 2022, Dave 2016, Bogart 2016, Bogart 2021 | 8 | 8 | carded |
| P4 | web | rustwasm sunset, wasm-pack | 0 | 0 | web search budget of the session used up from here on |
| P5 | fetch | Inside Rust blog 2025-07-21; rustc wasm32-unknown-unknown page; webassembly.org/features (empty table) | 3 | 2 | toolchain state |
| P6 | curl | WebAssembly/website features.json | 1 | 1 | feature support by engine |
| P7 | gh api | repos rustwasm/wasm-pack, wasm-bindgen/wasm-bindgen | 2 | 2 | maintenance state |
| P8 | fetch | drdobbs.com Clarke 2004 | 0 | 0 | the site does not resolve (missing.md) |
| P9 | code | networkx exceptions, subgraph views, pagerank; graph-tool GraphView; python-graphblas expr and recorder; duckdb tools/shell (output modes, agent mode); everygraph-py run.rs and pyclass attributes; everygraph-cli table.rs | — | 5 cards | API conventions and gaps |
| P10 | Crossref | 12 DOIs (crdoi.py), then 2 title queries | 14 | 13 | one DOI written from memory was wrong (Grill 2012) and was corrected from Crossref |

## Corrections made while reading

- Seed `10.25080/gerudo-f2bc6f59-029` is the SciPy talk; the paper is `-001`. Fixed in
  `citegraph/seeds.txt` and in the coordinator's copy before the graph ran.
- The clig card first claimed the second Ctrl-C was unspecified; ux-contract C-5 specifies
  it. Corrected.
- The Haas card first quoted a performance range from memory; removed (the section was not
  read).

## Citation graph

| # | Tool | Seeds | Status |
|---|---|---|---|
| G1 | citegraph.py (OpenAlex) | `citegraph/seeds.txt`, 27 seeds, run by the coordinator's `run-all.sh` with `--hops 2 --max-citing 200 --top 400` | done 2026-11-30 15:49-15:51: 8,399 candidates, 400 written (`citegraph/r12-interfaces-seeds.tsv`); top 80 triaged in queue.md; 3 new cards (piccioni-2013-apiusability, stylos-2008-sap, stylos-2007-designspace) |

The graph confirms the bias noted in synthesis § 7: its top 30 is dominated by the API
usability line (CMU, Robillard, Scheller) and by software papers that cite the seeds for
their tools. Notebook and Wasm works rank lower; the graph surfaced no new packaging or
command-line research.
