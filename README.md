<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="design/system/mark/nest-dark.svg">
    <img src="design/system/mark/nest-light.svg" alt="" width="40" height="40" align="top">
  </picture>
  Everygraph
</h1>

**Every graph, every size, every machine.** One engine to ingest, analyze, query and map
graphs on a single computer, inside a memory budget it never exceeds.

[![CI](https://github.com/VincenzoImp/everygraph/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/VincenzoImp/everygraph/actions/workflows/ci.yml?query=branch%3Amain)
[![Licence: Apache-2.0 or MIT](https://img.shields.io/badge/licence-Apache--2.0%20or%20MIT-6b6258)](#licence)
[![MSRV: Rust 1.100](https://img.shields.io/badge/MSRV-Rust%201.100-6b6258)](CONTRIBUTING.md#rust-version)
[![Status: early development](https://img.shields.io/badge/status-early%20development-6b6258)](#what-works-today)

> **Status: early development.** Nothing is released. The names are reserved on PyPI,
> crates.io and npm by 0.0.0 placeholders; what works today builds from source.

Graph work today means a choice: tools that are comfortable but do not scale, or tools
that scale but are not comfortable. Then several of them are chained to prepare, analyze,
query and look at one graph. Everygraph aims to be one embeddable engine for all four,
from thousands of edges to billions: a Rust core and one open file format, with a
command line, Python and a map viewer on top. The aim is the most efficient use of memory
and compute that gives exact results, with defaults that hold on every kind of graph and
on every machine, not on a few benchmarks.

You work with it as with NetworkX or Polars, and configure nothing:

```python
import everygraph as eg

g = eg.read("transfers.parquet")     # or eg.open("transfers.eg")
g.pagerank().top(10)
g.communities()
g.map().show()
```

A memory budget is the one optional setting (`memory="8GB"`, or `eg.config(memory=...)`
for the session); without one, the engine picks a default from the memory the process
may use. In 0.1, `g.explain("communities")` shows the plan before a run: what holds
memory and how much, whether the edges stay on disk and how they are read; after a run
it also shows the rates it measured. It never predicts a time. `communities()`, `map()`
and `config()` are the planned 0.1 surface, not built yet ("What works today").

## Three promises

1. **Open anything.** A file of edges becomes a graph you can analyze. Before anything
   long runs, the engine says what it read, what it will do and how much memory and disk
   that needs.
2. **Never run out of memory.** The engine plans first and stays inside the budget, or
   refuses before it starts and names the smallest budget that would work.
3. **See it and trust it.** Results are identical across threads, platforms, memory
   budgets and storage tiers, in memory and out of core. A zoomable map of the whole
   graph shows exact numbers at every level and is one static file you can share.

[docs/DESIGN.md § 2](docs/DESIGN.md#2-the-product) says how each promise is checked.

**What is ours, and what is not.** Deterministic parallel Leiden in RAM exists
elsewhere, and so do research systems that size a resident set from the memory budget.
What Everygraph adds is the combination: graph analytics out of core, under a hard
memory budget that is never exceeded, with results identical across threads,
platforms, budgets and storage tiers, and a map built under the same budget.

## What works today

- **Command line:** `everygraph ingest`, `run` (pagerank, components, kcore, degrees,
  bfs), `info`, `export`, `verify` and `compact`. The command does not use the planner
  yet, and it refuses some cases with a wrong reason (directed files for `pagerank` and
  `kcore`, graphs with a weight column).
- **Python:** `eg.read`, `eg.open`, `g.explain`, and PageRank, components, core numbers,
  degrees and BFS on a graph, with results as Arrow tables. It is built from source.
- **Crates only, not yet in the command line or Python:** Leiden communities and the
  map tree, SSSP, eigenvector centrality, multi-source BFS, k-hop, point queries and
  filtered views; the `.eg` graph file with compressed adjacency and property columns;
  the `.egmap` map file format. [CONTRIBUTING.md, "Crates"](CONTRIBUTING.md#crates) says
  what each crate owns.

Measured results of these development builds, on one machine, are in the benchmark
report, [bench/results/](bench/results/README.md), with the comparisons against GAP,
Parallel-KCore and other reference tools. Measurements and their sources are in
[docs/FINDINGS.md](docs/FINDINGS.md).

## What is not solved yet

- **Scale:** per-node state has no size limit on 64-bit machines but the budget, and
  WCC and PageRank run in memory on graphs of 2^29 nodes (exploratory, the matrix's
  `scale` subset). Node ids are 32-bit, so a graph has at most 4.29 G nodes (#114), and
  the ingest of 10^10 edges and more is not built yet (`x-scale-01-ingest-at-scale`).
- **Beyond RAM:** the product streams PageRank on Friendster under a budget smaller than
  the graph, more slowly than in memory
  ([result file](bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl)).
  Kernels that re-read data each pass, such as components, lose more. Community
  detection runs out of core in the lab only.
- **No map yet.** The layout, the tiles and the viewer are not built. The picture below
  is from the lab prototype.
- **Generality:** almost every measurement so far comes from four social graphs and one
  machine. A validation matrix of graph families, sizes, budgets and machines
  (Linux, macOS and Windows) gates every default before 0.1.
- **The headline, "1.8 B edges to a map on a 16 GB laptop", has not been run end to end.**

**Where it goes.** First the existing code is reworked to one design, then the
foundations (one operation registry for every surface, so that a new algorithm is one
declaration; the planner; the lift past 2^27 nodes), then the engine on every machine,
communities, the map, and the 0.1 packages.
The aim beyond 0.1 is graphs of billions of nodes and hundreds of billions of edges on
one workstation. [docs/ROADMAP.md](docs/ROADMAP.md) has the milestones and
[docs/DESIGN.md § 5](docs/DESIGN.md#5-what-is-not-solved-yet) the open problems.

![A map of com-Orkut, 3.1 M nodes and 117 M edges, drawn by the lab prototype](docs/img/map-overview-orkut.png)

<sub>com-Orkut (3,072,441 nodes, 117,185,083 edges) in the lab prototype's viewer
(`lab/e-map`). Each circle is a community. This is research code, not the product's map.</sub>

## Quickstart

You need Rust 1.100 or newer. This builds the command line, ingests a small public graph
(SNAP's ego-Facebook, 4,039 nodes and 88,234 edges) and runs PageRank:

```sh
git clone https://github.com/VincenzoImp/everygraph
cd everygraph
cargo build --release -p everygraph-cli
curl -LO https://snap.stanford.edu/data/facebook_combined.txt.gz
target/release/everygraph ingest facebook_combined.txt.gz
target/release/everygraph run pagerank facebook_combined.eg --top 5
target/release/everygraph info facebook_combined.eg
```

`ingest` writes `facebook_combined.eg` beside the input. `run … --out pagerank.parquet`
writes the whole result. The next step that `ingest` suggests, `everygraph map`, is not
built yet.

Python 3.10 or newer, from the same checkout (with [uv](https://docs.astral.sh/uv/)):

```sh
uv venv && uv pip install maturin
uv run maturin develop --release -m crates/everygraph-py/Cargo.toml
uv run python -c 'import everygraph as eg; print(eg.read("facebook_combined.txt.gz").pagerank().top(5))'
```

## Where to look

- [docs/DESIGN.md](docs/DESIGN.md): the product, the architecture and the decisions,
  each with its evidence and its record under [docs/adr/](docs/adr/README.md).
- [docs/api-sketch.md](docs/api-sketch.md): the Python, Rust and command-line surface.
  [design/](design/DECISIONS.md): what a user sees, as approved.
- [docs/spec/](docs/spec/): the file formats and the graph semantics.
- [docs/FINDINGS.md](docs/FINDINGS.md): what the lab measured, negative results included.
- [docs/research/review-2026-12/REPORT.md](docs/research/review-2026-12/REPORT.md): the
  review of 2026-12, the source of the current plan.
- [docs/ROADMAP.md](docs/ROADMAP.md): the milestones and the critical path.
  [docs/STATE.md](docs/STATE.md): where the work is now.
- [bench/](bench/README.md), [oracle/](oracle/README.md), [datasets/](datasets/README.md)
  and [lab/](lab/README.md): benchmarks, the correctness oracle, the dataset registry and
  the research prototypes.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) has what the
project asks of a change, the checks and the coding rules. Every commit needs a `Signed-off-by` line (Developer Certificate of
Origin); there is no contributor licence agreement. The project is developed by AI agents
for one maintainer: [GOVERNANCE.md](GOVERNANCE.md) says who decides and who answers for
the work. Conduct follows the [code of conduct](CODE_OF_CONDUCT.md). Report a
vulnerability privately, as [SECURITY.md](SECURITY.md) says.

## Licence

Code is dual-licensed under [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your
option. Documentation and format specifications are under [CC BY 4.0](LICENSE-DOCS),
which lists the exact paths. Third-party files keep their own licences
([THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)). The format specifications are public
and versioned, and no feature will be held back for a paid edition.

**No telemetry.** Everygraph sends nothing anywhere unless you ask it to.
