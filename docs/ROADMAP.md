# Roadmap

The order of work. The work itself is in `plan/issues/` and on GitHub;
`python3 plan/next.py` lists the issues whose dependencies are closed. The reasons for
this order are in `docs/research/review-2026-12/REPORT.md` (§ 6 the target architecture,
§ 8 validation, § 9 releases).

## Goals

1. **Version 0.1, when the product is really usable,** the first release with frozen
   formats and names. Before it, unfrozen pre-releases of the engine, the command line
   and Python come out after F2, so that users try the engine early. In 0.1 a file becomes a graph; the kernels
   and community detection run inside a memory budget; the map opens in a browser; the
   command line and the Python package install on Linux, macOS and Windows. The user
   configures nothing: `eg.read(...)`, `g.pagerank()`, `g.communities()`,
   `g.map().show()`; a budget only if they want another one.
2. **The full LDBC Graphalytics suite on one machine,** beside 0.1: all six algorithms on
   every official dataset up to graph500-30 (447 M nodes, 17 B edges), which does not fit
   in this machine's memory.
3. **The target scale:** graphs of billions of nodes and hundreds of billions of edges on
   one workstation with 64–128 GB of RAM and 1–2 TB of disk (REPORT § 6.12).

## How work is accepted

- **No numeric targets.** A milestone is accepted on guarantees and recorded comparisons
  (REPORT § 8.2):
  - no OOM: every refusal names a smallest budget, and that budget then runs;
  - the same bits for deterministic operations on every machine, budget and thread count;
  - memory estimates monotone in the budget; a view never needs more than its parent;
  - recorded in every cell of the validation matrix: regret against the best measured
    plan, steps across budgets, and the gap to the best known implementation, like for
    like. A large regret, a step or a gap is a finding with an issue, not a failed bar.
- **Every graph, every machine.** No default rests on a few graphs or on this host. The
  validation matrix (graph families × sizes × budgets × machine shapes, REPORT § 8.1, § 8.3)
  gates every default.
- **Production systems first, papers second,** as the source of design ideas.
- **Existing code meets the design first,** before new features build on it. When the
  design changes, old code is reworked, merged or deleted.
- **Every milestone ends with** a dogfood pass, a cleanup and simplification pass, one
  official measurement window and a report in `docs/reports/` (`docs/WORKER.md` § 3, CLAUDE.md § 10).

## Milestones

