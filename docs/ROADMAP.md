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
- **Every milestone ends with** its close issue, done as the steps of `CLAUDE.md` § 10,
  and a report in `docs/reports/`.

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

- F2 runs in the lanes below. It ends with the pre-release (`f2-98-pre-release`); the
  `.eg` freeze (`m2-36-format-freeze`) waits for it and is an act of F5.
- F3 and F4 run side by side: the map hierarchy and the layout do not wait for
  out-of-core Leiden; the showcase and the 0.1 acceptance do.
- The 0.x threads are independent of each other, except that Scale's node state on disk
  waits for its research track (the fully external form).

## F2's lanes

A lane is a sequence of pull requests on one set of crates, one open at a time
(`docs/WORKER.md` § 7). `tools/start.sh` gives each crate and each lock of
`tools/locks.txt` to one owner, so lanes run side by side only on disjoint crates. In
each lane the issues labelled `correctness` go first. A step that names the crates of
another lane in brackets waits until that lane has no open pull request, and that lane
waits for it. A step is one pull request; "with" joins the issues that one pull request
carries together, and "slices" means one pull request per mechanism. At most about six
lanes compile at once (`CLAUDE.md` § 6): the correctness heads first.

**The engine lane** (`everygraph-engine`, the `planner` lock). 25 of F2's open issues
are `area:engine`. Those that change the engine crate pass here, one at a time:

1. `f2-49-refusal-words` [host, cli, `cli-output`]. Correctness; ready now.
2. `f2-57-reserve-counts-what-the-plan-holds`, after `f2-48`, in slices: the run's `m`
   [core]; the build [ingest]; the index's term by read mode, after its preview.
   Correctness.
