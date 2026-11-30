# r12-interfaces: synthesis

Status: checkpoint 2, **not saturated**. 49 cards: 33 papers read in full or in part,
and 18 reference systems, standards or guidelines read at code or document level. The
OpenAlex citation graph ran once (2 hops, 400 of 8,399 candidates); its top 80 are
triaged in `queue.md`. The frontier is the `pending` rows of `queue.md`. Every claim below names a
card; the card names its page, table or file and line.

## 1. What is covered, and what is not

Covered:
- the Python API object model, results, errors, progress, cancellation and memory
  budgets, against NetworkX, igraph, NetworKit, scikit-network, rustworkx, graph-tool,
  python-graphblas, Polars and DuckDB, at code level;
- NetworkX dispatching and nx-cugraph, at code level;
- the API usability literature of the Natural Programming group and Robillard;
- notebooks and widgets (anywidget, Lux, mage, a notebook pain-point study);
- packaging (PEP 803 abi3t, PEP 783 Emscripten wheels, PEP 740, maturin, PyPI wheel
  sizes and release workflows);
- the browser platform (Wasm design, Wasm vs native, DuckDB-Wasm, feature support in
  2026, the Rust wasm toolchain);
- command-line conventions (ripgrep, DuckDB CLI, GDAL's unified CLI, clig.dev, git
  porcelain);
- the Rust API (API guidelines, petgraph, rustworkx-core);
- API evolution (Bogart 2016 and 2021, Ochoa 2022).