| Milestone | What it delivers | Accepted when |
|---|---|---|
| **F1 · Foundations** | Engine crate and operation registry; result model; one per-node array type with the segment lift; sealed Source with read modes; graph statistics in the file; planner v2 (declared memory, the obvious choice, the default budget); one memory ledger per process, the reserve and the allocators; the CLI and Python derived from the registry; the audit's defects; every `.eg` byte decision (a logical identity, how results are stored); the validation-matrix harness | the guarantees hold on the matrix subset, with the operating system's peaks recorded on Linux, macOS and Windows |
| **F2 · Engine on every machine** | Adaptation at pass boundaries and the resident share; the ledger's reclaimable kind; pass-count fixes; frontier kernels out of core by active-list reads; BFS parents in the traversal; in-list and projection streams; streamed k-core; thrash refusal; no-OOM and determinism on the product sources; oracle certificates; triangles, LCC, label propagation; every existing kernel exposed; product ingest on Friendster; the wheels; **an unfrozen pre-release** of the engine, the CLI and Python (no map, no out-of-core Leiden) | every 0.1 kernel on the matrix with recorded comparisons; the pre-release published |
| **F3 · Communities and hierarchy** | Leiden through the registry; its schedule chosen by experiment; out-of-core Leiden; the hierarchy and map hierarchy; quality checks on six graph families; communities in Python | deterministic communities on Friendster under a budget smaller than in RAM, quality compared with the best references |
| **F4 · The map** | `.egmap` freeze, selection model, layout, tile builder, viewer, edges, honest captions, static and summary export, accessibility | the map of a 10^9-edge graph built under a budget opens from a static URL |
| **F5 · Packages and v0.1 launch** | Python 0.1 core, Arrow interop, CLI `map`/`open`, the `.eg` freeze, docs, benchmark report, showcase 1, the release: the first frozen one | the exit criteria of 0.1 below |
| **G · Graphalytics** | the six algorithms on every official dataset, by the official rules, fully disclosed | every algorithm validated on every dataset; SLA failures reported |
| **0.2 · Queries and the live map** | shortest paths, the out-of-core query path, live mode, overlays, the widget, temporal windows, DuckDB/SQL, the subgraph bridge, notes and session history, tutorials for all ten stories, showcases 2 and 3 | each story runs from a notebook; ADR 0004's query-level test recorded on the matrix |
| **0.x · Scale** | in this order: ingest at 10^11 edges with scratch within about 1–2× the output, ids beyond 2^32, node state on disk; also many cores, NUMA and huge pages, resume inside long phases, the WDC 2012 map. PageRank and WCC first | a graph above 2^32 nodes and one of 10^11 edges run PageRank and WCC under a budget |
| **0.x · Dynamic** | appends, merges that never change a result or the identity, carried-forward and maintained results | any merge order gives the same bits |
| **0.x · Interfaces** | browser tier, Pyodide, MCP server, GQL bridge, NetworkX backend, local view, desktop | each interface derived from the registry |
| **0.x · Analytics** | generators, spanning forest and biconnectivity, centrality, colouring, matching, DAG and cliques, diameter and neighbourhood function, similarity, max-flow, statistical rigor (REPORT § 9.6) | each family with counted work, an oracle relation and a certificate |
| **0.x · Project** | funding and governance, domain integrations, the paper | a second maintainer with release rights |
| **Research** | tracks that may end with "not worth it" (REPORT § 9.5) | each track has a written go/no-go |

### Exit criteria of 0.1

- The guarantees hold in every cell of the validation subset, on this host restricted and
  on the GitHub runners (Linux, macOS, Windows).
- The owner's 0.1 works end to end: a file becomes a graph; every 0.1 operation runs
  inside a budget, also on a graph of more than 2^27 nodes; communities run on Friendster
  under a budget smaller than in RAM; the map of a 10^9-edge graph is built under a
  budget and opens from a static URL.
- `pip install` works on Linux, macOS and Windows; the CLI and Python list the same
  operations from one registry.
- The oracle's certificates catch known wrong outputs; the paired-round gate runs on
  benchmark changes.
- Every kernel has an official like-for-like comparison with the best known
  implementation, and every gap is recorded with its cause and an issue.
- The last simplification pass found no unused or duplicated code.

## Order between milestones

```
F1 ─► F2 ─┬─► F3 ─┐
          │       ├─► F5 ─► 0.1 ─► 0.2 ─► 0.x threads
          └─► F4 ─┘
         F2 ─► pre-release (unfrozen: engine, CLI, Python; no map)
   F1, F2 ─► G (beside F3–F5, not a gate; starts when its dependencies close:
               f2-06 ingest, CDLP)
   Research tracks start when their inputs exist
```

