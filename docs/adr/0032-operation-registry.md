# ADR 0032 — The operation registry and the engine crate

- **Status:** accepted, partly validated
- **Decision:** § 4 in [DESIGN.md](../DESIGN.md#4-decisions), row D28
- **Date:** 2026-11-30

## Context

At 8c2e8cdd (`docs/research/review-2026-12/r11-architecture/synthesis.md` § 3.1, code
read; REPORT § 1 item 4, § 7):

- 11 algorithms exist in code; 5 reach the CLI and Python. SSSP, eigenvector centrality,
  multi-source BFS, Leiden, k-hop and views are not wired.
- `run::Operation` lives in `everygraph-kernels`, below `everygraph-community`, so Leiden
  cannot be dispatched at all.
- One operation is written in 8 files: an `Operation` variant and arms in `run.rs`,
  `planner/cost.rs` (memory and time by hand), `planner/mod.rs`, `planner/document.rs`,
  `cli/src/run.rs`, `py/src/{graph,kernels}.rs` and the Python package; the docs by hand.
- Costs are restated by hand per operation, and one `VERSION` covers every result.
- The CLI refuses PageRank and k-core on directed files and on graphs with a weight
  column, with false reasons (audit D-16, D-17).

Production systems wire an operation once. DataFusion, DuckDB and GDAL register a
function in 1–19 lines and derive the rest (r11 T6, r12 T9, code read). Neo4j GDS
requires every algorithm to declare a memory estimate (r11 T7).

## Decision

**One declaration per operation, beside its kernel, collected by a new crate,
`everygraph-engine`,** which sits above `everygraph-kernels` and `everygraph-community`.
Every interface is derived from the registry: the CLI's subcommands, options, help,
completions and JSON usage; the Python methods and their docstrings; the planner's
inputs; the reference documentation.

A registry entry holds:

- **name and version** (the version of the algorithm, which enters the result's cache
  key; `docs/spec/eg-container.md` § 6);
- **parameters** with their defaults, and which of them enter the key;
- **result schema** (ADR 0033);
- **capability sheet:** the graph properties and derived representations it needs; the
  regimes it supports; whether its passes are order-free; whether its memory is bounded;
  exact or approximate; deterministic, and its kernel class (ADR 0014); its stability
  tier;
- **counted work:** state bytes per node and per entry, per holder; passes, or a bound
  on them for convergence kernels; the access pattern of each pass; bytes touched per
  entry. These are formulas over the graph statistics, never machine constants. The
  planner reads them (ADR 0031);
- **the kind of each holder's bound:** *exact* (the bytes are known before the run, as
  for PageRank's state), *upper* (a bound the run stays under, as for WCC: 12.54 GiB
  estimated, 8.53 used at 2^29 nodes, r8 E1), or *spillable* (a smallest working size,
  more when the budget allows, the rest written to scratch, as Leiden's quotient
  aggregation and SCC's pairs). Neo4j GDS returns a range for the same reason; DuckDB
  and Velox spill. No kernel spills yet: strong components' pairs grow in memory, so
  their holder is `spillable` with no smallest size and their plan has no bound, and
  Leiden, whose state is not counted yet, is marked exempt from the memory check
  instead. `f1-18-registry-shape` separates "not bounded" from "spills";
- **run:** the call into the kernel.

**Stability tiers.** An operation lands as `experimental` and becomes `stable` by the
quality gates of CLAUDE.md § 6: an oracle or metamorphic relation, a certificate where
one exists, the determinism grid, a mutation audit, and a recorded like-for-like
comparison with the best known implementation.

**Convergence kernels** declare a maximum number of passes; the executor reports the
real count.

**Derived representations are entries too.** The in-lists, the undirected projection,
the oriented lists that triangle counting reads, quotient graphs, the raw tier and the
flat index are built by registry entries of their own, with counted work and a bound
kind like any operation. An operation's capability sheet names the representations it
needs; the planner adds their builders to the plan, under the budget, and `explain`
shows them. A built representation is kept as LAGraph keeps cached properties of a
matrix and Neo4j GDS keeps a projection, and is reused by later calls while it fits.

**The test of the design:** port PageRank and Leiden. Each needs no code for its
operation outside its kernel module and its registry entry, and the CLI and Python list
both without per-operation code.

## Evidence

- Code read at 8c2e8cdd (r11 § 3.1): the 8-file count above; the tail of 100–200 lines
  per operation was often never paid, which is why 6 of 11 algorithms are not reachable.
- r12 T9: one operation table drives CLI, Python, help and JSON usage in the systems
  read (code read).
- Audit D-16, D-17 (`docs/research/review-2026-12/audit/issues.md`): CLI refusals with
  false reasons, from hand-written per-operation arms.
- The runner probe and r8 E1 (ADR 0031): memory estimates from counted work hold within
  0.3% for PageRank at 2^29 nodes and stay under the measured peak on five machines.

Not measured: the cost of the indirection in the run path (expected none: the entry runs
once per call, not per entry).

## Consequences

- `f1-01-engine-registry` builds the crate and ports every wired operation and Leiden.
  `f2-07-expose-kernels` adds entries for SSSP, eigenvector centrality, multi-source BFS,
  SCC in the CLI, k-hop, point queries and views. `f3-01-leiden-registry` adds Leiden's
  quality functions.
- The determinism grid (#54), the monotone-estimate test and the validation matrix pick up
  every entry without per-operation code.
- The planner's per-operation code (`planner/cost.rs`, `planner/document.rs` arms) and
  `run.rs`'s dispatch are deleted by the F0 rework (REPORT § 6.13).
- Adding an algorithm is: the kernel on the primitives (ADR 0012), one entry, the oracle
  relation and a certificate. Nothing else is wired by hand.
- Public names come from the registry; `docs/api-sketch.md` follows them.

## What would change our mind

- An operation cannot be expressed as an entry without per-operation code in an
  interface (an interactive command, a streaming result): the registry gains the
  missing field, or that operation keeps its own front end, by an amendment.
- A spillable holder cannot name a smallest working size from the statistics: that
  entry declares a bound measured at run time and the planner reserves at pass
  boundaries.

## Closed by

#54 (the determinism grid driven by the registry); `f1-01-engine-registry` (#418: the
crate, and PageRank and Leiden run through their entries); the CLI and Python derived
from the registry: `f1-08-cli-planner`, `f1-14-python-from-registry`.