3. `f2-13-small-untracked-slopes`: the read window and the view. Correctness.
4. `f2-30-representations-by-declaration`. The critical path starts here.
5. `f2-39-one-declaration-per-operation` [kernels, memtest, oracle, determinism, bench].
6. `f2-07-expose-kernels` [kernels, cli, py].
7. `m3-32-kernel-memory-bounds`: its planner boxes (the in-lists factor of `Cost::lists`,
   the accumulator per reduction block, the planner's holders' `least`, the smallest
   budget at a checkpoint, SSSP's entry).
8. `f2-44-progress-and-stop-checks` [py, cli]. It opens `f2-21` and so `m3-10`.
9. `f1-13-ledger-reclaim` with `f2-01-read-mode-residency` [core, `pages`, kernels],
   after `f2-11`: the reclaimable kind and the resident share that uses it.
10. `f2-56-queries-and-views-exposed` [query, host, cli, py], after `f2-50`.
11. `f2-14-planner-adaptation`.
12. `f2-02-directed-streams` [ingest, kernels].
13. `m3-30-thrashing-refusal` [io], after `f2-21`.
14. `f2-31-read-advice` with the box of `f2-58-default-budget-holds` on the memory free
    beside the run (`planner/request.rs`) [host].
15. `f2-51-bounds-audited`, after `m3-32`.
16. The rule changes that `f2-42-planner-evidence` and `f2-58` measure, when one decides
    a change.

The three engine orders interleave so:
- **memory**, first: `f2-48` (tools lane) ─► step 2 ─► step 3;
- **exposure**, next, because it is the critical path to 0.1: steps 4, 5 and 6, then
  step 10 once `f2-50` has measured;
- **reads**: `f2-11` early in the kernels lane, then steps 9, 11 and 12, alternating with
  exposure after step 6, so that F3's out-of-core Leiden (`f2-01`) and Graphalytics
  (`f2-02`) are not last.

**Beside it, on other crates:**

| Lane | Crates and locks | Steps, in order |
|---|---|---|
| Tools and evidence | `tools/`, `everygraph-bench`, `everygraph-memtest`, `memtest-ops` | 1. `f2-48-reports-say-what-ran` (correctness; ready now; engine step 2 waits for it). 2. `f2-18-matrix-extensions`. 3. `m3-10-no-oom-ci`, after `f2-01` and `f2-21` |
| Determinism and oracle | `everygraph-determinism`, `everygraph-oracle`, `ci-yml` | 1. `m3-11-determinism-ci` (ready now). 2. `f2-17-relations-at-scale` |
| Kernels | `everygraph-kernels`, `everygraph-community`, `edge-map` | 1. `f2-11-pass-counts` with the kernels' boxes of `m3-32-kernel-memory-bounds` (ready now). 2. `f2-15-frontier-out-of-core` (`risk:high`: its lab arm runs in the queue first). 3. `f2-35-node-array-one-allocation` [core, `pages`], before `f2-26`. 4. `f2-40-frontier-per-level-cost`, `f2-54-connectivity-gaps`, `f2-05-kernel-gaps`: one pull request for each arm that lands. 5. `f2-03-streamed-kcore` with `m4-09-label-propagation` (two kernels on the directed streams), after `f2-02`, `f2-15` and `f2-39`. It pauses for engine steps 5, 6, 9 and 12 |
| Ingest | `everygraph-ingest` | 1. `f2-52-ingest-buffers-reserved` (correctness; ready now). 2. `f2-41-dictionary-leftovers`. 3. `m2-06-parquet-reader`. 4. `f2-06-ingest-product` [py]. 5. `f2-47-identifier-sketch-per-bin` with `f2-37-signed-ids-leftovers`. 6. `f2-43-parquet-arrow-rest` with `f2-45-bvgraph-import`. 7. `f2-55-property-columns-round-trip` [format] (its edge-type option needs a preview first). 8. `f1-30-ids-mutation-audit`, on the settled crate. It pauses for engine steps 2 and 12 |
| io, host and command line | `everygraph-io`, `everygraph-host`, `everygraph-cli`, `cli-output` | 1. The result column and the Parquet row group of `f2-13` [cli] (correctness; it does not wait for `f2-57`), after engine step 1. 2. `f2-36-written-pages-leftovers` (correctness), after engine step 1. 3. The platform boxes of `f2-58` (the memory query on three runners, `--memory B` under a container limit, the macOS figure) [`ci-yml`]. 4. `f2-21-cgroup-monitor` with `f2-09-unsafe-review` (the monitor's system calls pass its checklist), after `f2-44`. 5. `f2-53-dogfood-friction` (its argument order needs a preview first). It pauses for engine steps 1, 6, 8, 10, 13 and 14 |
| Core | `everygraph-core`, `pages` | 1. Core's heap of `f2-13` (correctness; ready now). Later core changes ride on engine steps 2 and 9 and kernels step 3 |
| Format | `everygraph-format`, `eg-format` | 1. The format boxes of `f2-13` (the i686 bound and heap test, the dead code). 2. `m2-14-verify` |
| Query | `everygraph-query` | `m7-11-stream-list-part` with `m7-08-query-performance` (the single-list decode), after engine steps 10 and 12 |
| Packages | `everygraph-py` packaging, `ci-yml` | `m6-02-wheels` (ready now) |
| Documents | none | `f2-46-process-register-and-status` (the register; ready now). `f2-26-architecture-review`, after `f2-39` and `f2-35` |

Experiments run in the long-run queue and change code only through the lane that owns
it: `f2-50-representation-measurements` (before engine step 10), `f2-42` and `f2-58`
(after `f2-48`), and the forest-26 k-core cells of `f2-40` again on a quiet host. F2 ends
with `f2-98-pre-release` once its dependencies close, then `f2-99-close`.

## Critical path to 0.1

The longest chain of open issues that each wait for the one before. It starts at step 4
of the engine lane, after the correctness steps that hold the `planner` lock before it:

```
f2-30-representations-by-declaration
  ─► f2-39-one-declaration-per-operation ─► f2-26-architecture-review
  ─► f4-01-egmap-freeze ─► m5-15-summary-export ─► m5-09-static-export
  ─► f4-04-map-entry-points ─► f4-99-close ─► f5-04-v01-acceptance
  ─► f5-05-close ─► m8-08-release
```

Beside it, and needed before the release:

- the pre-release: `f2-39-one-declaration-per-operation` ─► `f2-07-expose-kernels` ─►
  `f2-98-pre-release` ─► `m2-36-format-freeze` (`.eg`), with the ingest lane's
  `f2-41-dictionary-leftovers` ─► `m2-06-parquet-reader` ─► `f2-06-ingest-product`;
- the map: `f4-03-egmap-code-to-spec` ─► `m5-01-layout` ─► `m5-03-tile-builder`;
- communities: `f1-13-ledger-reclaim` ─► `f2-01-read-mode-residency` ─► `m4-04-ooc-leiden`,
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
