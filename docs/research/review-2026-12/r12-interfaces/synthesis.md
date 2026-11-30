# r12-interfaces: synthesis

Status: checkpoint 3, **saturated for this area's decisions**, with the frontier not
expanded listed in `queue.md` and § 7. 52 cards. Full reads: 22 works (19 papers and 3
specifications or design documents read from their full source), up from 11 papers at
checkpoint 2; the other cards are code-level reads of reference systems or partial
reads, each marked. The OpenAlex citation graph (2 hops, 400 of 8,399 candidates) is
triaged in full. Every claim below names a card; the card names its page, table or file
and line. Each takeaway in § 3 says whether its evidence was read in full.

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
- API usability evaluation beyond the CMU and Robillard line: partly corrected in this
  round with agents as users (`orlanski-2026-librarydesign`), an automated-metric tool
  (`zimmerle-2024-uax`) and Google's review and governance line (abstracts only; the
  texts are in `missing.md` #11-12). Grill 2012, Rauf 2019 and Clarke 2004 are still not
  obtained;
- the notebook literature beyond the four works read (Rule 2018, Kery 2018, B2);
- Wasm threads memory model (Watt 2019) and memory64 performance;

Owned elsewhere and only referenced: DataFusion and Polars internals (r11), Mosaic (r4),
supply-chain threat models (r7), competitor performance (r6), generic HCI evaluation and
LLM agents as users (r10).

## 2. Findings by topic

### 2.1 Object model and naming

- The two approved choices with the most at stake are backed by evidence. Methods on the
  graph (Choice 3): programmers start from one object and are 2.4–11.2× faster when the
  method they need is on it (`stylos-2008-placement`, n = 10). The array API standard
  prefers standalone functions (`meurer-2023-arrayapi`), but as a rule for code written
  against many libraries, not for end users of one; it does not weaken Choice 3. Batch-only calls
  (constraint 1): the scikit-learn designers state the same rule for the same reason
  (`buitinck-2013-sklearn`).
- The same evidence points at a gap: users holding a `Communities`, a `Table` or a
  `Path` will look on that object for the next step. `Table.on_map()` and `Path.on_map()`
  follow this; "analyse community 4" needs `g.subgraph(c[4])` on another object.
- Users carry their old library's vocabulary; discovery depends on it
  (`horvath-2019-longtail`). Short names (Choice 13) stay, and the docs need a
  cross-library name map (NetworkX, igraph, NetworKit names as search keywords).
- A constructor reflex exists (`ellis-2007-factory`, read in full): every participant
  tried a constructor first, and the costliest part was a misleading compiler message.
  `eg.Graph("x.eg")` today fails with a `TypeError` about internal keyword arguments
  (`crates/everygraph-py/python/everygraph/_graph.py:287-294`).
- Agents find functions by guessing names they know from other libraries and copy the
  README idiom; they conclude early that a capability is missing; most of their excess
  code came from rigid or verbose interfaces, not missing features
  (`orlanski-2026-librarydesign`, a 2026 preprint, read in full). This strengthens the
  cross-library name map (T13) and "did you mean" errors (T14) for agents as well as
  people.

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
  the array-API consortium's method (`meurer-2023-arrayapi`, read in full), which also
  explicitly rejected a backend-switching model in favour of interop by protocol. Its
  Fig. 2d is a caution for T1: code written strictly against a portable interface ran
  12-25× slower than code using one library's internals. A backend is fast only where
  it implements the call; NetworkX scripts that walk `G.adj` stay slow or force
  reification, so m1-19 must measure real scripts.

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
  operation's names and options in four places. The full RFC adds one validation
  function shared by CLI and API, hidden aliases for renamed options, and a cost
  signal: the first implementation was about 10,000 lines.