Not covered, or covered thinly:
- error-message research (Barik 2017, Becker 2019): not obtained (`missing.md`);
- API usability evaluation methods beyond the CMU and Robillard line (Grill 2012, Rauf
  2019, Scheller and Kühn 2015, Clarke's cognitive dimensions): not obtained;
- the notebook literature beyond the four works read (Rule 2018, Kery 2018, B2);
- Wasm threads memory model (Watt 2019) and memory64 performance;
- the second half of the citation graph's 400 candidates (only the top 80 triaged).

Owned elsewhere and only referenced: DataFusion and Polars internals (r11), Mosaic (r4),
supply-chain threat models (r7), competitor performance (r6), generic HCI evaluation and
LLM agents as users (r10).

## 2. Findings by topic

### 2.1 Object model and naming

- The two approved choices with the most at stake are backed by evidence. Methods on the
  graph (Choice 3): programmers start from one object and are 2.4–11.2× faster when the
  method they need is on it (`stylos-2008-placement`, n = 10). Batch-only calls
  (constraint 1): the scikit-learn designers state the same rule for the same reason
  (`buitinck-2013-sklearn`).
- The same evidence points at a gap: users holding a `Communities`, a `Table` or a
  `Path` will look on that object for the next step. `Table.on_map()` and `Path.on_map()`
  follow this; "analyse community 4" needs `g.subgraph(c[4])` on another object.
- Users carry their old library's vocabulary; discovery depends on it
  (`horvath-2019-longtail`). Short names (Choice 13) stay, and the docs need a
  cross-library name map (NetworkX, igraph, NetworKit names as search keywords).
- A constructor reflex exists (`ellis-2007-factory`): `eg.Graph("x.eg")` today fails with
  a `TypeError` about internal keyword arguments (`crates/everygraph-py/python/everygraph/
  _graph.py:287-294`).

### 2.2 NetworkX: dispatch and the backend (ADR 0020, m1-19, m6-06)

- Since NetworkX 3.6, `nx.read_edgelist`, `nx.from_pandas_edgelist` and `nx.Graph(...)`
  can return a backend graph (`networkx-dispatch-2026`). But a backend graph passed to a
  function the backend lacks **raises by default**, and with `fallback_to_nx` it is
  converted back into Python dicts: the conversion moves, it does not vanish. ADR 0020's
  "what would change our mind" has fired only for scripts that use nothing outside the
  backend's coverage.
- nx-cugraph solved this with a compat graph class that **subclasses `nx.Graph`** and
  builds the dicts only when Python code touches them (`nxcugraph-2026`). Unimplemented
  functions then just work, paying the conversion only on that path. nx-cugraph is
  deprecated after RAPIDS 26.12, so the slot is open.
- NetworkX 3.7 now has its own Leiden and a `describe()` profile; a backend must still
  raise NetworkX's exceptions (`PowerIterationFailedConvergence`, `NetworkXNoPath`) where
  Everygraph returns flagged results (`networkx-api-2026`).
- The first ~60 functions should be chosen by recorded use in downstream test suites,
  the array-API consortium's method (`meurer-2023-arrayapi`), which also explicitly
  rejected a backend-switching model in favour of interop by protocol.

### 2.3 Results and interoperability (D19)

- The Arrow PyCapsule route is the ecosystem's route (`arrow-pycapsule-2026`): narwhals
  builds any dataframe from any Arrow stream; `pyo3-arrow` implements capsule import and
  export for PyO3 crates. Everygraph's `__arrow_c_stream__` ignores `requested_schema`
  (allowed, but incompatible requests should raise; honouring `string_view` could save
  Polars a conversion of the identifier column).
- Result transfer can dominate query time (`raasveldt-2017-hostage`); the identifier
  column is the one Everygraph cannot hand over without decoding.
- Custom result types (rustworkx) and plain arrays without identifiers (scikit-network)
  are the alternatives; Arrow tables with original identifiers remain the better fit.

### 2.4 Errors, progress, cancellation

- Interruption: two proven designs. DuckDB and igraph check Python's signals at task
  boundaries under a brief GIL (Everygraph's design, api-sketch § 2.9); Polars installs its
  own SIGINT flag and unwinds by a tagged panic, with no GIL at checks
  (`duckdb-python-2026`, `antonov-2023-igraph`, `polars-2026-pyapi`). NetworKit's
  interruption is opt-in per algorithm (`staudt-2016-networkit`); Everygraph's rule C-4 is
  stricter and should stay. A second Ctrl-C is already a hard stop (C-5, `run.rs:91-99`).
- Missing: cancellation from another thread. DuckDB has `con.interrupt()`; Everygraph's
  Rust API has a `Cancel` handle but Python can stop a call only through a progress
  function that raises.
- Progress: honest estimates stay (ux-contract § 4.4); the perception study warns that a
  bar that stalls near the end feels slowest (`harrison-2007-progressbar`), so final
  phases must keep reporting. DuckDB shows Jupyter progress through an ipywidgets bar and
  says why when it cannot.
- Notebook users report kernel deaths on large data and half-written state after
  interruptions (`chattopadhyay-2020-notebooks`): Everygraph's refusals, checkpoints and
  atomic files answer documented pain.

### 2.5 Memory budgets in an API (the owner's concern 1, interface side)

- Polars: one process-wide budget (`pl.Config.set_memory_budget`, default 0.8 × RAM) and
  spilling above it; DuckDB: per-connection settings. Everygraph: per-call `memory=` with
  defaults from `eg.open`, the environment, or half of free RAM, and refusal before work
  (`polars-2026-pyapi`, `duckdb-python-2026`). Everygraph's interface is the finest
  grained; the smoothness question (use 12 GiB well when 15 are needed) is an engine
  question for r1 and r11. On the interface side, a refusal must keep offering the real
  ways forward, and once partial residency exists the plan should say what fraction it
  uses instead of a binary "fits / refused".

### 2.6 Lazy and eager

- Views lazy, results eager, filters checked eagerly: this mix avoids lazy evaluation's
  late error discovery (`petersohn-2020-dataframes`) and Lux's cost of computing at print
  time (21 s per print at 10 M rows, `lee-2021-lux`). "Nothing printed starts work"
  (api-sketch § 2.6) matches Polars' LazyFrame. Keep.
- Cross-call fusion (scan sharing) would need lazy results or a batch call
  (`palkar-2019-splitannotations`); a batch call fits the eager model better. For r11.

### 2.7 Command line

- The verb-then-thing single command is confirmed by GDAL's 2025 move from many tools to
  one `gdal` command for consistency (`gdal-2026-cli`). GDAL derives CLI, bindings and a
  JSON usage description from **one algorithm registry**; Everygraph writes each
  operation's names and options in four places.
- Gaps: the piped TSV form does not escape tabs or newlines inside identifiers
  (`clig-2026`; `crates/everygraph-cli/src/table.rs:295-400`); the CLI has no
  machine-readable progress stream although the events exist as JSON objects
  (`ripgrep-2026`); piped output is unbounded, which floods AI agents' contexts — DuckDB
  added a detected "agent mode" that caps output loudly (`duckdb-cli-2026`).
- Closed pipe → 0, `NO_COLOR`, `TERM=dumb`, no prompts, one JSON document: all agree with
  the guidelines and ripgrep.

### 2.8 Rust API and crates

- § 4's parameter structs have public fields without `#[non_exhaustive]` (and the code's
  `PageRank` already lacks two fields § 4 lists); arrow-rs types would make a published
  API break with every arrow major release (`rust-api-guidelines-2026`). Cheap to fix
  before publishing; the Rust API is unstable in 0.1 anyway.
- One concrete `GraphRef` trait is simpler than petgraph-style capability traits, which
  petgraph itself is rewriting (`petgraph-2026`); whether `GraphRef` is open or sealed
  decides whether external representations can plug in (r11).

### 2.9 Packaging (m6-02, ADR 0019)

- PEP 803 (Final) gives free-threaded CPython a stable ABI from 3.15; maturin and PyO3
  0.29+ build `abi3.abi3t` wheels; Polars already does (`python-packaging-2026`). ADR
  0019's open point is answered: one wheel per platform, skipping 3.13t/3.14t.
  Everygraph's classes are `frozen` and PyO3 0.30 assumes thread safety by default; no
  test runs on a free-threaded interpreter yet.
- PEP 783 (Accepted) lets PyPI host Emscripten (Pyodide) wheels, single-threaded;
  rustworkx already publishes one from free runners (`pypi-wheels-2026`).
- Wheel sizes of peers: rustworkx 2.4 MB, igraph 5.7 MB, NetworKit 12.3 MB, DuckDB 24.9 MB,
  Polars 52 MB. m6-02's 5 MB budget is plausible before the viewer assets.
- rustworkx's workflow (cibuildwheel on free GitHub runners including
  `ubuntu-26.04-arm`, trusted publishing) fits the owner's no-paid-CI rule; Polars uses a
  paid arm runner.