- F1 runs in lanes, so that two pull requests do not change the same files:
  - the engine lane, one at a time: the first box of `f1-36-planner-v2-leftovers` (the
    engine tests split from other crates' figures), then the parts of
    `f1-39-ingest-holds-what-it-plans` that change a planned figure, then the rest of
    `f1-36`;
  - beside it, with no engine change: the rest of `f1-39`, then
    `f1-33-nightly-no-oom-green`;
  - the CLI lane, one at a time: `f1-25-cli-python-shared-pieces` ─►
    `f1-38-size-rounding` ─► `f1-08-cli-planner` ─► `f1-37-explain-preview-gaps`;
  - beside everything: `f2-28-macos-small-budgets` (F1's exit needs the macOS cells);
  - the close: `m3-34-test-compile-weight` ─► `m2-18-portability-lint-shared` ─►
    `f1-12-close`.
- F2 issues start where F1 does not touch their files. `docs/STATE.md` has the current
  lanes and what is in flight.
- The pre-release chain: `f1-39-ingest-holds-what-it-plans` ─► `m2-06-parquet-reader` ─►
  `f2-06-ingest-product` ─► `f2-98-pre-release`. F2 ends with the pre-release; the `.eg`
  freeze (`m2-36-format-freeze`) waits for it and is an act of F5.
- F3 and F4 run side by side: the map hierarchy and the layout do not wait for
  out-of-core Leiden; the showcase and the 0.1 acceptance do.
- The 0.x threads are independent of each other, except that Scale's node state on disk
  waits for its research track (the fully external form).

## Critical path to 0.1

The longest chain of open issues that each wait for the one before. It starts after the
planner's open F1 work (`f1-08-cli-planner`, `f1-36-planner-v2-leftovers`):

```
f1-07-planner-v2 ─► f2-30-representations-by-declaration
  ─► f2-39-one-declaration-per-operation ─► f2-26-architecture-review
  ─► f4-01-egmap-freeze ─► m5-15-summary-export ─► m5-09-static-export
  ─► f4-04-map-entry-points ─► f4-99-close ─► f5-04-v01-acceptance
  ─► f5-05-close ─► m8-08-release
```

Beside it, and needed before the release:

- the pre-release: `f2-39-one-declaration-per-operation` ─► `f2-07-expose-kernels` ─►
  `f2-98-pre-release` ─► `m2-36-format-freeze` (`.eg`), with the ingest chain above;
- the map: `f4-03-egmap-code-to-spec` ─► `m5-01-layout` ─► `m5-03-tile-builder`;
- communities: `f1-07-planner-v2` ─► `f2-01-read-mode-residency` ─► `m4-04-ooc-leiden`,
  and `f2-07-expose-kernels` ─► `m6-10-communities-python` ─► `f3-99-close`;
- the command line and the docs: `f4-04-map-entry-points` ─► `m8-12-cli-rest` ─►
  `m8-02-docs-site`;
- the milestone closes: `f1-12-close`, `f2-99-close`, `f3-99-close`, `f4-99-close` ─►
  `f5-04-v01-acceptance`;
- the packages: `m6-02-wheels` (in F2), `f5-01-python-core`, `m8-03-public-benchmarks`.

To Graphalytics (`m8-11-graphalytics-eligibility`): `m2-32-large-sections`,
`f2-02-directed-streams`, `f2-15-frontier-out-of-core`, `m4-09-label-propagation` (CDLP),
and the track's own `g-01` to `g-03`.

No item on these paths waits for people or hardware this host does not have, except the
registry credentials of the pre-release and the release, which need the owner's logins
(CLAUDE.md § 8). Agent sessions are formative checks; studies with people and runs on
other hardware are advisable after 0.1, never a gate (`design/DECISIONS.md`, "Usability,
accessibility and hardware checks"). Machine shapes beyond this host come from free
GitHub runners; the owner's laptop and rented servers are optional (REPORT § 8.3, § 10).

## The risks that decide the plan

1. **Out-of-core deterministic Leiden.** About 70% of its level-0 bytes come from
   refinement draws, and the remedy has no run yet (r3 E1 decides the schedule). The
   escape hatch is a seeded relabelled working copy (lab: 1.28× and 1.43× of in RAM at 8
   and 4 GiB; FINDINGS § M1-02).
2. **The planner without a time model.** Planner v2 decides by declared memory and the
   obvious choice; the resident share fills the leftover budget unless rates measured in
   the run show it gains nothing. If the matrix shows regret, the research track
   `rs-03-cost-model` asks what would remove it.
3. **Frontier kernels out of core.** Active-list reads chosen per level by bytes come
   from papers (FlashGraph, Graphene, GridGraph), not from a production engine. Without
   them, BFS, SSSP and k-core are refused on high-diameter graphs that do not fit.
4. **The map is the longest chain.** It starts as soon as the map hierarchy and the read
   modes exist.
5. **Generality.** Almost every ratio so far comes from four social graphs and one host.
   The validation matrix, with web, road, bipartite, citation and synthetic graphs and
   the GitHub runners, is the answer.
6. **One maintainer.** Answered by scope discipline and by the funding and governance
   work of `m9-08-sustainability`.
