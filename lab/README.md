# lab — research prototypes and experiments

Research code written to answer specific questions. It is the evidence behind
`docs/FINDINGS.md`, not the product: it contains absolute paths (`/home/tux/graphlab`),
lab-only build flags (`target-cpu=native`), lightly tested options and `unsafe`
shared-memory code that has not been through Miri or ThreadSanitizer.

**What stays.** Each directory has one of three outcomes:

- **kept**: an open issue still needs the code, or a benchmark spec runs it as a
  reference or as the harness of product code. Kept code is frozen: it is not extended,
  and bugs in it are not fixed.
- **code deleted**: the product does the work and no spec runs the code. The README and
  the cited results stay. The code is in git at commit `79446ebc88b2`: a citation of it
  is written `79446ebc88b2:lab/<dir>/<file>` (git's revision syntax,
  `git show 79446ebc88b2:lab/<dir>/<file>`).
- **results only**: the directory never held code.

A result file stays only while a document cites it or its directory: `docs/FINDINGS.md`,
an ADR, `docs/DESIGN.md`, a specification, an issue, a benchmark spec, a README of the
same directory, or product code. Development runs, logs and screenshots that nothing
cites are deleted; git keeps them.

| Directory | Question | Record | Outcome | Why |
|---|---|---|---|---|
| `a-baselines` | What do NetworKit, igraph, GVE and DuckDB do on this machine? | FINDINGS § B1, § B2, § Idle-machine re-runs | kept | reference tools, not ours; `baselines.toml` |
| `b2-leiden` | Parallel and deterministic Louvain/Leiden, hierarchy | FINDINGS § B2 | kept | reference arm of `leiden.toml` and `references.toml`: production Leiden is slower than it (#259) |
| `c-compression` | Adjacency codecs, ordering, cold scans | FINDINGS § C | code deleted | codec #30 is in `everygraph-format` |
| `e-map` | Layout, tile pyramid, PMTiles container, WebGL2 viewer | `REPORT.md`, FINDINGS § E | kept | layout, tiles and viewer are not in the product yet (#67, #69, #71); #280 runs `gmap layout` |
| `f1-query` | Id dictionary, point queries, properties, views | FINDINGS § F1 | code deleted | dictionary #34, property columns #37, point queries #90, views #93; its spec `mmap-hints` is retired |
| `f2-python` | Query-engine comparison, PyO3 binding, NetworkX backend | FINDINGS § F2 | kept | NetworkX backend and dispatch (#86, #176) |
| `f3-05-refinement-ooc` | #532, refinement out of core: options B and D against the per-node rule | FINDINGS § F3-05, ADR 0015 second amendment, `README.md` (exploratory) | kept: `arms.patch` and scripts | `m4-04-ooc-leiden` builds option B from arm `b` |
| `g-wasm` | The same core in the browser | FINDINGS § G | kept | the browser tier is not built (#108) |
| `m1-01-tracer` | #15, Friendster from text to a map | FINDINGS § M1-01 | code deleted | its spec `tracer` is retired; the product map pipeline is F4 (#458) |
| `m1-02-ooc-leiden` | #16, out-of-core Leiden | FINDINGS § M1-02 | kept | #60 ports its bucket aggregation, reservations and fault tests |
| `m1-03-louvain-collapse` | #17, the async Louvain collapse on Friendster | `README.md`, FINDINGS § M1-03 | code deleted | the heavy-vertex guard is in `everygraph-community` |
| `m1-04-det-leiden-scaling` | #18, the sub-round rule of deterministic Leiden | FINDINGS § M1-04, `README.md` (exploratory) | code deleted | the rule is in `everygraph-community`; its spec `det-leiden` is retired |
| `m1-05-hierarchy-shaping` | #19, a hierarchy the map can use | FINDINGS § M1-05 | code deleted | the map hierarchy is in the product (#62); its spec `hierarchy-shaping` is retired |
| `m1-06-edge-rendering` | #20, connections without a selection | FINDINGS § M1-06, `design/DECISIONS.md` (2026-11-26), `results/` (exploratory) | kept | the viewer (#71) and the coupling matrix (#504) are not built |
| `m1-07-layout-area` | #21, layout area and the gap between top regions | FINDINGS § M1-07, `results/README.md` | kept | the layout engine (#67) |
| `m1-09-hierarchy-order` | #23, node orders against our codec and kernels | FINDINGS § M1-09 and § M1-14, `results/README.md` (exploratory) | kept | BP ordering (#179) |
| `m1-12-viewer-no-gpu` | #26, the lab viewer without a discrete GPU | FINDINGS § M1-12, `results/` (exploratory) | kept | #77 runs `measure_viewer.mjs` on the product viewer |
| `m1-13-compressed` | #118, the default storage end to end | FINDINGS § M1-13 | code deleted | compressed storage is the product default (ADR 0004) |
| `m1-15-mmap-hints-block-cache` | #172, mmap hints and a budgeted block cache | FINDINGS § M1-15, ADR 0029, `results/README.md` | code deleted | its spec `mmap-hints` is retired |
| `m1-17-chunked-hub-records` | #174, chunked hub records before the `.eg` freeze | `README.md`, FINDINGS § M1-17, `docs/spec/eg-adjacency.md` § 4 | kept | it reproduces the decision of § 4; its arms (`ch ab`) are the starting point for intersections against hubs past RAM (#472); `ch run` needs the kernels' `frontier-counters` feature, in git at commit `62a86163` |
| `m1-18-layout-baseline` | #175, our map layout against published large-graph layouts | FINDINGS § M1-18, `results/README.md` | kept | #67 measures the product layout with its metrics |
| `m1-20-ldbc-graphalytics` | #177, LDBC Graphalytics as oracle and workload | FINDINGS § M1-20 | code deleted | `everygraph-oracle ldbc` checks the product |
| `m2-03-codec` | #30, the production codec measured | `docs/spec/eg-adjacency.md` § 7, § 8 | kept | harness of `codec.toml`; the measured code is `everygraph-format` |
| `m2-04-segvec` | #31, segmented arrays against `Vec` | ADR 0002 | kept | harness of `segvec.toml`; the measured code is `everygraph-core` |
| `m2-08-build` | #35, the size of `.events` on a temporal graph | `docs/spec/eg-adjacency.md` § 7 | results only | — |
| `m2-28-par-scatter` | #189, safe scattered writes, A/B | `plan/issues/m2-28-par-scatter.md` | code deleted | the scatter helper is in `everygraph-core` |
| `m2-35-random-read-probe` | #263, random-read rate by size and queue depth | `README.md` (exploratory) | code deleted | measurement only |
| `f2-04-bfs-parents` | #437, BFS parents in the traversal; the cost of a round on long chains | `README.md` (exploratory) | kept | evidence cited by `docs/DESIGN.md` and FINDINGS; `ab.sh` is the A/B harness of the parents and of a round's cost on long chains, for #438 (f2-05-kernel-gaps) |
| `m3-12-reference-runs` | #55 and #265, production kernels against the best-known codes | `README.md` | kept | `tables.py` makes the per-kernel comparison from the `references.toml` rows, for the official window of #451 (f2-99-close) |
| `m3-27-frontier-counters` | #266, frontier driver and decode counters | `README.md` | code deleted | the counters became the `frontier-counters` feature of `everygraph-kernels`, deleted later with no reader; it is in git at commit `62a86163` |
| `m5-02-tile-format` | #68, the tile payload against MapLibre Tile and Arrow IPC | `docs/spec/egmap.md` § 10, `README.md` (exploratory) | code deleted | the `.egmap` format is in `everygraph-map` |

Benchmark specs that measured a lab prototype as the product are retired
(`bench/README.md`, "Retired specs").

**Inputs.** Lab code that still runs reads the raw CSR directories that
`everygraph-bench export` writes from the product's graph files (`bench/README.md`,
"Inputs"). The first lab's ingest and its results are in git only; documents cite them
as `79446ebc88b2:lab/b1-core/…`. Datasets and build outputs are not in the repository.
