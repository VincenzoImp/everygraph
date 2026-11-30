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
- **Existing code meets the new design first** (F0), before new features build on it.
- **Every milestone ends with** a dogfood pass, a cleanup and simplification pass, one
  official measurement window and a report in `docs/reports/` (CLAUDE.md § 6, § 10).

## Milestones

| Milestone | What it delivers | Accepted when |
|---|---|---|
| **F0 · Rework to the new design** | Existing code reworked, merged or deleted against the target architecture: sources, per-node arrays, frontier primitive, operation wiring, planner time model, the unwired block cache, ingest ids, Leiden variants, `lab/`, tests (REPORT § 6.13) | every item done; no unused or duplicated code |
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

M0 and M1 are closed. M2–M9 are history: their open issues moved to the milestones above,
and each issue file keeps its name.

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
- F0 is closed, and the last simplification pass found no unused or duplicated code.

## Order between milestones

```
F0 ─► F1 ─► F2 ─┬─► F3 ─┐
                │       ├─► F5 ─► 0.1 ─► 0.2 ─► 0.x threads
                └─► F4 ─┘
               F2 ─► pre-release (unfrozen: engine, CLI, Python; no map)
         F1, F2 ─► G (beside F3–F5, not a gate; starts when its dependencies close:
                     f2-06 ingest, the segment lift, CDLP, LCC)
         Research tracks start when their inputs exist
```

- F0 and F1 overlap where their files do not. `f0-01-sources` and `f0-02-one-node-array`
  both touch `edge_map/`: `f0-01` runs first, beside `f0-03-planner-time-model`.
- The first ready set: `f0-01-sources`, `f0-03-planner-time-model`, `f0-07-ingest-ids`
  (time-boxed, not a gate of the F0 close), `f0-09-lab`, `f1-05-graph-stats`,
  `f1-10-defects`, `f1-11-plan-hygiene`, `f1-15-eg-identity-and-results`,
  `m1-10-graph-families`, `m1-17-chunked-hub-records`, and the oracle's certificates
  (`m3-16-metamorphic-oracle`), so that every rework is checked by an oracle that
  catches wrong answers.
- F2 ends with the pre-release (`f2-98-pre-release`); the `.eg` freeze
  (`m2-36-format-freeze`) waits for it and for the measured product ingest
  (`f2-06-ingest-product`), and is an act of F5.
- F3 and F4 run side by side: the map hierarchy and the layout do not wait for
  out-of-core Leiden; the showcase and the 0.1 acceptance do.
- The 0.x threads are independent of each other, except that Scale's node state on disk
  waits for its research track (the fully external form).

## Critical path to 0.1

The longest chain of issues that each wait for the one before (16 issues; several chains
of that length run through the map):

```
f0-01-sources ─► f0-02-one-node-array ─► f0-05-frontier-primitive ─► f0-06-block-cache
  ─► f0-08-leiden-variants ─► m4-10-per-region-jobs ─► m4-07-map-hierarchy
  ─► m5-01-layout ─► m5-03-tile-builder ─► f4-01-egmap-freeze ─► m5-15-summary-export
  ─► m5-09-static-export ─► m8-12-cli-rest ─► m8-02-docs-site ─► f5-05-close
  ─► m8-08-release
```

The planner is off it: `f1-07-planner-v2` waits only for the registry and the sealed
source, and adaptation at pass boundaries is F2's (`f2-14-planner-adaptation`). The
layout waits for the read modes, not for the resident share.

Beside it, and needed before the release:

- the engine and the pre-release: `f1-01-engine-registry` ─► `f1-02-result-model` ─►
  `f2-16-result-hints` ─► `f2-11-pass-counts` ─► `f2-01-read-mode-residency` ─►
  `m3-10-no-oom-ci` ─► `m3-28-ingest-first-pass` ─► `f2-06-ingest-product` ─►
  `f2-98-pre-release` ─► `m2-36-format-freeze` (`.eg`);
- frontier kernels out of core: `f0-05-frontier-primitive`, `f1-07-planner-v2`,
  `f2-04-bfs-parents` ─► `f2-15-frontier-out-of-core` ─► `f2-03-streamed-kcore`;
- communities: `f3-01-leiden-registry`, `f3-02-leiden-schedule` (waits for the r3 E1
  experiment, `rs-06-review-batch-c`) ─► `m4-04-ooc-leiden` ─► `f5-04-v01-acceptance`;
- the `.egmap` freeze: `f4-03-egmap-code-to-spec` ─► `f4-01-egmap-freeze`;
- the milestone closes: `f0-11`, `f1-12`, `f2-99`, `f3-99`, `f4-99` ─► `f5-04-v01-acceptance` and `m8-08-release`;
- the matrix: `f1-09-validation-matrix` ─► `f5-04-v01-acceptance`;
- the packages and docs: `m6-02-wheels` (in F2), `f5-01-python-core`, `m8-12-cli-rest`,
  `m8-02-docs-site`, `m8-03-public-benchmarks`.

To Graphalytics (`m8-11-graphalytics-eligibility`): `f1-03-node-array` (the segment lift),
`m2-32-large-sections`, `f2-02-directed-streams`, `f2-15-frontier-out-of-core`, `m3-08-triangles` (LCC),
`m4-09-label-propagation` (CDLP), and the track's own `g-01` to `g-03`.

No item on these paths waits for people or hardware this host does not have, except the
registry credentials of the pre-release and the release, which need the owner's logins
(CLAUDE.md § 8). Agent
sessions are formative checks; studies with people and runs on other hardware are
advisable after 0.1, never a gate (`design/DECISIONS.md`, "Usability, accessibility and
hardware checks"). Machine shapes beyond this host come from free GitHub runners; the
owner's laptop and rented servers are optional (REPORT § 8.3, § 10).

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

## Effort

Not estimated. The estimate this document held before the review of 2026-12 was not
re-checked against the new plan (REPORT § 11 item 14). The project is built by parallel
agents; the milestones above give an order, not a schedule.