- Polars ships 32-bit and 64-bit index builds as separate runtime wheels: the precedent
  for Everygraph's u32 and u64 node-id builds (#114).

### 2.10 Browser (ADR 0022, m9-01)

- DuckDB-Wasm, the most mature Wasm analytics engine, defaults to a single-threaded build
  and opts into threads only in cross-origin-isolated pages (`kohn-2022-duckdbwasm`). A
  shared map on a static host cannot set COOP/COEP. ADR 0022's "ship only the threaded
  build" needs a single-threaded fallback.
- memory64 ships in Chrome 133 and Firefox 134 but not in Safari; JSPI ships in all three
  (`wasm-platform-2026`). The 4 GiB ceiling stays; JSPI may give a single-threaded
  streamed read path.
- The rustwasm organization closed in 2025; wasm-bindgen and wasm-pack continue under new
  maintainers.
- Wasm's design gives one semantics to hardware corner cases; NaN bits and failed memory
  growth remain (`haas-2017-wasm`): a failed growth must become a refusal.

### 2.11 Notebooks and widgets (m5-10)

- anywidget is the right base (front end served by the kernel; VS Code, Colab, marimo;
  binary buffers) (`manz-2024-anywidget`). Tiles must travel as binary custom messages
  on request, never as synced state.
- Practitioners want visual selections pulled into code (`kery-2020-mage`, n = 9); a
  "copy as code" action on the map's selection gives a clicked selection a reproducible
  record.

### 2.12 Stability and evolution (api-sketch § 2.10, m8-08)