- Gaps: the piped TSV form does not escape tabs or newlines inside identifiers
  (`crates/everygraph-cli/src/table.rs:387, 399` join cells with tabs, re-checked; the
  ground is clig's one-record-per-line rule and git's `-z`, `clig-2026`); the CLI has no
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
  0.29+ build `abi3.abi3t` wheels (`python-packaging-2026`). **Corrected by the full
  read of the PEP:** a `cp315-abi3.abi3t` wheel loads on 3.15 and later only, GIL and
  free-threaded; an `abi3t` build cannot serve 3.14 or earlier. With `requires-python
  >= 3.10`, ADR 0019's open point is answered by **two** wheels per platform:
  `cp310-abi3` and `cp315-abi3.abi3t`, skipping 3.13t/3.14t. Polars enables the
  `abi3t-py315` feature at HEAD, but its released 2.2.0 wheels are still `cp311-abi3`
  only: no peer read here ships `abi3t` yet.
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
- Wasm's own designers measured kernels within 10% of native for 7 PolyBenchC programs
  and "nearly all" within 2×, and compiled-module caching gave an order of magnitude on
  warm start (`haas-2017-wasm`, read in full); whole programs are slower
  (`jangda-2019-notsofast`). m9-01 should measure cold and warm start separately.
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
- Practitioners want visual selections pulled into code (`kery-2020-mage`, read in full:
  a need-finding session with paper prototypes, n = 9, one company; mage itself was not
  evaluated); Altair Express offers the same copy-to-code action
  (`wootton-2024-chartingeda`, partial). A "copy as code" action stays an experiment,
  not a requirement.
- Interactive charts led to earlier observations about relationships, not to proven
  accuracy, and pan-zoom helped once in 16 uses (`wootton-2024-chartingeda`, n = 13).
  Keep the first widget small: selection and linked highlighting.

### 2.12 Stability and evolution (api-sketch § 2.10, m8-08)

- Ecosystems with a stability value enforce it with tools (Eclipse API Tools)
  (`bogart-2016-breakapi`, read in full); even disciplined Maven libraries break in 20.1%
  of non-major upgrades, and 0.y.z upgrades broke the largest share of clients (16.8%)
  (`ochoa-2022-breaking`, read in full). The diff matters most before 1.0. Removals are
  the most frequent breaking changes: deprecate before removing. Bogart's interviews
  also count changed *results* as breaking for scientific users, so release notes must
  name the algorithms whose output changed. A façade split (a stable simple API beside a
  changing expert API) is the interviewed practice that matches api-sketch's ‡ names. Everygraph needs an automated API diff in CI (Python
  stubs, `cargo semver-checks`, the JSON schemas) from the first release; a runtime
  "unstable" marker (Polars' `@unstable`) can carry the ‡ names until the freeze.
- NumPy's experience shows a cross-version determinism promise freezes code
  (`harris-2020-numpy`); keep § 2.10's "not identical across versions".

## 3. Takeaways that would change a decision or an issue

| # | Change | Evidence | Read | Where | Cost |
|---|---|---|---|---|---|
| T1 | Re-scope m1-19: measure a script with at least one unimplemented call, and prototype an `nx.Graph` subclass that reifies lazily | networkx-dispatch-2026; nxcugraph-2026; meurer-2023-arrayapi (Fig. 2d caution) | code level; meurer full | m1-19, ADR 0020, m6-06 | about 2 days, lab |
| T2 | Pick m6-06's first functions by recorded use in downstream test suites; map NetworkX exceptions in the backend | meurer-2023-arrayapi; networkx-api-2026 | full; code level | m6-06 | 1 day |
| T3 | **Corrected:** plan two stable-ABI wheels per platform, `cp310-abi3` and `cp315-abi3.abi3t`; drop per-version free-threaded wheels; add a free-threaded test job | python-packaging-2026 (PEP 803 full text) | full | m6-02, ADR 0019 | small |
| T4 | Add a single-threaded fallback build to the browser tier | kohn-2022-duckdbwasm; wasm-platform-2026 | full; data | ADR 0022, m9-01 | one build profile |
| T5 | Add a Pyodide wheel issue under M9 (one wheel per Pyodide platform version, no stable ABI) | python-packaging-2026 (PEP 783 full text); pypi-wheels-2026 | full; data | new issue, M9 | one CI job |
| T6 | Escape tabs and newlines in the piped TSV form (or refuse with a way forward) | code (table.rs:387, 399); clig-2026; git `-z` | code; clig partial | api-sketch § 5.3, m8-12 | small |
| T7 | A bounded, loud output for agents: document `--json` as the agent interface, or detect agents as DuckDB does | duckdb-cli-2026; orlanski-2026-librarydesign | code level; full (preprint) | ux-contract § 2.2, m8-12 | small to moderate |
| T8 | `--events` JSON Lines from the CLI | ripgrep-2026; gdal-2026-cli | code level; full (RFC) | m8-12, ux-contract § 9 item 12 | small |
| T9 | One operation table driving CLI options, Python signatures, help, completions, one validation function and a JSON usage description; count the duplication first | gdal-2026-cli | full (RFC) | r11 architecture note; m6-01, m8-12 | medium |
| T10 | Python cancellation handle (cancel from another thread) | duckdb-python-2026 | code level | m6-01 | small |
| T11 | `#[non_exhaustive]` parameter structs; no arrow-rs types in the published Rust API; `cargo semver-checks` and a Python stub diff from 0.1, because 0.y.z releases break the most clients | rust-api-guidelines-2026; bogart-2016-breakapi; ochoa-2022-breaking | partial (guidelines checklist); full; full | api-sketch § 4, m8-08 | small |
| T12 | Add a heuristic evaluation of the public API to the pre-launch review; **no** automated usability metric in CI | myers-2016-apiusability; zimmerle-2024-uax; Google's review line missing (#11-12) | full; full | m8-08 | one agent pass |
| T13 | Docs and stubs: a cross-library name map (NetworkX, igraph, NetworKit names as aliases or search keywords) and concept pages that state design intent | horvath-2019-longtail; robillard-2009-hardtolearn; orlanski-2026-librarydesign | full | m8-02, m7-10 | writing |
| T14 | Next-step methods on result objects (`c[i].subgraph()` or similar); a guiding `Graph.__init__` error; "did you mean" for unknown names | stylos-2008-placement; ellis-2007-factory; orlanski-2026-librarydesign | full | m6-10, m6-01 | small |
| T15 | Honour or reject `requested_schema`; consider `pyo3-arrow` for capsule import | arrow-pycapsule-2026 | full (specification) | m6-03 | small |
| T16 | Tile protocol of the widget as binary custom messages; a "copy as code" selection action as an experiment; a small first widget | manz-2024-anywidget; kery-2020-mage; wootton-2024-chartingeda | full; full; partial | m5-10 | small |
| T17 | An inbound converter `eg.from_networkx` for small graphs | antonov-2023-igraph | full | m6-05 | small |
| T18 | A graph profile in one call has two precedents (NetworKit profiles, `nx.describe`) | staudt-2016-networkit; networkx-dispatch-2026 | **partial** (§6.2 read; the rest is performance, owned by r6); code level | m6-09 | as planned |
| T19 | A failed Wasm memory growth becomes an `InsufficientBudget` refusal; measure cold and warm start | haas-2017-wasm | full | m9-01 | small |
| T20 | Keep final phases reporting progress (no frozen 100%) | harrison-2007-progressbar | full | ux-contract § 4.1, m8-12 | small |

Full reads changed two takeaways: T3 (one wheel became two) and T16 (the "copy as code"
action is weaker evidence than first stated: a need-finding session, not a test). They
sharpened T1 (portable code loses speed), T11 (0.y.z breaks most), T12 (reject an
automated metric) and T14 (the error text is the costly part). None was removed.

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
  extra wheel per platform (T3). Determinism across platforms holds in Wasm except NaN bits and failed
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
  (T1). m6-02's "separate free-threaded wheels" becomes "two stable-ABI wheels per platform,
  `cp310-abi3` and `cp315-abi3.abi3t`" (T3).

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
- No study compares graph-library APIs with people; the usability evidence transfers from
  Java and .NET studies with n = 9 to 30, and the one agent study is a 2026 preprint.
- The free-threaded safety of Everygraph's module is assumed from PyO3's default and frozen
  classes, not tested.
- DuckDB's agent mode is days old; its benefit is unmeasured.

## 7. Saturation status and frontier

**Declared saturated for the decisions of this area** (stopping rule of `queue.md`): the
continuation round read the rest of the citation graph (ranks 81-400) and the decisive
works in full, and found no new technique that changes a decision; the two changes it
made (T3, T16) are corrections of earlier reads, not new techniques.

- Coverage: 22 full reads (19 papers; PEP 803 and 783, GDAL RFC 104 and the Arrow
  PyCapsule specification read from their sources), plus code- or document-level reads
  of 15 reference systems and guidelines. The target of 15-25 full
  reads per area (coordinator, 2026-11-30) is met; 50+ was not attempted, and this is
  stated here openly.
- Anti-echo-chamber checks (PROTOCOL.md):
  - Seeds span seminal (Stylos 2007-2008, Robillard 2009), project-specific (NetworkX
    dispatch, DuckDB-Wasm, anywidget) and recent works (PEP 803, DuckDB agent mode,
    Orlanski 2026). Done.
  - Adjacent communities: databases (Raasveldt, Petersohn, DuckDB-Wasm), HCI and
    visualization (Harrison, mage, Charting EDA), packaging standards, and ML agents
    (Orlanski 2026). Done.
  - Failures, negative results, reproductions: a query for bugs in native extensions
    (Python-C bug studies: their top classes are what PyO3 automates); Wasm application
    failures (Waseem 2024: compatibility and build issues dominate); a replication that
    rejected its original's hypothesis (Ochoa 2022); a negative performance result
    (array API Fig. 2d); preference not matching performance (Ellis § 6.3); unvalidated
    automated metrics (Zimmerle 2024); no accuracy gain from interactive charts (cited
    in Charting EDA). Done.
  - Rejected near-misses looked at again: Bloch 2006 (still rejected: opinion, no
    evidence beyond the cards), automatic complexity metrics 2009 (still rejected,
    now backed by the UAX check), linguistic antipatterns 2018 (still rejected),
    EDAssistant (still rejected), Scheller and Kühn (priority lowered). Done.
  - No single group dominates without a stated reason: the CMU/Robillard line still
    carries the human API-usability evidence, because the industrial line (Google's
    reviews and governance, `missing.md` #11-12) and the mappings (Rauf 2019, Grill
    2012) are closed to scripts. The bias is now offset, not removed: agent users
    (Orlanski), tooling (UAX), notebooks (Charting EDA) and ecosystem studies (Bogart,
    Ochoa) come from other groups. Stated.
- Frontier not expanded (in `queue.md`): B2, Kery 2018, Lau 2020, Wang 2020 (deprecated
  Python APIs), Lamothe 2021 (API evolution review), the notebook SLR of 2025, typing
  and documentation studies (Endrikat 2014), concept-annotated examples (T13), Green and
  Petre's cognitive dimensions, Ko 2004. None blocks a decision in § 3.
- Partial reads that still carry a takeaway: `staudt-2016-networkit` (T18, only as a
  precedent), `clig-2026` (T6; the takeaway rests on the code), `rust-api-guidelines-2026`
  (T11's checklist part), `wootton-2024-chartingeda` (T16, supporting). The other
  partial cards (angriman, chattopadhyay, dave, harris, jangda, lee, murphy, palkar,
  petersohn, piccioni, raasveldt, stylos-2007 ×2) support "unchanged" statements, not
  changes.