- Ecosystems with a stability value enforce it with tools (Eclipse API Tools)
  (`bogart-2016-breakapi`); even disciplined Maven libraries break in 20.1% of non-major
  upgrades (`ochoa-2022-breaking`). Everygraph needs an automated API diff in CI (Python
  stubs, `cargo semver-checks`, the JSON schemas) from the first release; a runtime
  "unstable" marker (Polars' `@unstable`) can carry the ‡ names until the freeze.
- NumPy's experience shows a cross-version determinism promise freezes code
  (`harris-2020-numpy`); keep § 2.10's "not identical across versions".

## 3. Takeaways that would change a decision or an issue

| # | Change | Evidence | Where | Cost |
|---|---|---|---|---|
| T1 | Re-scope m1-19: measure a script with at least one unimplemented call, and prototype an `nx.Graph` subclass that reifies lazily | networkx-dispatch-2026; nxcugraph-2026 | m1-19, ADR 0020, m6-06 | about 2 days, lab |
| T2 | Pick m6-06's first functions by recorded use in downstream test suites; map NetworkX exceptions in the backend | meurer-2023-arrayapi; networkx-api-2026 | m6-06 | 1 day |
| T3 | Plan one `abi3.abi3t` wheel per platform; drop "separate free-threaded wheels"; add a free-threaded test job | python-packaging-2026 | m6-02, ADR 0019 | small |
| T4 | Add a single-threaded fallback build to the browser tier | kohn-2022-duckdbwasm; wasm-platform-2026 | ADR 0022, m9-01 | one build profile |
| T5 | Add a Pyodide wheel issue under M9 | python-packaging-2026; pypi-wheels-2026 | new issue, M9 | one CI job |
| T6 | Escape tabs and newlines in the piped TSV form (or refuse with a way forward) | clig-2026 | api-sketch § 5.3, m8-12 | small |
| T7 | A bounded, loud output for agents: document `--json` as the agent interface, or detect agents as DuckDB does | duckdb-cli-2026 | ux-contract § 2.2, m8-12 | small to moderate |
| T8 | `--events` JSON Lines from the CLI | ripgrep-2026; gdal-2026-cli | m8-12, ux-contract § 9 item 12 | small |
| T9 | One operation table driving CLI options, Python signatures, help, completions and a JSON usage description | gdal-2026-cli | r11 architecture note; m6-01, m8-12 | medium |
| T10 | Python cancellation handle (cancel from another thread) | duckdb-python-2026 | m6-01 | small |
| T11 | `#[non_exhaustive]` parameter structs; no arrow-rs types in the published Rust API; `cargo semver-checks` | rust-api-guidelines-2026; bogart-2016-breakapi; ochoa-2022-breaking | api-sketch § 4, m8-08 | small |
| T12 | Add a heuristic evaluation of the public API to the pre-launch review | myers-2016-apiusability | m8-08 | one agent pass |
| T13 | Docs: a cross-library name map and concept pages that state design intent | horvath-2019-longtail; robillard-2009-hardtolearn | m8-02, m7-10 | writing |
| T14 | Next-step methods on result objects (`c[i].subgraph()` or similar) and a guiding `Graph.__init__` error | stylos-2008-placement; ellis-2007-factory | m6-10, m6-01 | small |
| T15 | Honour or reject `requested_schema`; consider `pyo3-arrow` for capsule import | arrow-pycapsule-2026 | m6-03 | small |
| T16 | Tile protocol of the widget as binary custom messages; a "copy as code" selection action | manz-2024-anywidget; kery-2020-mage | m5-10 | small |
| T17 | An inbound converter `eg.from_networkx` for small graphs | antonov-2023-igraph | m6-05 | small |
| T18 | A graph profile in one call has two precedents (NetworKit profiles, `nx.describe`) | staudt-2016-networkit; networkx-dispatch-2026 | m6-09 | as planned |
| T19 | A failed Wasm memory growth becomes an `InsufficientBudget` refusal | haas-2017-wasm | m9-01 | small |
| T20 | Keep final phases reporting progress (no frozen 100%) | harrison-2007-progressbar | ux-contract § 4.1, m8-12 | small |

Unchanged by the evidence, and now better supported: Choice 3 (methods), Choice 4
(Arrow tables), Choice 5 of the CLI (one command, subcommands), lazy views with eager
results and eager filter checks, interruption by Python's signal check at chunk
boundaries, the refusal pattern, no telemetry, `reveal=` without a default.

## 4. Answers to QUESTIONS.md, where this area applies

- **Is the whole workflow efficient, complete and accessible?** On the interface side, the
  holes are at the edges: no inbound NetworkX converter (T17), no cancellation from
  another thread (T10), no machine progress on the CLI (T8), unbounded piped output for
  agents (T7), and an ambiguous piped form for some identifiers (T6). The notebook route
  (anywidget) and the browser routes (threaded Wasm, single-threaded fallback, Pyodide)
  are sound if T4 and T5 are taken.
- **Guarantees: portability, reliability.** Free-threaded Python is reachable with one
  wheel (T3). Determinism across platforms holds in Wasm except NaN bits and failed
  growth (T19). Interface stability needs automated diffs (T11, §2.12).
- **Running directly on external representations.** The interface already exports Arrow
  CSR (m6-03); importing goes through the PyCapsule protocol (T15). Whether external
  representations can implement `GraphRef` is the open/sealed decision of §2.8 (r11).
- **Extensibility: external libraries, interop, fallbacks; no silent fallback that breaks
  the budget.** NetworkX's `fallback_to_nx` is exactly such a silent fallback: it converts
  a large backend graph into Python dicts. An `nx-everygraph` backend must apply the size
  guard of story 7 before reifying (T1), and say so in a warning.
- **Use of the resources given (owner's concern 1).** The API exposes the budget per call
  with inherited defaults, finer than Polars or DuckDB; the smoothness of its use is the
  engine's question (r1, r11). Interface consequence: once partial residency exists, the
  plan and the refusal must show the fraction used, not only "fits / refused".
- **Architecture quality (owner's concern 2).** The best systems derive every interface
  from one definition: GDAL's algorithm registry (CLI, C API, bindings, JSON usage),
  ripgrep's flag definitions (help, man page, completions). Everygraph's per-surface
  duplication is the main maintainability risk of the interface layer (T9).
- **Decisions before 0.1 to avoid rework (the public API).** T6 (the piped format is part of
  the stable contract), T11 (before crates are published), T3 (wheel layout), T1 (the
  NetworkX timing), and the stability tooling of §2.12. The rest can follow 0.1.
- **What is essential for 0.1, what later.** Essential: T3, T6, T11 (the cheap part),
  T12, T13, T14, T20. For 0.2 or later: T4, T5 (with #108), T8, T9, T16 to T19. Research
  first: T1 and T2 (they decide whether m6-06 moves before 0.1).
- **Issues to drop, merge, simplify or defer.** None to drop. m1-19 should be re-scoped
  (T1). m6-02's "separate free-threaded wheels" becomes "one abi3.abi3t wheel" (T3).

## 5. Experiments proposed

| Experiment | Question | Cost | Machine |
|---|---|---|---|
| E1 (m1-19 extended) | Does generators-priority loading plus a lazily reifying `nx.Graph` subclass give native speed on implemented calls and correct results on unimplemented ones; when does reification happen, and at what memory? | about 2 days; lab | lj under `systemd-run … MemoryMax=8G` |
| E2 | Free-threaded smoke test: story 10 and a threaded point-query loop on CPython 3.14t/3.15t | half a day | light |
| E3 | Pyodide wheel: build with maturin for `wasm32-unknown-emscripten`, run story 10 in Pyodide | 1 day | one CI job; light locally |
| E4 | Identifier-column cost of the hand-over: `pa.table(g.pagerank())` with and without `node`, on lj and twitter, exploratory | 1 hour | light |
| E5 | Agent-driven session: answer three questions from 1 M-row results through the CLI, with piped output vs `--json` | 1 hour | light |

None needs the coordinator's approval beyond E1's lab run (minutes of one core per run).

## 6. Open doubts

- How much the per-surface duplication costs today has not been counted (lines of
  option definitions per operation across clap, Python and the planner). A count would
  make T9 a measured case.
- No study compares graph-library APIs with people; all usability evidence transfers from
  Java and .NET studies with n = 9 to 30.
- The free-threaded safety of Everygraph's module is assumed from PyO3's default and frozen
  classes, not tested.
- DuckDB's agent mode is days old; its benefit is unmeasured.

## 7. Saturation status and frontier

- Pass 1 (seeds, systems, API usability core) and pass 2 (notebooks, Wasm, evolution,
  CLI, graph-library code) are done, and the citation graph's top 80 is triaged. A third
  pass, one hop of chasing from the five most relevant works, and the remaining
  anti-echo-chamber checks remain.
- Anti-echo-chamber, so far: seeds span seminal (Myers 1985 pending, Stylos 2007-2008),
  project-specific (NetworkX dispatch, DuckDB-Wasm) and recent (PEP 803, DuckDB agent
  mode) works; adjacent communities queried (databases: Raasveldt, Petersohn; HCI:
  Harrison, mage; packaging standards). Not yet done: a query for failures or negative
  results; a look back at rejected near-misses; the CMU group dominates the API-usability
  set, for lack of other open sources (missing.md lists the alternatives).
