# r12-interfaces: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## angriman-2022-networkit

```yaml
title: "Algorithms for Large-Scale Network Analysis and the NetworKit Toolkit"
authors: Eugenio Angriman, Alexander van der Grinten, Michael Hamann, Henning Meyerhenke, Manuel Penschuck
year: 2022
venue: Algorithms for Big Data, LNCS 13201 (Springer), 3-20
doi: 10.1007/978-3-031-21534-6_1
arxiv: 2209.13355
fulltext: https://arxiv.org/pdf/2209.13355
local: /home/tux/graphlab/papers/r12-interfaces/2022-angriman-networkit.pdf sha256:beeb86d33a9e289cb3ef3154c25837d45b2d1a6b8665730b60dd50d057bc0d28
read: partial
read_parts: [§1, §2.1-2.2, §6, §7]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2209.13355
cites: [staudt-2016-networkit]
cited_by: []
```

**Problem and contract.** An overview of NetworKit eight years on: design, ecosystem and
the research added (centrality, communities, sparsification, drawing). Read for the
interface and project parts only.

**How it works.** Python modules over an independently usable C++ core, joined by Cython
(§2.1). Dynamic adjacency arrays instead of CSR, chosen for updates (§2.1). More than
140,000 lines (§2.2). API breaks are preceded by a deprecation period of at least one
major release; two major releases a year; packages for brew, Conda, pip and Spack (§2.2).
The profiling module and a Gephi bridge are the visual outputs (§6).

**Results, with their conditions.** None for the interface.

**Limits.** Self-report.

**Takeaways for Everygraph.**
- A stated deprecation rule ("one major release") is what api-sketch § 2.10 promises for
  0.x ("a deprecation in a later 0.x release"). NetworKit shows the cost: a regular
  release cadence is needed for the rule to mean anything. Where: m8-08 versioning policy.
- NetworKit chose dynamic arrays for updates and pays memory for it; Everygraph's
  immutable, compressed graph is the opposite choice and must say why in its comparison
  page (`choices.md` E2).

**Safe claims and do-not-claim.** Safe: "NetworKit deprecates for at least one major
release before an API break". Do not cite it for performance.

**Citation leads.** Koch et al. (NetworKit vs distributed frameworks, ref. 46).

**Decision proposed.** monitor.

## antonov-2023-igraph

```yaml
title: "igraph enables fast and robust network analysis across programming languages"
authors: Michael Antonov, Gábor Csárdi, Szabolcs Horvát, Kirill Müller, Tamás Nepusz, Daniel Noom, Maëlle Salmon, Vincent Traag, Brooke Foucault Welles, Fabio Zanini
year: 2023
venue: arXiv preprint (cs.SI)
arxiv: 2311.10260
fulltext: https://arxiv.org/pdf/2311.10260
local: /home/tux/graphlab/papers/r12-interfaces/2023-antonov-igraph.pdf sha256:34eb776d04284a47db2362be45b189cc828eeb7b44b87f2fda0230751b4c9db8
code: https://github.com/igraph/python-igraph @ b2abfefeaa9a5eb1aeb9205ba76834f6ddd9151d (GPL-2.0); src/_igraph/igraphmodule.c:145-163, 1200-1202
read: full
read_parts: [all text, Fig. 1-3; code: interrupt and progress hooks, grep of Py_BEGIN_ALLOW_THREADS]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2311.10260
cites: []
cited_by: []
```

**Problem and contract.** Status report of igraph: a C core (about 1,100 user-facing
functions) with interfaces in Python (about 600 functions), R (about 750) and Mathematica.

**How it works.** One C core, thin per-language layers. 64-bit integers throughout (a
3.2 B-edge lattice built in 4 minutes on one core, Fig. 1; 512 GB machine). Python
interface: Jupyter support, plotting through Cairo, matplotlib and plotly, in-memory
conversion to and from NetworkX and graph-tool that keeps attributes, so a user can
"convert, call a function, convert back" (Fig. 3). Testing: CI on three OSes with address
sanitizers, 85% coverage of the C core, pixel tests of plots. In the code (not the
paper): the C core calls an interruption hook that runs `PyErr_CheckSignals()`, and a
progress hook that calls a Python handler; an exception in the handler interrupts the
computation (igraphmodule.c:145-163). The Python module never releases the GIL (no
`Py_BEGIN_ALLOW_THREADS` in src/_igraph).

**Results, with their conditions.** Download counts and line counts only (methods
paragraph). No usability study.

**Limits.** Self-report. Static numbered arrays, weak for dynamic graphs (Discussion).
Holding the GIL blocks other Python threads during a long call.

**Takeaways for Everygraph.**
- Converters both ways (to and from NetworkX, graph-tool) are what users of a big-graph
  library expect; Everygraph plans only the outbound direction plus readers
  (`m6-05-import-export`). An inbound `eg.from_networkx(G)` for small graphs costs little
  and removes a dead end; the size guard applies the other way. Where: m6-05 scope. Test:
  round trip of the oracle graphs with attributes.
- The progress-callback-raises-to-stop rule is the same as api-sketch § 2.9; igraph has
  shipped it for years, a sign it is workable.
- Releasing the GIL (Everygraph, D19) is an advantage over igraph and rustworkx that the
  comparison page can state.

**Safe claims and do-not-claim.** Safe: "igraph's Python interface converts to and from
NetworkX and graph-tool with attributes". Do not cite the paper's scalability figure as
an analysis benchmark: it measures graph construction only.

**Citation leads.** IGraph/M (Horvát 2023); Traag's leidenalg; the igraph governance
documents.

**Decision proposed.** experiment (an inbound converter in m6-05), otherwise monitor.

## arrow-pycapsule-2026

```yaml
title: "The Arrow PyCapsule Interface, and the libraries built on it (pyo3-arrow/arro3, narwhals)"
authors: Apache Arrow developers; Kyle Barron (arro3, pyo3-arrow); narwhals developers
year: 2026
venue: specification (Arrow documentation) and software
fulltext: https://arrow.apache.org/docs/format/CDataInterface/PyCapsuleInterface.html
code: arro3 @ d10965717f358fe7b034be54447c8cb604d4092d (Apache-2.0 OR MIT; pyo3-arrow/README.md, pyo3-arrow/src/ffi/to_python/utils.rs:67-95, pyo3-arrow/src/array_reader.rs:154-166); narwhals @ 9b7dad9284d5ac855e9e56d0a1f5d9d16b67fd0e (MIT; src/narwhals/functions.py:442-470); Everygraph crates/everygraph-py/python/everygraph/_table.py:92-106
read: full
read_parts: [the specification's full reStructuredText source (apache/arrow main, docs/source/format/CDataInterface/PyCapsuleInterface.rst, local /home/tux/graphlab/scratch/r12/dl2/), read 2026-11-30; the code lines listed]
retrieved: 2026-11-30
area: r12-interfaces
record: none (specification and software)
cites: []
cited_by: []
```

**Problem and contract.** A Python-level protocol for handing Arrow data between
libraries through the Arrow C data and C stream interfaces, with no dependency on
pyarrow. Basis of ADR 0019.

**How it works.** Producers implement `__arrow_c_schema__`, `__arrow_c_array__`,
`__arrow_c_stream__` (and device variants), returning PyCapsules named
`arrow_schema`, `arrow_array`, `arrow_array_stream`. `requested_schema` is best effort
for choosing among representations of the same data; an incompatible request (other
fields) "should raise". Capsules carry a destructor that calls `release` if the data was
not moved; each capsule "can only be consumed once". No general no-copy rule for CPU
data. Ecosystem: `pyo3-arrow` is a crate that converts PyO3 arguments and results through
the protocol, and casts when a consumer requests another schema (utils.rs:67-95);
narwhals builds a dataframe of any backend from any object with `__arrow_c_stream__`
(`nw.from_arrow(obj, backend="polars")`, functions.py:442-470).

**Results, with their conditions.** None measured here; the lab's zero-copy result is in
ADR 0019 (FINDINGS § F2).

**Limits.** Fetch-tool summary of the page; the page lists no implementers.

**Takeaways for Everygraph.**
- Everygraph's `Table.__arrow_c_stream__` ignores `requested_schema`
  (_table.py:105-106). That is allowed, but a request with incompatible fields should
  raise, and honouring cheap requests (for example `string_view` instead of `utf8` for
  the identifier column, which Polars stores as views) can avoid a conversion in the
  consumer. Where: m6-03. Cost: small. Test: Polars and DuckDB import with and without the
  request; buffer-address test for numeric columns stays.
- For the import direction (`eg.read(table)`, #83/#95) `pyo3-arrow` already implements
  capsule import with ownership handling; using it instead of hand-written FFI reduces
  `unsafe`-adjacent code in a product crate. Cost: one dependency on the same arrow
  version. Alternative: keep the hand-written export (40 lines, measured) and write
  import by hand too. Decide in m6-03 by lines of code and audit burden.
- narwhals turns "any Arrow stream" into any dataframe library; Everygraph tables are
  usable there without extra code, which the docs can say (pandas, Polars, DuckDB,
  PyArrow, Modin, cuDF via one protocol).

**Safe claims and do-not-claim.** Safe: "the Arrow PyCapsule interface lets libraries
exchange Arrow data without depending on pyarrow". Do not claim every consumer imports
without a copy: strings may be converted.

**Citation leads.** Arrow C stream interface; nanoarrow; DuckDB's and Polars' capsule
importers; the dataframe interchange protocol (superseded in practice).

**Decision proposed.** adopt (honour or reject `requested_schema`; consider pyo3-arrow
for import).

## bogart-2016-breakapi

```yaml
title: "How to Break an API: Cost Negotiation and Community Values in Three Software Ecosystems"
authors: Christopher Bogart, Christian Kästner, James Herbsleb, Ferdian Thung
year: 2016
venue: FSE 2016
doi: 10.1145/2950290.2950325
fulltext: https://www.cs.cmu.edu/~ckaestne/pdf/fse16.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2016-bogart-breakapi.pdf sha256:71fca3f6cb419798c3aacc451f9c2f3316a355e8aa0c450f10dbd0dad65c0cad
read: full
read_parts: [all sections: abstract, §1, §2 state of the art, §3 methods and validity check, §4 case overview, §5 planning changes, §6 coping with upstream change, §7 choices and politics, §8; §2, §4-6 completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/2950290.2950325 (seed resolution)
cites: []
cited_by: [ochoa-2022-breaking]
```

**Problem and contract.** Who pays for a breaking change, and how do ecosystems decide?
Multiple case study of Eclipse, R/CRAN and Node.js/npm; 28 developer interviews plus
policy documents.

**Results, with their conditions.** The ecosystems differ by values: Eclipse values
stability (API Tools checks every change against the version number), CRAN values
timely access to current research (packages must work with the newest versions of their
dependencies; maintainers fix downstream), npm values ease for developers (semver,
breaking changes cheap). Tools enforce policies or lower their cost; most developers
did not know alternatives. Recommendation: make community values and their trade-offs
explicit.

Details from the full read. §2: the paper counts changes of behaviour and performance
as breaking, not only signatures; Decan et al. found about 1 in 20 CRAN updates
incompatible, causing 41% of errors in dependent releases. §5.1: the most frequent
trigger of breaking changes was technical debt (names, object models), then efficiency
and bug fixes; users who depend on buggy behaviour turn fixes into breaks. One R
maintainer (R4) worried that improved methods change results and harm reproducible
research. §5.2: mitigations are deprecation, parallel releases, and a **façade split**:
a simple stable API for most users beside a detailed changing API for experts (E5).
§6: most developers monitor upstream reactively, through CI and notifications; CRAN runs
every downstream package's tests before accepting an upstream release. §7: in Eclipse,
breaking changes were sometimes shipped without a major version bump to spare
downstream churn: policy and practice diverge.

**Limits.** Interviews (28, validated by 6 respondents); three ecosystems; 2016.

**Takeaways for Everygraph.**
- Everygraph ships into three ecosystems at once (PyPI, crates.io, npm for the viewer)
  with different habits. api-sketch § 2.10 already states what is stable in 0.1 and what
  is not; the paper says to state the value behind it too (stability of names and file
  formats over speed of change, or the reverse), once, in the docs and the release
  policy of m8-08.
- An automated compatibility check is what makes a stability value affordable (Eclipse
  API Tools). The equivalents: `cargo semver-checks` for crates, a golden test of the
  Python public names and signatures (a stub diff), and the JSON schemas' compatibility
  rules (ux-contract § 3.6). Where: m8-08. Cost: CI jobs. Test: a deliberate rename
  fails CI.

- Full-read additions. (1) The façade split is api-sketch's stable/‡ split; the paper
  supports marking it in code, not only in docs (T11's runtime marker). (2) Behaviour
  and performance changes are breaking for users: Everygraph's "results not identical
  across versions" (§ 2.10) needs to be said in release notes per change, with the
  `reveal=` fields that changed, because scientific users read changed numbers as
  breaks (R4). (3) CRAN's reverse-dependency check is the model for testing an
  `nx-everygraph` backend against downstream suites (T2), and the paper shows
  ecosystems that run it accept the cost.

**Safe claims and do-not-claim.** Safe: "ecosystems allocate the cost of breaking changes
differently, according to stated values (28 interviews)". Do not rank ecosystems.

**Follow-up read.** Bogart et al., "When and how to make breaking changes: policies and
practices in 18 open source software ecosystems" (TOSEM 2021; local
/home/tux/graphlab/papers/r12-interfaces/2021-bogart-breakingchanges.pdf; read: abstract
and §1): all 18 ecosystems share stability and compatibility as values but differ in
others, and support them in diverse ways.

**Citation leads.**
Raemaekers et al. on Maven; Decan and Mens on semver adoption.

**Decision proposed.** adopt (state the stability value; automate the API diff in CI).

## bonald-2020-sknetwork

```yaml
title: "Scikit-network: Graph Analysis in Python"
authors: Thomas Bonald, Nathan de Lara, Quentin Lutz, Bertrand Charpentier
year: 2020
venue: Journal of Machine Learning Research (2020; arXiv 2009.07660)
arxiv: 2009.07660
fulltext: https://arxiv.org/pdf/2009.07660
local: /home/tux/graphlab/papers/r12-interfaces/2020-bonald-sknetwork.pdf sha256:c58c76a4638e57e414644d3159758bf242295e0f450e42c742f29e6873fb89a0
code: https://github.com/sknetwork-team/scikit-network @ f8f9dfcde8339e6f4562c6553509bf6e01076865 (BSD); sknetwork/base.py:10-65, sknetwork/ranking/pagerank.py:19-74
read: full
read_parts: [§1-5, Tables 1-3]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2009.07660
cites: [buitinck-2013-sklearn]
cited_by: []
```

**Problem and contract.** A graph library with the scikit-learn API: the graph is a SciPy
CSR adjacency matrix, algorithms are estimator classes with `fit`, `predict`,
`transform`, results are NumPy arrays.

**How it works.** No graph class at all: the input is a sparse matrix (§1). Modules by
task: data, clustering, hierarchy, embedding, ranking, classification, connectivity,
visualization (SVG) (§2). Dependencies limited to NumPy and SciPy; Cython and wheels by
cibuildwheel (§3-4). "The number of object types is kept to a minimum" (§3). In the code,
`PageRank().fit(adjacency)` stores `values_` (pagerank.py:71).

**Results, with their conditions.** Orkut (3.07 M nodes, 117 M edges), Threadripper
1950X, 32 GB: PageRank 48 s (100 iterations) vs 45 s graph-tool and 236 s igraph; load
memory 1.2 GB vs 10.4 GB graph-tool and 17.8 GB igraph; NetworkX ran out of memory
(Tables 2-3). Thread counts are not stated; iGraph's iterations differ.

**Limits.** No node identifiers: users map labels to row numbers themselves. In memory
only. The comparison does not fix threads or tolerance.

**Takeaways for Everygraph.**
- A graph library can work with no graph class and only the ecosystem's matrix type.
  The cost is that identifiers are the user's problem, which Everygraph's choice 5 (own
  ids in results) avoids. Keep `eg.from_scipy` (#84) and `to_scipy` as the bridge to
  this style. Where: m6-04, m6-05.
- CSR in SciPy is a much smaller footprint than object graphs: confirms that Python-side
  object graphs (NetworkX) are the memory wall our users hit.

**Safe claims and do-not-claim.** Safe: "scikit-network applies the scikit-learn
estimator API to graphs held as SciPy CSR matrices". Do not reuse Table 2 as a speed
ranking: threads and iterations differ.

**Citation leads.** Lutz's thesis; sknetwork's GNN module.

**Decision proposed.** monitor.

## buitinck-2013-sklearn

```yaml
title: "API design for machine learning software: experiences from the scikit-learn project"
authors: Lars Buitinck, Gilles Louppe, Mathieu Blondel, Fabian Pedregosa, Andreas C. Müller, Olivier Grisel, Vlad Niculae, Peter Prettenhofer, Alexandre Gramfort, Jaques Grobler, Robert Layton, Jake VanderPlas, Arnaud Joly, Brian Holt, Gaël Varoquaux
year: 2013
venue: ECML PKDD Workshop on Languages for Data Mining and Machine Learning
arxiv: 1309.0238
fulltext: https://arxiv.org/pdf/1309.0238
local: /home/tux/graphlab/papers/r12-interfaces/2013-buitinck-sklearn-api.pdf sha256:f22a7040cb0846330393f429dd8fffb1c94f2aaa8e6e1a05b06644f24c636940
read: full
read_parts: [§1-7]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:1309.0238
cites: []
cited_by: [bonald-2020-sknetwork]
```

**Problem and contract.** The design rules of the scikit-learn API, written by its
maintainers. It is a design report, not a study with users.

**How it works.** Five principles (§2.1): consistency (few methods, the same on every
object), inspection (parameters and learned values are public attributes), no
proliferation of classes (data stay NumPy arrays or SciPy sparse matrices), composition,
and sensible defaults. The public interface works on batches, never one sample per call,
because per-call overhead would tie the library to a slow implementation (§2.2). An
estimator's constructor only stores parameters; `fit` does the work and returns `self`
(§2.3). Extension is by duck typing: a third-party object that follows the conventions
plugs into pipelines without inheriting a class (§3.4). "A library, not a framework"
(§3.4). Few required dependencies (§4).

**Results, with their conditions.** No measurements of usability. Adoption figures of 2013
only (§1).

**Limits.** Self-report by the designers. The estimator/model fusion is defended on taste
and maintenance cost, not on a study (§2.3). Model persistence was unsolved (§6).

**Takeaways for Everygraph.**
- The batch rule (§2.2) is the same rule as api-sketch constraint 1 ("nothing takes or
  returns one node at a time"). It is a recognised design principle, not only our lab's
  finding. Where: `docs/api-sketch.md` intro. Cost: none.
- "Non-proliferation of classes": scikit-learn keeps data in the ecosystem's types. Our
  equivalent is returning Arrow tables instead of custom containers; the api-sketch already
  does it, but has ten object kinds (§3). Each kind should earn its place. Cheapest test:
  count the object kinds the ten stories really need.
- Duck-typed extension is the reason third parties can add estimators. Everygraph has no
  public extension point for algorithms in Python (api-sketch § 8: none planned). Monitor.
- Parameters as public, inspectable values: our `Table.meta["parameters"]` plays this role.

**Safe claims and do-not-claim.** Safe: "scikit-learn's designers argue for batch-only
public interfaces and few object kinds". Do not claim that the paper measured usability.

**Citation leads.** Pedregosa 2011 (JMLR); Gensim's iterator style (§5) as the
streaming alternative; later sklearn SLEPs on the array API dispatch.

**Decision proposed.** adopt (as supporting rationale for constraints already in the
api-sketch); no change.

## chattopadhyay-2020-notebooks

```yaml
title: "What's Wrong with Computational Notebooks? Pain Points, Needs, and Design Opportunities"
authors: Souti Chattopadhyay, Ishita Prasad, Austin Z. Henley, Anita Sarma, Titus Barik
year: 2020
venue: CHI 2020, 1-12
doi: 10.1145/3313831.3376729
fulltext: https://austinhenley.com/pubs/Chattopadhyay2020CHI_NotebookPainpoints.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2020-chattopadhyay-notebooks.pdf sha256:c269fe918c555ab50cc305cb2c990829e67dc1dcb02b58d561e76ff93f74efde
read: partial
read_parts: [abstract, introduction, method (field study, interviews, survey), pain points Setup and Reliability, Table 2, survey importance ranking (Fig.), design opportunity "Long-running computations"]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/3313831.3376729 (from the search; confirm in references.bib)
cites: []
cited_by: []
```

**Problem and contract.** What hinders data scientists who work in notebooks? Field
observations, semi-structured interviews (n = 20) and a confirmatory survey (n = 156;
98% Python, 84% Jupyter) at Microsoft and elsewhere.

**Results, with their conditions.** Nine pain points across the workflow (Table 2):
setup (loading data is a "tortuous, multi-step" process), explore and analyze (feedback
latency, kernel restarts), manage code, reliability, archival, security, share and
collaborate, reproduce and reuse, notebooks as products. Reliability: "the kernel dies"
with large data; a crash or disconnect mid-operation can leave data half-written with "no
transparency in terms of understanding how the process is being executed on the
kernel"; the easiest fix is often to rerun everything. Survey: loading and processing
data, exploring, visualizing and debugging rated most important (median 5);
long-running tasks median 4. Design opportunity: support long computations as a
first-class goal, including aborting a long cell and reverting to a safe state.

**Limits.** Self-report; one large company dominates the sample; 2019 tools.

**Takeaways for Everygraph.**
- Kernel death on large data and half-written state are exactly what Everygraph's
  budget refusal, phase checkpoints and never-half-written files address (ux-contract
  § 3, § 5; api-sketch story 9). This study is the user-side evidence that these
  features answer real notebook pain, useful for the docs and the paper (m8-07).
- "No transparency in how the process is executed" supports the plan card and the
  progress card in notebooks (ux-contract § 7).
- Loading data is the first pain: `eg.read` printing what it understood (story 1)
  targets it. A tested recipe for reading from a database or cloud store through
  DuckDB or Polars into `eg.read(table)` would close the loop (m7-06 has "SQL-shaped
  ingest"). Monitor.

**Safe claims and do-not-claim.** Safe: "data scientists report kernel crashes with
large data and inconsistent state after interrupted operations as notebook pain points
(n = 20 interviews, n = 156 survey)". Do not claim Everygraph fixes notebook
reliability in general.

**Citation leads.** Kery et al. 2018 (The story in the notebook); Rule et al. 2018;
Lau et al. 2020 (design space of notebooks, 60 systems); Head et al. 2019 (code
gathering).

**Decision proposed.** adopt (evidence for docs and the paper).

## clig-2026

```yaml
title: "Command Line Interface Guidelines (clig.dev), with git's porcelain output contract"
authors: Aanand Prasad, Ben Firshman, Carl Tashian, Eva Parish (clig.dev); Git project (git-status documentation)
year: 2026
venue: online guidelines and documentation
fulltext: https://clig.dev/ ; https://git-scm.com/docs/git-status
read: partial
read_parts: [clig.dev Markdown source (cli-guidelines/cli-guidelines main, content/_index.md, local /home/tux/graphlab/scratch/r12/dl2/clig.md) re-read 2026-11-30 for Output, Errors, Future-proofing, Signals; Arguments and flags, Interactivity, Subcommands, Robustness through the earlier WebFetch summary; Philosophy, Help, Documentation, Configuration, Environment variables, Naming, Distribution, Analytics not read; git-status --porcelain, v1/v2 and -z (WebFetch quotes)]
retrieved: 2026-11-30
area: r12-interfaces
record: none (guidelines)
cites: [ripgrep-2026, gdal-2026-cli]
cited_by: []
```

**Problem and contract.** Practitioner guidelines for command lines, and git's way of
promising stable machine output.

**How it works.** clig.dev: primary output and machine output on stdout, messages on
stderr; `--json` for structured output, `--plain` for one record per line; no animation
when stdout is not a terminal; colour off for non-TTY, `NO_COLOR`, `TERM=dumb`,
`--no-color`; standard flags (`-o/--output`, `-n/--dry-run`, `-f/--force`, `-q/--quiet`,
`-h/--help` only for help, `--no-input`); never require a prompt; "print something in
<100 ms", show progress, make reruns resume, be crash-only; on Ctrl-C "exit as soon as
possible", and say what a second Ctrl-C does when cleanup is slow; keep changes
additive and warn before non-additive ones; "changing output for humans is usually OK"
if scripts use `--plain`/`--json`. Git: `--porcelain` output "will remain stable across
Git versions and regardless of user configuration", versioned (`--porcelain=v2`, whose
parsers "should ignore headers they don't recognize"), and `-z` ends entries with NUL
with no quoting.

**Results, with their conditions.** Guidelines; no measurements.

**Limits.** Opinion distilled from practice.

**Takeaways for Everygraph.** Comparison with api-sketch § 5 and ux-contract § 2, § 6.4:
- Agrees: stdout/stderr split (S-1), one JSON document (S-2), automatic piped form, no
  prompts and no `--yes`, `NO_COLOR` and `TERM=dumb` (ux-contract § 2.2), resume by
  rerunning (story 9), stable JSON under a `schema` number like git's versioned
  porcelain.
- **Gap 1, piped TSV escaping.** The piped form joins cells with tabs and ends rows with
  newlines without escaping (crates/everygraph-cli/src/table.rs:295-325, 365-400); a text
  identifier that contains a tab or a newline (possible with `ids="string"` or Parquet
  input) makes the output ambiguous, and an empty string and a null both print as empty.
  git solves this with `-z` and quoting rules. Where: api-sketch § 5.3 (state an escaping
  rule, for example backslash escapes as in PostgreSQL's text format, or refuse such ids
  in piped form and point to `--out`). Cost: small. Test: a golden test with a tab and a
  newline inside an identifier.
- Second Ctrl-C: ux-contract C-5 ends the process at once with no message, a hard stop,
  and the Python module implements it (crates/everygraph-py/src/run.rs:91-99). Agrees
  with clig.dev, which also asks to *say* what a second Ctrl-C will do; the stop block
  could carry that line while tidying takes long. Minor.
- Departures, accepted: verb-noun shape (clig.dev finds noun-verb more common; GDAL chose
  it); no `-n` short form for `--dry-run` (DECISIONS "Short options" keeps three short
  options only); no `--quiet` (`cli.md` Choice 2).

**Safe claims and do-not-claim.** Safe: "clig.dev recommends saying what a second Ctrl-C
does". Do not present clig.dev as a standard.

**Citation leads.** POSIX Utility Syntax Guidelines; GNU Coding Standards (--help,
--version); sysexits.h; Sampath et al. 2021 on CLI accessibility (r10).

**Decision proposed.** adopt (fix the escaping gap in the contract before the CLI freezes).

## dave-2016-graphframes

```yaml
title: "GraphFrames: An Integrated API for Mixing Graph and Relational Queries"
authors: Ankur Dave, Alekh Jindal, Li Erran Li, Reynold Xin, Joseph Gonzalez, Matei Zaharia
year: 2016
venue: GRADES 2016 (SIGMOD workshop), article 2
doi: 10.1145/2960414.2960416
fulltext: https://people.eecs.berkeley.edu/~matei/papers/2016/grades_graphframes.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2016-dave-graphframes.pdf sha256:7ca77fd2e961d6b37558eea079044ea5f770dd8971d54cabd0eb5346e0ab079d
read: partial
read_parts: [abstract, §1, §2.1-2.3 (API, tabular views, pattern view, view creation), Listing 1]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/2960414.2960416 (DOI also in r6's seed list; confirm in references.bib)
cites: []
cited_by: []
```

**Problem and contract.** A graph API on dataframes: a `GraphFrame(vertices, edges)` of
two Spark DataFrames, with graph algorithms, pattern matching and relational queries in
one optimized plan.

**How it works.** Four tabular views of a graph: `vertices`, `edges`, `triplets` and a
pattern view (`gf.pattern("(x:User)->(p:Product)<-(y:User)")`) (§2.2). Every view is a
DataFrame, so filters, joins and aggregations compose with graph operations; the
optimizer pushes filters into pattern search. Users can register materialized views
(`createView`) that the join planner reuses (§2.3, Fig. 1).

**Results, with their conditions.** Reported speed-ups from view reuse in interactive
queries (not re-read in detail here).

**Limits.** Distributed Spark context; graph algorithms as joins are slow for iterative
kernels compared with CSR engines.

**Takeaways for Everygraph.**
- The dataframe-native graph API is the alternative to Everygraph's object model: the
  graph *is* two tables. Everygraph is half-way: results and `g.nodes()`/`g.edges()` are
  Arrow tables, while filters are short text (Choice 9) and views are definitions. The
  GraphFrames design argues for letting a view be defined by a table the user filtered in
  Polars or DuckDB (`g.subgraph(table)`, already allowed for node sets) and, later, edge
  filters by a table of pairs. Monitor for 0.2.
- Registered materialized views are the user-visible form of the planner's "mask or
  materialize" choice (D10). Everygraph keeps that choice internal; no change.
- graphframes-rs (r6 card `sinchenko-2026-graphframes-rs`) carries the idea to
  DataFusion in Rust.

**Safe claims and do-not-claim.** Safe: "GraphFrames exposes a graph as vertex, edge,
triplet and pattern DataFrames and optimizes across graph and relational operators". Do
not cite its performance against single-machine engines.

**Citation leads.** GraphX (OSDI 2014); Vertexica; graphframes-rs.

**Decision proposed.** monitor.

## duckdb-cli-2026

```yaml
title: "DuckDB command line: output modes, interruption, and an 'agent mode' for AI coding agents (code)"
authors: DuckDB developers
year: 2026
venue: software (DuckDB HEAD, tools/shell)
code: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67 (MIT); tools/shell/shell.cpp:335, 351-371, 695-730, 825-826, 1817-1853, 3405-3535; tools/shell/shell_command_line_option.cpp:351, 366
read: code
read_parts: [the lines above]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
```

**Problem and contract.** How the most used analytical command line renders results for
people, programs and, since November 2026, AI coding agents.

**How it works.**
- Output modes chosen by flag or `.mode`: `duckbox` (default on a terminal: boxed,
  middle rows elided), `csv`, `json`, `jsonlines`, `markdown`, `table`, `box`, `line`,
  `html`, `latex`, `insert`, … (shell.cpp:695-730, 1817-1853).
- Interruption: SIGINT stops the running query and printing stops "after seeing an
  interrupt" (shell.cpp:351-371).
- **Agent mode** (shell.cpp:3405-3535, file last changed 2026-11-26). Detected when
  stdout is not a terminal, no output-mode flag was given, and one of the environment
  markers agents set is present (`AI_AGENT`, `AGENT`, `CLAUDECODE`, `CODEX_*`,
  `CURSOR_AGENT`, `GEMINI_CLI`, `COPILOT_*`); `-agent`/`-no-agent` and `DUCKDB_AGENT_MODE`
  override. It switches to compact markdown tables capped at 1,000 rows / 10,000 bytes /
  500 characters per cell, **"capped, but loudly"**: first and last rows plus a footer with
  the total row count and, when the whole result was read, an order-independent hash;
  errors as JSON on stderr; for queries estimated to read over 1 M rows, an estimate
  line and progress lines on stderr. One line on startup says the mode is on, why, and
  how to turn it off. The code comment gives the reason: "A silent cut (the duckbox's
  dotted middle) is what a reader that cannot ask for more acts on as if it were the
  whole result."

**Results, with their conditions.** None measured.

**Limits.** New and unreleased at the commit read; no evidence yet that agents do better.

**Takeaways for Everygraph.**
- Everygraph's piped form prints every row (api-sketch § 5.3): `everygraph run pagerank
  big.eg | …` in an agent's shell would pour 212 M rows into its context. The
  agent-driven dogfood passes and usability sessions that the project relies on
  (`design/DECISIONS.md`, "Usability, accessibility and hardware checks") are exactly
  this reader. Options: (a) document `--json` (already bounded: first rows,
  `rows_total`, `stored_in`) as the agent interface; (b) adopt DuckDB's detection and
  print a loud, bounded table with the total and where the rest is. Where: m8-12 and
  ux-contract § 2.2 (a fifth rendering). Cost: small for (a), moderate for (b) plus
  golden tests. Test: an agent session that answers a question from a 1 M-row result.
- An order-independent hash in the footer matches Everygraph's result hash (#54) and
  determinism promise; printing it lets a reader confirm two runs agree.
- "Capped, but loudly" is the same principle as api-sketch § 2.5 (results cut short are
  marked in the result itself).

**Safe claims and do-not-claim.** Safe: "DuckDB's CLI detects AI coding agents through
environment variables and caps its output loudly (code, 2026-11)". Do not claim it helps
agents; not measured.

**Citation leads.** r10-users (agents as users); the AGENT/AI_AGENT environment
convention.

**Decision proposed.** experiment (an agent rendering or documented `--json` path, tested
in the next agent-driven dogfood pass).

## duckdb-python-2026

```yaml
title: "DuckDB Python client: interruption, progress in terminals and notebooks, configuration, errors (code)"
authors: DuckDB developers
year: 2026
venue: software (duckdb 2.0.1)
code: https://github.com/duckdb/duckdb-python @ 83f37e97e1b1f514759e954f463347af35988878 (MIT)
read: code
read_parts: [src/pyconnection.cpp:218-245, 700-711, 1213-1216, 1549-1575; src/engine/result.cpp:50-80, 190-210; src/jupyter/jupyter_progress_bar_display.cpp:1-20; _duckdb-stubs/__init__.pyi:160-175, 317-326, 520-600]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
```

**Problem and contract.** How DuckDB's Python client runs long queries from Python:
interruption, progress, configuration and errors. r11 owns DuckDB's memory and extension
architecture (`duckdb-2026-tempmem`, `duckdb-2026-extensions`).

**How it works.**
- **Driving and interruption.** The Python thread drives execution itself:
  `ExecuteTask()` in a loop with the GIL released, and between tasks a check that takes
  the GIL and calls `PyErr_CheckSignals()`, throwing "Query interrupted"
  (result.cpp:50-66, 190-206; pyconnection.cpp:705-710). Fetching rows uses the same
  check. `con.interrupt()` cancels from another thread (pyconnection.cpp:1213).
  `query_progress()` polls the percentage.
- **Progress.** On import it detects IPython with an `IPKernelApp` config (Jupyter) or an
  interactive shell (pyconnection.cpp:218-242). In Jupyter it renders an ipywidgets
  `FloatProgress` bar; when ipywidgets is missing it disables the bar and records the
  reason ("required package 'ipywidgets' is missing…") (1549-1572). Interactive sessions
  get the progress bar on by default; scripts do not.
- **Configuration.** Memory, threads and temporary directory are settings of the
  connection (`duckdb.connect(config={"memory_limit": …})` or `SET`), not per-call
  arguments.
- **Errors.** The PEP 249 (DB-API) hierarchy: `Error` → `DatabaseError` →
  `ProgrammingError`, `OperationalError`, `DataError`, … with DuckDB classes beneath
  (`OutOfMemoryException(OperationalError)`, `InterruptException(DatabaseError)`,
  `InvalidInputException(ProgrammingError)`) (stubs 160-175, 524-597).

**Results, with their conditions.** None measured.

**Limits.** Read at the client repository; the core's scheduler not read here.

**Takeaways for Everygraph.**
- DuckDB uses the same interruption design as api-sketch § 2.9 (no handler; check
  Python's signals at task boundaries with the GIL taken briefly). A mature precedent;
  keep it. Interrupt from another thread (`con.interrupt()`) has no Everygraph
  equivalent: a notebook's "interrupt kernel" works, but a GUI or server thread can stop a
  call only indirectly, through a `progress` function that raises when a flag is set
  (api-sketch § 2.9), and only at progress events. A `Cancel` handle already exists in the Rust API (§ 4); exposing it in
  Python (`run = eg.Run(); g.pagerank(run=run); run.cancel()`, or a `cancel=` event)
  is small. Where: m6-01. Test: cancel from a second thread within one C-4 interval.
- Progress that adapts to the environment (terminal, Jupyter widget, script) and says why
  it is off is what ux-contract § 2.2 and § 7 specify; DuckDB's "dependency missing"
  reason string is a good pattern for the notebook card when the widget front end is not
  available.
- Session-level settings vs per-call `memory=`: Everygraph's per-call budget with
  inherited defaults is more precise; no change.

**Safe claims and do-not-claim.** Safe: "DuckDB's Python client checks Python signals
between execution tasks". Do not claim its progress percentages are accurate; not
assessed.

**Citation leads.** DuckDB progress bar implementation in the core; PEP 249.

**Decision proposed.** experiment (Python-side cancellation handle); adopt the rest as
confirmation.

## ellis-2007-factory

```yaml
title: "The Factory Pattern in API Design: A Usability Evaluation"
authors: Brian Ellis, Jeffrey Stylos, Brad Myers
year: 2007
venue: ICSE 2007, 302-312
doi: 10.1109/ICSE.2007.85
fulltext: https://www.cs.cmu.edu/~NatProg/papers/Ellis2007FactoryUsability.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2007-ellis-factory.pdf sha256:7b302fc88377185d1af9f9338f2840a450eb931802cd7a026ad5ff91194b6de9
read: full
read_parts: [all sections §1-8; §2-3 and §5.6-8 completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (DOI to confirm in references.bib)
cites: []
cited_by: [myers-2016-apiusability]
```

**Problem and contract.** Is creating objects through factories harder than through
constructors? Twelve participants, Java, randomized conditions.

**Results, with their conditions.** Factories took significantly more time (p = 0.005).
In the abstract "thingies" task the median time to construct with a factory was 7:10 vs
1:20 with a constructor (§5.3). All twelve wrote a constructor call when asked to sketch
the code first.

§6.1: every participant first tried a constructor. The compiler message "Cannot
instantiate the type SSLSocket" was "the single most frequently heard comment"; it made
participants think they had a wrong import or a typo, and the documentation phrase "Used
only by subclasses" sent six of twelve to write subclasses. The authors name the message
that would have helped ("the constructor SSLSocket() is protected"). §2.3 and §6: a
**class cluster** (the constructor picks a private subclass) keeps the factory's benefits
with a constructor's usability. §6.3: half the participants still *preferred* the factory
in the debriefing, including those who struggled most: stated preference did not follow
performance.

**Limits.** n = 12; abstract factories in Java, not module-level functions in Python.

**Takeaways for Everygraph.**
- `eg.read(...)`, `eg.open(...)`, `eg.from_edges(...)` are module functions, the pandas
  idiom (`pd.read_csv`), not abstract factories; the study does not speak against them.
  But users who try `eg.Graph("x.eg")` first (the constructor reflex this study shows)
  should get a helpful error that names `eg.open` and `eg.read`. Today `eg.Graph("x.eg")`
  fails with a `TypeError` about the missing keyword-only arguments `memory`, `threads`
  and `temp_dir` (crates/everygraph-py/python/everygraph/_graph.py:287-294), which names
  internals and no way forward. Where: m6-01. Cost:
  one `__init__` that raises with ways forward. Test: a golden message test.

- The full read sharpens the fix: the study's worst cost was a misleading error, not the
  factory itself. Two options, both cheap: (a) `Graph.__init__` raises an error that
  names `eg.open(path)` and `eg.read(path)`; (b) a class-cluster constructor,
  `eg.Graph(path)` dispatching to `eg.open`. (a) keeps one way to do each thing; (b)
  removes the error. Proposed: (a), because (b) adds a second spelling of `open` with
  its own keyword set.
- §6.3 warns against judging an API by asking users which design they prefer; a usability
  check of the Python API needs tasks, not opinion polls (for r10 and T12).

**Safe claims and do-not-claim.** Safe: "in a Java study (n = 12), factories slowed object
creation versus constructors". Do not claim Python module functions are factories in
this sense.

**Citation leads.** Calcite (Mooty et al. 2010) as a mitigation.

**Decision proposed.** experiment (a guiding `Graph.__init__` error).

## gdal-2026-cli

```yaml
title: "GDAL's unified command line (`gdal raster info`, `gdal vector convert`, pipelines): RFC 104 and documentation"
authors: Even Rouault and GDAL contributors
year: 2026
venue: software documentation (GDAL 3.11 and later; RFC 104)
fulltext: https://gdal.org/en/latest/development/rfc/rfc104_gdal_cli.html ; https://gdal.org/en/latest/programs/index.html ; https://gdal.org/en/latest/programs/gdal_syntax.html
read: full
read_parts: [RFC 104 full reStructuredText source (OSGeo/gdal master, doc/source/development/rfc/rfc104_gdal_cli.rst, local /home/tux/graphlab/scratch/r12/dl2/), read 2026-11-30: summary, motivation, CLI specification, implementation details (GDALAlgorithm, GDALAlgorithmArg, registry, C API, SWIG), scope, compatibility, testing; the per-command examples skimmed; programs index and syntax page through WebFetch summaries]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software documentation)
cites: []
cited_by: [clig-2026]
```

**Problem and contract.** GDAL's legacy tools (`gdalinfo`, `ogr2ogr`, `gdal_translate`…)
grew "inconsistent naming of utilities (underscore or not?), options and input/output
parameter" (RFC 104). GDAL 3.11 adds one front end, `gdal`, "provisionally" until frozen
in a later major release; the legacy tools stay.

**How it works.** `gdal <group> [<subgroup>] <action> [options] [positionals]`:
noun then verb (`gdal raster info`, `gdal vector convert`), plus top-level shortcuts
(`gdal info`, `gdal convert`). Reserved switches keep one meaning everywhere (`-i/--input`,
`-o/--output`, `--overwrite`, `-f/--of`, `--co`). `--progress` shows a bar. Pipelines chain
steps with `!` (`gdal vector pipeline read … ! reproject … ! write …`). `--json-usage`
prints a command's usage as JSON "for applications that generate graphical interfaces".
`--layer=?` lists possible values in any shell. Underneath, every command is a
`GDALAlgorithm` in a `GDALAlgorithmRegistry`; the C API and the SWIG (Python) bindings
map the same classes, and plugins can extend the registry (RFC 104).

**What the full RFC adds.** The motivation cites the GDAL user survey of Oct-Nov 2024:
"a significant proportion" of users use the CLI "and they suffer from inconsistencies"
(the survey itself is not in the RFC). `GDALAlgorithmArg` holds, per argument: long
name, one-letter short name, description, advertised aliases and **hidden aliases** for
old spellings and common typos ("srs" vs "crs"), a type, a help category (Common, Basic,
Advanced, Esoteric), a mutual-exclusion group, min and max counts, choices, a default,
and validation callbacks. `ValidateArguments()` runs both on CLI parsing and on
programmatic use, so the CLI and the API share one set of checks. `Run(progress, data)`
takes one progress callback for every front end. The C API exposes all of this,
including `GDALAlgorithmGetUsageAsJSON`; SWIG maps it to Python, and most tests run
through Python. The `gdal` binary is a ~50-line launcher. Cost signal: the first
candidate implementation was "already 10,000 new lines of code"; the author wrote the
parser by hand because extending argparser was harder. New commands were released as
experimental first, "before stabilizing command and option names".

**Results, with their conditions.** Not applicable.

**Limits.** The RFC is a design document; adoption and user effect are not measured.
The pipeline syntax page was not read.

**Takeaways for Everygraph.**
- GDAL's redesign is the strongest outside evidence for the approved shape of the
  Everygraph command (`cli.md` Choice 5: one command, subcommands, consistent options).
  GDAL chose noun-verb, Everygraph verb-noun (`run pagerank`); clig.dev accepts either if
  consistent. No change.
- **One registry for CLI, API and help.** GDAL derives the command line, the bindings
  and a JSON usage description from one algorithm registry. Everygraph writes each
  operation's names and options in the api-sketch, the `clap` structs, the Python
  wrappers and the planner separately. A single operation table (name, parameters with
  types and defaults, CLI spelling, cost declaration) from which `clap` arguments,
  Python signatures, `--help`, completions and a `--json-usage`-like description are
  generated is the extension point r11 asks about ("capability sheet the planner can
  read"). Where: r11 architecture note; m8-12; m6-01. Cost: medium, risk of a code
  generator. Test: adding one algorithm touches one file plus its kernel.
- The full read adds three concrete parts for T9: one validation function shared by the
  CLI and the API (Everygraph checks options in clap and again in Python); hidden aliases
  for renamed options (the cheap way to keep the CLI stable while names change before
  1.0); and the cost: GDAL's registry took about 10,000 lines at first. For Everygraph
  the table can be much smaller (one Rust `const` table of operations), but T9 stays
  "medium" and needs the duplication count of synthesis § 6 first.
- `--json-usage` style output would let the desktop shell (m9-06) and notebook
  widgets build forms without duplicating option lists.

**Safe claims and do-not-claim.** Safe: "GDAL 3.11 added a unified `gdal` command backed
by one algorithm registry, keeping the legacy tools". Do not claim users prefer it; no
study.

**Citation leads.** GDAL CLI migration guide; the 2025 "GDAL Command Line Interface
Modernization" webinar.

**Decision proposed.** experiment (one operation table driving CLI and Python), via r11.

## graphtool-2026-views

```yaml
title: "graph-tool's GraphView and property maps: filtered views, direction and reversal as views (code)"
authors: Tiago P. Peixoto
year: 2026
venue: software (graph-tool HEAD)
code: https://git.skewed.de/count0/graph-tool (mirror clone) @ 5ea62e6bce50e1c62b9c1a0bf3f078061c78f472 (LGPL-3.0); src/graph_tool/__init__.py:367, 1035, 4501-4545
read: code
read_parts: [src/graph_tool/__init__.py:4501-4545 (GraphView docstring and constructor), 367 (PropertyMap), 1035 (VertexPropertyMap), 2239-2275 (views in graph copy); grep of GILRelease in src/graph]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
```

**Problem and contract.** How the library with the most mature view model expresses
subgraphs. r6 holds the system-level card (`graph-tool-2026`); this one is about the API.

**How it works.** `GraphView(g, vfilt=, efilt=, directed=, reversed=)` shares the
underlying data; filters are boolean property maps or NumPy arrays (O(1) to create) or
Python predicates (O(V) or O(E) to evaluate); a view can change directedness or reverse
edges; views of views stack; property maps work on a graph and its views alike
(__init__.py:4501-4545). Mutating a view mutates the base graph. The C++ core releases
the GIL in 83 source files (grep of `GILRelease`).

**Results, with their conditions.** None.

**Limits.** No PyPI wheels (`pypi-wheels-2026`); in memory.

**Takeaways for Everygraph.**
- graph-tool lets a mask be given as a boolean array, which is exactly what a user holds
  after computing in NumPy or Polars ("nodes with pagerank above x"). Everygraph's views
  take text filters on stored columns, or node sets (`g.subgraph(table)`); a filter on a
  *computed* column is not specified (api-sketch § 7, "Filters over computed columns").
  `g.subgraph(t.filter(...))` covers nodes; an edge mask from a computed edge column has
  no path. Monitor for 0.2.
- Reversal and undirected projection as views (`reversed=True`, `directed=False`) match
  Everygraph's in-adjacency and projection, which the planner picks internally; graph-tool
  exposes them as user views. Not needed for 0.1.
- Mutation through views is the opposite of Everygraph's immutability; the view model
  works either way.

**Safe claims and do-not-claim.** Safe: "graph-tool views accept boolean property maps or
arrays as filters and are O(1) to create in that case". Do not claim its licence permits
reuse in Everygraph's permissive crates (LGPL-3.0).

**Citation leads.** graph-tool documentation, "Graph views".

**Decision proposed.** monitor.

## haas-2017-wasm

```yaml
title: "Bringing the Web up to Speed with WebAssembly"
authors: Andreas Haas, Andreas Rossberg, Derek L. Schuff, Ben L. Titzer, Michael Holman, Dan Gohman, Luke Wagner, Alon Zakai, J. F. Bastien
year: 2017
venue: PLDI 2017
doi: 10.1145/3062341.3062363
fulltext: https://people.mpi-sws.org/~rossberg/papers/Haas,%20Rossberg,%20Schuff,%20Titzer,%20Gohman,%20Wagner,%20Zakai,%20Bastien,%20Holman%20-%20Bringing%20the%20Web%20up%20to%20Speed%20with%20WebAssembly.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2017-haas-wasm.pdf sha256:622cc5863c002b338c6616e6b013cbe7fd6cf07063fb73073e5499ce084e8ce9
read: full
read_parts: [§1-2, §5 binary format, §6 embedding, §7 implementation, §8 measurements with Fig. 5-6, §9 related work, §10 future directions; §3-4 formal execution and validation rules skimmed; completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (seed resolution returned the SIGPLAN Notices twin 10.1145/3140587.3062363; the PLDI DOI is 10.1145/3062341.3062363)
cites: []
cited_by: [jangda-2019-notsofast]
```

**Problem and contract.** The design of WebAssembly: a portable, safe, fast low-level
target for the web, with a formal semantics.

**How it works.** One linear memory per module, in 64 KiB pages, grown explicitly; growth
can fail and returns -1 (§2.2). Addresses are 32-bit; every access is checked, cheaply
through virtual-memory guard regions on 64-bit hosts (§7). Determinism (§2.5): corner
cases of hardware (shifts, division by zero, conversions, alignment) are given one
semantics; three sources of non-determinism remain — NaN bit patterns (canonical NaNs
with a non-deterministic sign), resource exhaustion (`grow_memory` may fail) and host
functions; threads were not yet defined.

**Results, with their conditions.** §8 (two 12-core Xeons, Clang 3.8, Emscripten
1.37.3, 15 runs): on the PolyBenchC kernels, 7 benchmarks run within 10% of native and
"nearly all" within 2×; Wasm is 33.7% faster than asm.js; Wasm code is 85.3% of x86-64
size on average. These are small numeric kernels; Jangda et al. 2019 measured whole
programs later and found larger gaps (`jangda-2019-notsofast`). §7: validation runs at
75-150 MiB/s single-threaded; engines compile ahead of time in parallel (5-6× with 8
threads); compiled modules can be cached in IndexedDB, "an order of magnitude" faster
warm start. On 64-bit hosts the engines reserve 8 GiB of virtual address space per
memory to drop bounds checks.

**Limits.** Pre-threads, pre-SIMD, pre-memory64. The performance figures are the
designers' own, on kernels.

**Takeaways for Everygraph.**
- ADR 0014's determinism promise across platforms holds on wasm32 only if results never
  depend on NaN bits (sota-numerics R-rules already) and if a failed memory growth is
  handled as a refusal, not a crash. The browser tier's memory planner (#108) must treat
  `grow_memory` failure as "budget smaller than planned" and refuse with ways forward —
  the same contract as native `InsufficientBudget`. Where: m9-01 scope. Test: a wasm
  build in Node with a capped `--max-memory`.
- Explicit growth with failure maps cleanly onto Everygraph's memory accountant: the
  browser budget is the most the linear memory may grow to.

- Full-read addition: the browser tier's second load of a map should be fast if the
  compiled module is cached (IndexedDB, or the browser's own code cache for streamed
  compilation); m9-01 should measure cold and warm start separately. Do not quote the
  "within 10% of native" kernels as the expected speed of graph kernels: use Jangda 2019.

**Safe claims and do-not-claim.** Safe: "Wasm's only sources of non-determinism in its
2017 design were NaN payload bits, resource exhaustion and host calls". Do not extend
that to threaded Wasm or relaxed SIMD (non-deterministic by design).

**Citation leads.** Watt et al. (Weakening WebAssembly, OOPSLA 2019) on the threads
memory model; Wasm 3.0 deterministic profile; memory64 proposal.

**Decision proposed.** adopt (failed growth = refusal, in m9-01).

## harris-2020-numpy

```yaml
title: "Array programming with NumPy"
authors: Charles R. Harris, K. Jarrod Millman, Stéfan J. van der Walt, Ralf Gommers, Pauli Virtanen, David Cournapeau, et al.
year: 2020
venue: Nature 585
doi: 10.1038/s41586-020-2649-2
arxiv: 2006.10256
fulltext: https://arxiv.org/pdf/2006.10256
local: /home/tux/graphlab/papers/r12-interfaces/2020-harris-numpy.pdf sha256:c6705a2bad0a8b56e992009d1588dd6c7c2c4d657e253a11811dcee0315be791
read: partial
read_parts: [main text on interoperability and Fig. 3; Methods: community, NEPs, wheels build system, array function protocol, random number API]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2006.10256; doi:10.1038/s41586-020-2649-2
cites: []
cited_by: [meurer-2023-arrayapi]
```

**Problem and contract.** NumPy's design and governance, written for a general
audience, with methods on process and interoperability.

**How it works.** NumPy acts as an interoperability layer: the `__array_ufunc__` (1.13)
and `__array_function__` (1.17) protocols let a call such as `np.mean(dask_array)`
dispatch to the library that owns the argument (Fig. 3, Methods). Large changes go
through NEPs; NEP 29 sets a time-window support policy for Python and NumPy versions
shared across the ecosystem. Wheels are built by an automated CI pipeline so users need
no compiler. The legacy `RandomState` keeps a compatibility guarantee (same seed, same
values), which "has slowed progress"; the 1.17 `Generator` API separates bit generators
(PCG64 default, Philox, SFC64, MT19937) from distributions and drops that guarantee.

**Results, with their conditions.** Contributor and PR counts only.

**Limits.** Overview article.

**Takeaways for Everygraph.**
- Dispatch by the type of the argument (NumPy protocols, NetworkX's
  `__networkx_backend__`) is the established Python pattern for a library that wants to
  run its functions on another library's objects. It is what an `nx-everygraph` graph
  object would use (`networkx-dispatch-2026`).
- NumPy's lesson on random streams supports api-sketch § 2.10: Everygraph does not
  promise identical results across versions (the algorithm version is in the cache key).
  Keep that line; a cross-version promise would freeze kernels as `RandomState` froze
  NumPy.
- A published version-support window (NEP 29, now SPEC 0) tells users which Python
  versions a release supports; m6-02 should state Everygraph's policy (abi3 floor 3.10
  today) against SPEC 0. Cost: one paragraph.

**Safe claims and do-not-claim.** Safe: "NumPy found that a strict cross-version stream
guarantee slowed improvement of its random module". Do not claim NumPy promises
bit-identical results across versions in general.

**Citation leads.** NEP 18, NEP 47, SPEC 0; Meurer et al. 2023.

**Decision proposed.** adopt (state a version-support policy in m6-02; keep § 2.10).

## harrison-2007-progressbar

```yaml
title: "Rethinking the Progress Bar"
authors: Chris Harrison, Brian Amento, Stacey Kuznetsov, Robert Bell
year: 2007
venue: UIST 2007, 115-118
doi: 10.1145/1294211.1294231
fulltext: https://www.chrisharrison.net/projects/progressbars/ProgBarHarrison.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2007-harrison-progressbar.pdf sha256:2967eba85a8306b73b403a2ddd96ade16518285ddb6fcd7f3e57a8985bcb30e6
read: full
read_parts: [all sections, Tables 1-2, Fig. 3-4]
retrieved: 2026-11-30
area: r12-interfaces
record: DOI from the publisher page as cited by the author's site; confirm in references.bib
cites: []
cited_by: []
```

**Problem and contract.** How does the shape of a progress bar's motion change how long
the wait feels? Nine progress functions of equal duration (linear, accelerating,
decelerating, early and late pauses, wavy, stepped) compared in pairs.

**Results, with their conditions.** 22 participants from two research labs, 990 paired
comparisons of bars of equal length. The first bar shown was preferred more often (38%
vs 26%). Functions clustered in three significant groups: bars with pauses near the
end were perceived as slower than linear; accelerating bars as faster (peak-and-end
effect). Each bar lasted 5.5 s; lab setting.

**Limits.** Seconds-long waits, not minutes; perception, not trust or decisions.

**Takeaways for Everygraph.**
- Everygraph's contract favours honest progress (ux-contract § 4.4 "What a running line
  may claim"; per-phase estimates worded "about … left"). Harrison's tricks (accelerating
  bars) would mislead and should not be used.
- The useful lesson is the end pause: a bar that sits still near the end feels slowest.
  The last phases of a long job (`checking`, the durable rename of a large file, `fsync`)
  must keep emitting progress, not freeze at 100%. Where: ux-contract § 4.1 phases;
  m8-12 tests. Cost: progress events in finalization. Test: a golden transcript where the
  last phase reports bytes made durable.

**Safe claims and do-not-claim.** Safe: "progress bars that pause near the end are
perceived as slower (n = 22)". Do not apply the result to multi-minute jobs as fact.

**Citation leads.** Myers 1985 (percent-done indicators); Harrison et al. CHI 2010
(faster progress bars); Kahneman's peak-end rule.

**Decision proposed.** adopt (no frozen final phase; no perceptual tricks).

## horvath-2019-longtail

```yaml
title: "The Long Tail: Understanding the Discoverability of API Functionality"
authors: Amber Horvath, Sachin Grover, Sihan Dong, Emily Zhou, Finn Voichick, Mary Beth Kery, Shwetha Shinju, Daye Nam, Mariann Nagy, Brad Myers
year: 2019
venue: VL/HCC 2019
doi: 10.1109/VLHCC.2019.8818681
fulltext: http://www.cs.cmu.edu/~NatProg/papers/Horvath-VL-HCC-2019.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2019-horvath-longtail.pdf sha256:375dc3c8496f3c78ccb34748b7876577dd92f79b13007cf2f8b59f08f400dd6a
read: full
read_parts: [all sections, Fig. 1]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (DOI to confirm in references.bib)
cites: []
cited_by: []
```

**Problem and contract.** How do programmers discover the functions of an unfamiliar API?
Mining of Apache Beam and PySpark client code, then a lab study of Beam (Python, PyCharm).

**Results, with their conditions.** Use is Zipf-like: a few transforms dominate, a long
tail is rarely used (Fig. 1). Lab: ten participants, none fully succeeded; the three with
Spark/Hadoop experience found more correct transforms (mode 5 vs 2; t-test p < 0.02,
d = 2.44). Prior experience was the strongest factor; a top-down "read the docs first"
style found less. Searches failed when users typed the vocabulary of other APIs ("pair",
"tuple"); the authors suggest documentation keywords from other APIs' vocabulary.

**Limits.** n = 10, one API, short tasks; effect sizes from tiny groups.

**Takeaways for Everygraph.**
- Users arrive with NetworkX, igraph and pandas vocabulary. Choice 13 chose short names
  (`components`, `kcore`) over NetworkX's (`connected_components`, `core_number`). The
  evidence does not argue for changing the names; it argues for a mapping in the docs and
  in docstrings: a "coming from NetworkX / igraph / NetworKit" table, and the other
  libraries' names as search keywords. Where: m8-02 docs site, m6-01 docstrings. Cost:
  one table. Test: an agent primed with NetworkX finds `kcore` from "core_number" in the
  docs search.
- The long tail: a small set of functions carries most use, which supports a small 0.1
  surface and the "when to use something else" page (`choices.md` E2).

**Safe claims and do-not-claim.** Safe: "prior experience with a similar API was the
strongest factor in discovering functions (small lab study, n = 10)". Do not cite the
effect size as robust.

**Citation leads.** Thummalapenta and Xie (API usage mining); Nam et al. MARBLE (ASE 2019).

**Decision proposed.** adopt (a cross-library name map in the docs).

## jangda-2019-notsofast

```yaml
title: "Not So Fast: Analyzing the Performance of WebAssembly vs. Native Code"
authors: Abhinav Jangda, Bobby Powers, Emery D. Berger, Arjun Guha
year: 2019
venue: USENIX ATC 2019
fulltext: https://www.usenix.org/system/files/atc19-jangda.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2019-jangda-notsofast.pdf sha256:f3fd02bdff58579e7f01b59d67b2926939d9c1116d9edd56576db6719427ef8a
read: partial
read_parts: [abstract, §1 contributions, §4 setup and headline results, Table 2 caption]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref search (USENIX ATC 2019 has no DOI); https://www.usenix.org/conference/atc19/presentation/jangda
cites: []
cited_by: []
```

**Problem and contract.** How far WebAssembly is from native on whole programs, not
micro-kernels, and why.

**How it works.** Browsix-Wasm gives compiled Unix programs a kernel in the browser;
SPEC CPU runs under Chrome 74 and Firefox 66, compiled with Clang 4.0 natively and with
Emscripten for Wasm; five runs each (§4).

**Results, with their conditions.** Wasm is on average 1.55× slower than native in Chrome
and 1.45× in Firefox, peak 2.5× and 2.08× (abstract, §4). Causes: more loads and stores
(2.02× and 2.30× in Chrome) from register pressure and a weak allocator, more branches
from safety checks, more instruction-cache misses (§1).

**Limits.** 2019 engines, single-threaded, SPEC only. Engines have improved since; the
paper itself shows the 1.1×-of-native count rising from 7 to 13 kernels between 2017 and
2019.

**Takeaways for Everygraph.**
- ADR 0022's lab gap (lj end to end about 3 s in Chromium vs 1.3 s native at 32 threads)
  is in the range this paper predicts for single-thread code plus thread-count
  differences. It explains our number; it does not replace measuring Firefox (ADR 0022
  "not measured").
- Promise the browser tier by graph size and an approximate factor, never parity.

**Safe claims and do-not-claim.** Safe: "on SPEC CPU in 2019, Wasm was 1.45-1.55×
slower than native on average". Do not apply that factor to 2026 engines or to threaded
graph kernels.

**Citation leads.** Haas et al. 2017 (Wasm design); Yan et al. IMC 2021 (Wasm
performance); Wasm memory64 measurements.

**Decision proposed.** monitor.

## kery-2020-mage

```yaml
title: "mage: Fluid Moves Between Code and Graphical Work in Computational Notebooks"
authors: Mary Beth Kery, Donghao Ren, Fred Hohman, Dominik Moritz, Kanit Wongsuphasawat, Kayur Patel
year: 2020
venue: UIST 2020, 140-151
doi: 10.1145/3379337.3415842
arxiv: 2009.10643
fulltext: https://arxiv.org/pdf/2009.10643
local: /home/tux/graphlab/papers/r12-interfaces/2020-kery-mage.pdf sha256:2ca3e6ada3f1ecf5719dc26b1f6aabbc67967790805d9dcebd7972ffafcffc0a
read: full
read_parts: [all sections: introduction, prior work and design constraints, system overview (summon, handoff, templates), six example tools, practitioner study with its limitations and results, future work, conclusion; completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2009.10643
cites: []
cited_by: []
```

**Problem and contract.** Notebook widgets whose direct manipulation is reflected back
into generated code, so a GUI action leaves a repeatable record.

**How it works.** A Python API on top of ipywidgets; a tool author writes an HTML/JS
widget and its state logic; a magic command summons the widget on a variable; widget
edits produce code in a cell, and code edits update the widget. Notebook kernels do not
let a widget change user variables, so mage fills a per-action code template (`$DF`,
`$COL` blanks, one template per target library, chosen by type checks), injects the code
into the cell that summoned the widget, and re-executes that cell. Conflicts between GUI
and code are avoided by a rule borrowed from Dreamweaver: every attribute either has a
widget for all its values or no widget at all.

**Results, with their conditions.** Exploratory study with nine professional data
workers (thematic analysis, no task metrics). All nine "wanted easier ways to select
data and use direct manipulation to pull a selection into code". Novices valued
generated code; experts rejected tools for tasks they type faster. Generating code per
action creates redundant code (future work).

**Limits.** n = 9, all from one large technology company; most tools were shown as
paper prototypes, by design, to collect conceptual feedback. The authors state the
study "does not serve as a usability evaluation of mage". No undo; no measurement.

**Takeaways for Everygraph.**
- Two-way selection between the map widget and Python (`m.selection.nodes()`,
  `m.highlight()`, `m5-10-jupyter-widget`) is what practitioners asked for in this study.
- A selection made by clicking has no record in the notebook. A cheap fix in the spirit
  of mage: the widget can show (or copy to the clipboard) the call that reproduces the
  selection, for example `g.subgraph(c[4])` or `m.hierarchy.of(...)`. Where: m5-10 scope;
  provenance belongs to r10-users. Cost: one button and a string. Test: an agent-driven
  session reproduces a clicked selection from the copied code.

- The full read confirms the takeaway's weight and lowers its strength: the evidence is
  a need-finding session, not a test of a "copy as code" action. Keep the decision as an
  experiment, not as a requirement. The template idea is the cheap form of it: the map
  widget does not rewrite cells, it offers the one string that reproduces the selection.

**Safe claims and do-not-claim.** Safe: "in a formative study with paper prototypes
(n = 9, one company) all participants wanted to pull visual selections into code". Do
not generalize to a usability result, and do not claim mage was evaluated.

**Citation leads.** B2 (Wu, Hellerstein, Satyanarayan, UIST 2020); anywidget; Rule et al.
CHI 2018.

**Decision proposed.** experiment (a "copy as code" action on the selection).

## kohn-2022-duckdbwasm

```yaml
title: "DuckDB-Wasm: Fast Analytical Processing for the Web"
authors: André Kohn, Dominik Moritz, Mark Raasveldt, Hannes Mühleisen, Thomas Neumann
year: 2022
venue: PVLDB 15(12), 3574-3577 (demo)
doi: 10.14778/3554821.3554847
fulltext: https://www.vldb.org/pvldb/vol15/p3574-kohn.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2022-kohn-duckdbwasm.pdf sha256:d0f577d90c1489c826b430d7326c738c84275dddb504bfe96f17738aada11a66
code: https://github.com/duckdb/duckdb-wasm @ e9248155d9ea1bd25ac3043443ae091bf12a876a (MIT); packages/duckdb-wasm/src/platform.ts:38-46, 108-125
read: full
read_parts: [§1-5, Table 1; code: bundle selection]
retrieved: 2026-11-30
area: r12-interfaces
record: doi:10.14778/3554821.3554847
cites: [raasveldt-2017-hostage]
cited_by: []
```

**Problem and contract.** DuckDB compiled to WebAssembly (Emscripten), running SQL in a
web worker, reading local files and remote files by HTTP range requests.

**How it works.** Results cross from the Wasm heap to JavaScript as Arrow IPC streams
read in place (§2.1). A virtual file system maps to the File API locally and to
synchronous range requests remotely, with growing read-ahead (§2.2). Queries run in web
workers so the page stays responsive; several builds with different feature profiles
(MVP, exceptions, SIMD, threads) are compiled and one is chosen by feature checks at
run time (§2.3). In the 2026 code, the default CDN bundle is the single-threaded `base`
build: "threads is still experimental, let the user opt in explicitly"
(platform.ts:45); the threaded build is chosen only with SIMD, threads and
`crossOriginIsolated` (platform.ts:112).

**Results, with their conditions.** TPC-H SF 0.01-0.5 on a Ryzen 5800X under Node.js 17.6
(V8 9.6, not a browser): 10-100× faster than SQL.js, Arquero and Lovefield (§3,
Table 1). Memory capped at 4 GB.

**Limits.** Demo paper; Node, not browsers; no thread scaling measured; multithreading
"hampered" by Spectre mitigations (§5).

**Takeaways for Everygraph.**
- ADR 0022 and #108 say "ship only the threaded build". The most mature Wasm analytics
  engine ships a single-threaded default and selects threads only when the page is
  cross-origin isolated. A shared map on a static host (GitHub Pages, a university web
  space) cannot set COOP/COEP. Where: ADR 0022, `m9-01-browser-tier`. Proposal: a
  single-threaded fallback build for the viewer and small graphs, threads when isolated.
  Cost: one more build profile in CI. Test: open the exported viewer from a host without
  the headers.
- Feature-profile builds chosen at run time are the browser twin of the wheel's CPU
  dispatch (m6-02). Same pattern, one mechanism to document.
- Arrow IPC out of the Wasm heap is the browser equivalent of D19; the viewer and the
  wasm bindings should use it rather than a custom format.
- Range requests on remote files match #108's "open a remote `.eg` by HTTP range
  requests".

**Safe claims and do-not-claim.** Safe: "DuckDB-Wasm defaults to a single-threaded
build and opts into threads only in cross-origin-isolated pages (code, 2026-11)". Do not
present Table 1 as browser numbers.

**Citation leads.** Mosaic (Heer and Moritz 2024) builds on DuckDB-Wasm; Jangda 2019;
the Wasm threads proposal.

**Decision proposed.** experiment (fallback build) and amend ADR 0022 when #108 starts.

## lee-2021-lux

```yaml
title: "Lux: Always-on Visualization Recommendations for Exploratory Dataframe Workflows"
authors: Doris Jung-Lin Lee, Dixin Tang, Kunal Agarwal, Thyne Boonmark, Caitlyn Chen, Jake Kang, Ujjaini Mukhopadhyay, Jerry Song, Micah Yong, Marti A. Hearst, Aditya G. Parameswaran
year: 2021
venue: PVLDB 15(3), 727-738, 2021 (technical report arXiv 2105.00121)
doi: 10.14778/3494124.3494151
arxiv: 2105.00121
fulltext: https://arxiv.org/pdf/2105.00121
local: /home/tux/graphlab/papers/r12-interfaces/2021-lee-lux.pdf sha256:54b059ac843e2e3b62c47754c7f5ba949196d1d749fb2366733d236148f9e904
read: partial
read_parts: [abstract, §1, §2 (related work, first part), §3 example workflow, §7 optimizations (wflow, prune), §9 latency results for printing]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2105.00121; doi:10.14778/3494124.3494151
cites: []
cited_by: []
```

**Problem and contract.** Make visual summaries appear when a dataframe is displayed in a
notebook ("always-on"), driven by an intent language.

**How it works.** Printing a dataframe shows the pandas table with a toggle to a widget of
recommended charts (§3, Fig. 1). Metadata (column statistics, types) is computed lazily,
only when the frame is printed, cached, and expired by the pandas hooks that signal a
change (§7, "wflow"). Ranking uses a cached sample of at most 30k rows, then recomputes the
top k exactly ("prune"); computation can run asynchronously.

**Results, with their conditions.** Overhead per print on top of pandas: at most 2 s
below 1 M rows (Airbnb data), 21 s at 10 M rows; at most 1 s for a series (§9, Fig. 11).
A formative notebook analysis (587 notebooks) found templated visualization code copied
across cells (§1). A first-use study and interviews (§10, not read).

**Limits.** Overhead grows with rows; display work is hidden work.

**Takeaways for Everygraph.**
- The 21 s print at 10 M rows is the cost of a display that computes. api-sketch § 2.6
  ("nothing printed starts work"; a view's counts appear only once known) avoids it by
  rule. Keep the rule, and test it: a golden test that `repr(view)` and the notebook card
  issue no pass (exploratory: count reads during display).
- Lux's freshness tracking is unnecessary for Everygraph because graphs and views are
  immutable (api-sketch § 2.9). Immutability makes caching display metadata safe.
- A notebook card that offers a summary of a result (a histogram of a score, the size
  distribution of communities) from already-computed tables is cheap and in the spirit
  of the profile of m6-09. Monitor; no change for 0.1.

**Safe claims and do-not-claim.** Safe: "Lux computes display metadata lazily at print
time; at 10 M rows a print cost 21 s more than pandas". Do not cite the usability study
(not read).

**Citation leads.** Rule et al. CHI 2018 (notebook corpus); Kery et al. (Mage);
Wu et al. (B2); Epperson et al. (dataframe summaries in notebooks).

**Decision proposed.** adopt (supporting evidence for § 2.6); monitor the rest.

## manz-2024-anywidget

```yaml
title: "anywidget: reusable widgets for interactive analysis and visualization in computational notebooks (JOSS); Any notebook served: authoring and sharing reusable interactive widgets (SciPy 2024)"
authors: Trevor Manz, Nezar Abdennur, Nils Gehlenborg
year: 2024
venue: Journal of Open Source Software 9(102), 6939; Proceedings of SciPy 2024, 247-255 (Crossref)
doi: 10.21105/joss.06939
fulltext: https://www.theoj.org/joss-papers/joss.06939/10.21105.joss.06939.pdf ; https://proceedings.scipy.org/articles/NRPV2311.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2024-manz-anywidget-joss.pdf sha256:c8ddcca5b044bc5e3a4c48cb23fc3059f305b5799749d4c355de35609f854982 ; /home/tux/graphlab/papers/r12-interfaces/2024-manz-anynotebook-scipy.pdf sha256:70e3073497e84ac8ed4c0b2359c63b0935d99152c5ebbb548273ff03ff7cb961
code: https://github.com/manzt/anywidget @ 35160ac08e75918faee008a3b8996ab2a0a16a46 (MIT); packages/types/index.ts:25-41
read: full
read_parts: [JOSS paper in full; SciPy paper §1-5, Fig. 1-5; code: the model's custom-message API]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.21105/joss.06939; doi:10.25080/NRPV2311 (SciPy, per the search result; confirm)
cites: []
cited_by: []
```

**Problem and contract.** Jupyter widgets need front-end code installed on each notebook
platform's web server, which makes them fragile to ship. anywidget specifies a portable
front-end module (an ES module, "AFM") that the kernel serves, so one Python package
carries the widget everywhere.

**How it works.** A widget is a Python class (traitlets) plus an ES module string or file
(`_esm`, `_css`), loaded by the browser's native module system from the kernel (SciPy §3,
Fig. 3). Communication is the Jupyter widget protocol: synced state and custom messages,
both able to carry binary buffers (`send(content, callbacks, buffers)`,
`on("msg:custom", (msg, buffers) => …)`, types/index.ts:28-32). An adapter makes
JupyterLab, Notebook, VS Code and Colab host AFM; marimo adopts AFM natively; Voila,
Panel, Shiny for Python and Solara embed it (SciPy §5).

**Results, with their conditions.** Adoption only: nearly 100 widgets published on PyPI by
2024 (JOSS); data-heavy widgets (Lonboard, Jupyter Scatter, Mosaic) use the binary
transport to avoid JSON (SciPy §5, Fig. 5).

**Limits.** No performance measurements of the transport; message size limits of each
platform are not discussed.

**Takeaways for Everygraph.**
- Confirms m5-10's choice of anywidget and its "widget transport, not HTTP" rule for
  Colab: the viewer's front end ships inside the wheel and is served by the kernel; no
  separate npm install, no server.
- The map's tiles must travel as binary buffers in custom messages, requested by the
  front end tile by tile, never as one JSON state. A 4.1 GB `.egmap` cannot be a synced
  trait. Where: m5-10 scope (state the request/response tile protocol). Test: pan a
  map of lj in VS Code and Colab and count bytes per tile message.
- marimo and Panel give the map a reach beyond Jupyter for free once it is an AFM.

**Safe claims and do-not-claim.** Safe: "anywidget loads one ES module from the kernel
and runs on JupyterLab, VS Code, Colab and marimo". Do not claim throughput numbers;
none are published.

**Citation leads.** Mosaic (Heer and Moritz 2024); Lonboard; ipywidgets message spec;
B2 and mage (notebook interaction).

**Decision proposed.** adopt (already planned); add the tile protocol to m5-10.

## meurer-2023-arrayapi

```yaml
title: "Python Array API Standard: Toward Array Interoperability in the Scientific Python Ecosystem"
authors: Aaron Meurer, Athan Reines, Ralf Gommers, Yao-Lung L. Fang, John Kirkham, Matthew Barber, Stephan Hoyer, Andreas Müller, Sheng Zha, Stephannie Jiménez Gacha, Leo Fang, Tyler Reddy, Saul Shanabrook, Hameer Abbasi, Alexandre Passos
year: 2023
venue: Proceedings of the 22nd Python in Science Conference (SciPy 2023)
doi: 10.25080/gerudo-f2bc6f59-001
fulltext: https://pdfs.semanticscholar.org/6229/daf67ded2d5796191b6a63d2cb31de905332.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2023-meurer-arrayapi.pdf sha256:0aaedf1e12442932870713ce0cc77277a577cc79225e3239b5403aa8b07e3f42
read: full
read_parts: [all sections: introduction, history, objectives, design principles, methodology, the standard, status, adoption, tooling (test suite, array-api-compat), discussion with Fig. 2, future work, conclusion; completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.25080/gerudo-f2bc6f59-001 (author list as printed; confirm in references.bib)
cites: [harris-2020-numpy]
cited_by: []
```

**Problem and contract.** Many array libraries copied NumPy and drifted apart. A
consortium specifies a common array API so that consuming libraries (SciPy,
scikit-learn) accept arrays of any conforming library.

**How it works.** Objectives (consumers accept many array libraries; shared APIs; a ready
API for new libraries; low switching cost) and explicit non-objectives: no merging of
libraries, **no backend-switching system ("switch via a single setting")**, no mixing of
libraries in one call. Principles: standalone functions, a minimal array object, no
dependencies, compilable signatures (output type predictable from inputs), consistency,
deference to existing standards (IEEE 754), universality (only what most libraries
already have). Method: extract the public APIs of seven libraries and intersect them;
instrument downstream test suites to count which functions and arguments are used, and
rank by use. Consumers get the namespace from the array (`xp = x.__array_namespace__()`)
and exchange data through DLPack.

**Results, with their conditions.** A specification and a test suite; usage counts from
downstream test suites (NetworkX among them).

Fig. 2 (i9-9900K, RTX 2080, 10 runs averaged): scikit-learn LDA ported to the standard runs
1.9× (PyTorch CPU) to 45.1× (PyTorch GPU) faster than NumPy for fit. SciPy's Welch method
is 1.4× to 52.4× faster with library-specific stride tricks, but **12-25× slower than
NumPy on every non-NumPy backend when written strictly with standard APIs** (Fig. 2d).
The authors conclude the standard "will never fully eliminate" library-specific code.
Tooling: a Hypothesis-based conformance suite that runs against any conforming library,
and `array-api-compat`, a thin vendorable layer that wraps only the non-compliant calls
and passes compliant ones through.

**Limits.** A standard is slow; consumers still special-case libraries. The benchmarks are
two kernels on one machine, with no variance reported.

**Takeaways for Everygraph.**
- Two interop models exist in Python. NetworkX dispatch switches the implementation
  behind one API by configuration; the array API explicitly refused that model and
  standardized a namespace taken from the object. For Everygraph the object model fits
  the Arrow PyCapsule (`__arrow_c_stream__`) route already chosen in D19: interop by a
  data protocol, not by taking over another library's functions.
- Their method (rank functions by recorded use in downstream test suites) is a cheap,
  evidence-based way to pick the first ~60 NetworkX functions of `m6-06-networkx-backend`
  instead of "by usage" guesses. Where: m6-06 scope. Cost: run a few downstream suites
  with NetworkX instrumented. Test: the ranked list.
- The full read adds a caution for T1: code written against a portable interface lost
  12-25× against code using one library's internals (Fig. 2d). A NetworkX backend gives
  native speed only where it implements the call; generic NetworkX code that walks
  `G.adj` dicts stays slow or forces reification. This supports measuring m1-19 with
  real scripts, not with implemented calls only.
- The standard prefers standalone functions to methods ("function-based APIs are
  generally preferred", design principles). This is a rule for code written against many
  array libraries, not for end users of one library; it does not contradict Choice 3,
  whose evidence is a study of end users (`stylos-2008-placement`).
- `array-api-compat`'s pattern (pass compliant calls through, wrap the rest) is the same
  shape as nx-cugraph's compat graph (`nxcugraph-2026`).
- "Output type predictable from inputs" matches our rule that every result is a table
  with fixed columns (api-sketch § 3.4).

**Safe claims and do-not-claim.** Safe: "the array API standard deliberately excludes a
backend-switching system". Do not claim it covers dataframes or graphs.

**Citation leads.** NEP 18/47; dataframe interchange protocol; DLPack; array-api-compat;
scikit-learn array API dispatch.

**Decision proposed.** adopt (usage-ranked function list for m6-06).

## murphy-2018-designers

```yaml
title: "API Designers in the Field: Design Practices and Challenges for Creating Usable APIs"
authors: Lauren Murphy, Mary Beth Kery, Oluwatosin Alliyu, Andrew Macvean, Brad A. Myers
year: 2018
venue: VL/HCC 2018, 249-258
doi: 10.1109/VLHCC.2018.8506523
fulltext: http://www.cs.cmu.edu/~NatProg/papers/p249-murphy.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2018-murphy-apidesigners.pdf sha256:e39d140f9d60308d742f0d7f070c6831ecda35ed6090ef10fc673550ad9e9013
read: partial
read_parts: [abstract, §I, §III method, §IV participants, §V.B guidelines, feedback paragraphs]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (DOI to confirm in references.bib)
cites: []
cited_by: []
```

**Problem and contract.** How do professionals design APIs? Interviews with 24 API
designers from 7 companies (38 hours, thematic coding).

**Results, with their conditions.** API design is learned on the job and through design
reviews, best held at several stages. Company guidelines are used as a reference, often
not read in full, and too broad for specific decisions; teams add their own. Early user
feedback improves designs but is hard to get; quick informal user tests help. After
release, designers lack tools to aggregate feedback even though developers discuss the
API online.

**Limits.** Large companies, mostly web APIs; interviews only.

**Takeaways for Everygraph.**
- Everygraph has no telemetry by decision (D7), so post-release feedback is the
  m8-09 loop plus public discussion. The study says aggregation is the hard part: m8-09
  should name where feedback is collected (issue templates with the failing call and
  `everygraph doctor` output) and who reads it. Monitor.
- Reviews at several stages: the api-sketch had an independent review (2026-11-25) and
  the pre-launch review is planned (m8-08); one more review at the M6 dogfood pass, after
  the names are built and before they freeze, fits this practice. Cost: one agent pass.

**Safe claims and do-not-claim.** Safe: "API designers report that early user feedback
is valuable and hard to obtain (interviews, n = 24)". Do not use it as evidence about
open-source libraries.

**Citation leads.** Macvean et al. 2016 (API usability at Google); Murphy et al. PLATEAU
2017 (REST style guides).

**Decision proposed.** monitor.

## myers-2016-apiusability

```yaml
title: "Improving API Usability"
authors: Brad A. Myers, Jeffrey Stylos
year: 2016
venue: Communications of the ACM 59(6)
doi: 10.1145/2896587
fulltext: http://www.cs.cmu.edu/~natprog/papers/p62-myers-CACM-API_Usability.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2016-myers-apiusability.pdf sha256:75dcf48b26b211903d5df4a3bc25e546aaa64d2b10563c02753da3cc733b8c8e
read: full
read_parts: [all sections, Fig. 1-2, code sections 1-2]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/2896587
cites: [stylos-2008-placement, ellis-2007-factory, stylos-2007-constructors]
cited_by: []
```

**Problem and contract.** A review of API usability: what goes wrong, which design rules
have evidence, and which methods evaluate an API.

**How it works.** Quality attributes split into usability (learnability, productivity,
error prevention, simplicity, consistency, match with mental models) and power
(expressiveness, extensibility, evolvability, performance, robustness) (Fig. 1). Design
methods: "natural programming" elicitation (users write the API they expect on a blank
page). Evaluation: Nielsen's ten heuristics mapped to APIs, cognitive dimensions,
automated metrics (API Concepts Framework), think-aloud studies, A/B studies.
Mitigations when the API cannot change: documentation cross-references (Jadeite),
completion-menu entries for methods that live elsewhere (Calcite).

**Results, with their conditions.** Cited, not new: methods on the expected class 2.4-11.2×
faster (Stylos 2008); factories slower than constructors (Ellis 2007); professionals
prefer create-set-call to required constructor parameters (Stylos 2007); heuristic
evaluation by experts and lab observation of developers found "mostly independent sets
of problems" (Grill et al. 2012); no correlation between API size and usability when names
and organization are good (their own study).

**Limits.** A review by the main authors of the cited studies; Java and C# focus.

**Takeaways for Everygraph.**
- The pre-launch review of m8-08 uses agent-driven cognitive walkthroughs only. Grill's
  finding says two methods find different problems: add a heuristic evaluation of the
  public API (the ten heuristics, mapped as here) beside the walkthroughs. Where: m8-08.
  Cost: one agent-run checklist. Test: count overlapping findings between the two.
- "User control and freedom: abort or reset operations" and "visibility of system status"
  map to Everygraph's progress, stop and plan contract (ux-contract § 3-5): these are
  usability features with a basis, not decoration.
- Long runs of same-typed positional parameters are error-prone; the api-sketch's rule of
  at most two positional subjects (§ 2.1) and keyword-only parameters follows the advice.
- Natural-programming elicitation is cheap with agents (an agent writes the API it
  expects for each story before seeing ours); a formative check, not a usability claim.

**Safe claims and do-not-claim.** Safe: "heuristic evaluation and user observation find
largely different API problems (Grill et al. 2012, as reported by Myers and Stylos 2016)".
Do not present agent elicitation as a study with people.

**Citation leads.** Grill, Polacek and Tscheligi 2012 (HCSE); Clarke 2004 (cognitive
dimensions of APIs); Scheller and Kühn 2015 (API Concepts Framework); Robillard and DeLine
2011; Fahl et al. 2012.

**Decision proposed.** adopt (add a heuristic evaluation to m8-08).

## networkx-api-2026

```yaml
title: "NetworkX's own API conventions: exceptions, subgraph views, convergence failures (code)"
authors: NetworkX developers
year: 2026
venue: software (NetworkX 3.7.1rc0.dev0)
code: https://github.com/networkx/networkx @ c220ac4fa9ee3f42ef927b8bf13fc933924ae763 (BSD-3-Clause)
read: code
read_parts: [networkx/exception.py:27-120; networkx/classes/graph.py:1794-1835 (subgraph docstring); networkx/classes/graphviews.py:135; networkx/algorithms/link_analysis/pagerank_alg.py:9-178, 505]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: [networkx-dispatch-2026]
```

**Problem and contract.** The conventions users bring from NetworkX, which a backend must
reproduce and Everygraph's own API deliberately differs from.

**How it works.**
- Exceptions: `NetworkXException` → `NetworkXError`, `NetworkXAlgorithmError` →
  `NetworkXUnfeasible` → `NetworkXNoPath`; `NodeNotFound`; `NetworkXNotImplemented`;
  `ExceededMaxIterations` → `PowerIterationFailedConvergence` (exception.py:27-120). None
  derives from a built-in such as `LookupError` or `ValueError`.
- `nx.pagerank` stops when the summed change is below `N * tol` (pagerank_alg.py:176,
  505) and **raises `PowerIterationFailedConvergence`** after `max_iter` (line 178).
- `G.subgraph(nodes)` returns a read-only view sharing data; the docstring itself warns
  that views "are sometimes NOT what you want" and shows copying into a new graph
  (graph.py:1823-1835); `subgraph_view(G, filter_node=, filter_edge=)` takes Python
  predicates (graphviews.py:135).

**Results, with their conditions.** None.

**Limits.** Development commit.

**Takeaways for Everygraph.**
- Everygraph returns a PageRank result with `meta["converged"] = False` rather than
  raising (api-sketch § 3.2), and a `Path` with `found = False` rather than raising
  `NetworkXNoPath` (§ 3.7). Both are better for large runs (hours of work are not
  thrown away). An `nx-everygraph` backend must still raise NetworkX's exceptions to be a
  drop-in (m6-06 "exception parity"); the conversion lives in the backend layer, not in
  the core API.
- `UnknownNode(EverygraphError, LookupError)` (api-sketch § 2.7) mixes in a built-in;
  NetworkX's `NodeNotFound` does not. A backend maps one to the other.
- NetworkX views take Python predicates evaluated per node; Everygraph's text filters
  (Choice 9) are evaluated in Rust. The predicate form is what users of NetworkX will try
  first (`horvath-2019-longtail`): the docs' "coming from NetworkX" table should show the
  text-filter equivalent of `subgraph_view(filter_edge=…)`.

**Safe claims and do-not-claim.** Safe: "NetworkX's PageRank raises when it does not
converge within max_iter". Do not claim NetworkX's views are slow without a measurement.

**Citation leads.** NetworkX backend test suite; nx-parallel exception handling.

**Decision proposed.** adopt (record the exception mapping in m6-06).

## networkx-dispatch-2026

```yaml
title: "NetworkX 3.7 backend dispatching: mechanism, configuration and backend contract (code and docs)"
authors: NetworkX developers
year: 2026
venue: software (NetworkX 3.7.1rc0.dev0)
fulltext: https://networkx.org/documentation/stable/reference/backends.html (doc/reference/backends.rst in the clone)
code: https://github.com/networkx/networkx @ c220ac4fa9ee3f42ef927b8bf13fc933924ae763 (BSD-3-Clause)
read: code
read_parts: [networkx/utils/backends.py:100-200, 554-1060, 1359-1410; doc/reference/backends.rst:20-130, 290-320; doc/release/release_3.5.rst, 3.6.rst, 3.7.rst (dispatch entries); networkx/readwrite/edgelist.py:217, 342, 506; networkx/convert.py:212, 373, 478; networkx/convert_matrix.py; networkx/classes/function.py:1507-1600]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: [nxcugraph-2026]
```

**Problem and contract.** How NetworkX hands a call to another implementation. Read to
re-decide ADR 0020 and `m1-19-networkx-dispatch`; it deepens r6's
`networkx-backends-2026` card, which read the docs through a subagent.

**How it works.**
- Backends register by entry points (`networkx.backends`, `networkx.backend_info`);
  807 non-test functions carry `@nx._dispatchable` (grep count), 289 of them with
  `returns_graph=True`.
- Selection order (backends.py:621-627, 876-960): an explicit `backend=`; otherwise the
  priority list `backend_priority.classes` for `Graph.__new__` (3.6, PR #7760),
  `.generators` for functions that return graphs, `.algos` for the rest; then the
  backends of the input graphs (`__networkx_backend__`); then "networkx" only when
  `fallback_to_nx` is true or no input comes from a backend.
- Readers and constructors that return graphs are dispatchable: `read_edgelist`,
  `parse_edgelist`, `read_weighted_edgelist` (edgelist.py:217, 342, 506),
  `from_pandas_edgelist`, `from_scipy_sparse_array`, `from_numpy_array` and others
  (convert_matrix.py), `read_graphml` (graphml.py:277, 350).
- Conversion is cached in `G.__networkx_cache__` (backends.py:1373); functions marked as
  mutating clear it; a call that would mutate an input is never converted (725-810).
- **The key rule for D20** (backends.rst:72-84 and backends.py:813-1050): a backend graph
  passed to a function its backend does not implement **raises
  `NotImplementedError` by default** (`fallback_to_nx=False`). With `fallback_to_nx=True`
  it is converted to a NetworkX graph (cached) and run by NetworkX, unless the backend
  graph is "duck-type compatible" with `nx.Graph`.
- Leiden: added as a backend-only API in 3.5 (#7743), implemented in NetworkX itself in
  3.7 (`leiden_communities`, `leiden_partitions`, #8509).
- `nx.describe(G, describe_hook=…)` prints a small graph profile (function.py:1507),
  extensible by a hook.
- The docs admit limited introspection: no answer yet to "where was time spent,
  including conversions" or "what is in the cache" (backends.rst:290-310).

**Results, with their conditions.** No measurements here.

**Limits.** Read at a development commit after 3.7; behaviour may change in 3.8.

**Takeaways for Everygraph.**
- ADR 0020's "what would change our mind" has partly fired: with
  `backend_priority.generators=["everygraph"]`, `nx.read_edgelist(path)` and
  `nx.from_pandas_edgelist(df)` can return an Everygraph-backed graph and never build an
  `nx.Graph`. But every later call the backend lacks raises, or (with `fallback_to_nx`)
  converts the whole graph back into Python objects, the O(m) cost D20 avoided. The
  conversion has moved, not vanished. The m1-19 experiment must measure a realistic
  script with at least one unimplemented call.
- The way out that nx-cugraph found (`nxcugraph-2026`): a backend graph class that
  subclasses `nx.Graph` and builds the Python dicts only when NetworkX code touches
  them. Then unimplemented functions run on the reified graph without a configuration
  change. Cost: memory of the dicts when it happens; correctness of lazy reification.
- Coverage drives value: with raise-by-default, a backend that covers 60 of 807
  functions fails most scripts unless it subclasses `nx.Graph`. Rank the first functions
  by recorded use (`meurer-2023-arrayapi` method).
- `nx.describe` is a profile precedent for `m6-09-api-gaps` (with a hook for extension).

**Safe claims and do-not-claim.** Safe: "since NetworkX 3.6, readers and `nx.Graph(...)`
can return backend graphs; a backend graph raises on unimplemented functions unless
`fallback_to_nx` is set". Do not claim the conversion cost disappears for whole scripts.

**Citation leads.** nx-cugraph compat graphs; nx-parallel; graphblas-algorithms; the
NetworkX dispatch CI matrix (#8154); NetworkX dispatch NXEP.

**Decision proposed.** experiment (m1-19 extended: a script with one unimplemented
call, and a `nx.Graph` subclass prototype).

## nxcugraph-2026

```yaml
title: "nx-cugraph: GPU backend for NetworkX, and its NetworkX-compatible lazy graph class (code)"
authors: NVIDIA RAPIDS developers
year: 2026
venue: software (last release RAPIDS 26.12, deprecated)
code: https://github.com/rapidsai/nx-cugraph @ 70a9326a87aa3c8e11febcc5832601188fdb8716 (Apache-2.0)
read: code
read_parts: [README.md:1-125; nx_cugraph/classes/graph.py:83-307, 600-610, 905-967; nx_cugraph/interface.py:22, 59; grep count of @networkx_algorithm]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: [networkx-dispatch-2026]
cited_by: []
```

**Problem and contract.** Run NetworkX calls on the GPU with "zero code change".

**How it works.** Two graph types: `CudaGraph`, the device graph, and `nx_cugraph.Graph`,
a **subclass of `nx.Graph`** with `__networkx_backend__ = "cugraph"` (graph.py:83-86).
The compat class keeps the NetworkX dicts `_node` and `_adj` as `None` until Python code
touches them; the property getters then call `_reify_networkx()`, which converts the
device graph to host dicts (graph.py:115-130, 291-298). Setters clear the dispatch cache,
so mutation invalidates the device copy. The device graph lives in
`__networkx_cache__["backends"]["cugraph"]` and is built on demand from the host dicts
(graph.py:176-215). `NX_CUGRAPH_AUTOCONFIG=True` sets the priorities and
`use_compat_graphs` so generators return compat graphs (README:100-110;
interface.py:22, 59). 138 functions carry `@networkx_algorithm` (grep, non-test).

**Results, with their conditions.** None measured here.

**Limits.** "nx-cugraph is deprecated. RAPIDS 26.12 will be its last release"
(README:3). Linux and NVIDIA GPUs only. Lazy reification costs the full host graph the
first time any unimplemented path touches it.

**Takeaways for Everygraph.**
- The compat-class pattern solves the raise-by-default problem of NetworkX dispatch
  (`networkx-dispatch-2026`): unimplemented functions just run on the reified
  `nx.Graph`. An `nx-everygraph` built this way gives "native loading" (the graph built by
  `nx.read_edgelist` through `generators` priority) and full NetworkX coverage, with the
  conversion paid only on the slow path. Where: `m6-06-networkx-backend`, ADR 0020. Cost:
  correctness of reification and cache invalidation; memory of the dicts when it
  happens (the size guard of story 7 applies). Test: m1-19 with a script mixing
  `pagerank` (implemented) and `nx.dominating_set` (not), measuring when reification
  happens.
- The leading backend is leaving at RAPIDS 26.12; the "fast NetworkX" slot on CPU is open
  (r6). That raises the value of the backend but not its cost.

**Safe claims and do-not-claim.** Safe: "nx-cugraph's compat graph subclasses
`nx.Graph` and materializes the NetworkX dicts lazily". Do not claim it avoids
conversion for unimplemented functions: it converts then.

**Citation leads.** cuGraph migration guide; NetworkX dispatch tests with compat graphs.

**Decision proposed.** experiment (prototype the compat class in the m1-19 lab run).

## ochoa-2022-breaking

```yaml
title: "Breaking Bad? Semantic Versioning and Impact of Breaking Changes in Maven Central"
authors: Lina Ochoa, Thomas Degueule, Jean-Rémy Falleri, Jurgen Vinju
year: 2022
venue: Empirical Software Engineering 27, 61
doi: 10.1007/s10664-021-10052-y
arxiv: 2110.07889
fulltext: https://arxiv.org/pdf/2110.07889
local: /home/tux/graphlab/papers/r12-interfaces/2022-ochoa-breaking.pdf sha256:d71054d4049eaa3504923c6d095179a278bd8e5f90ca47514d663d06e59e25d6
read: full
read_parts: [abstract, §1-3, §5 (Q1-Q3 method, results, analysis, Tables 5.1-5.4), §5.4 threats, §6 related work, §7 discussion, §8 conclusion; §4.1-4.2 (corpus filters, Maracas internals) skimmed; completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2110.07889 (journal DOI to confirm in references.bib)
cites: [bogart-2016-breakapi]
cited_by: []
```

**Problem and contract.** Do Java libraries on Maven Central follow semantic versioning,
and how many clients do breaking changes hit? A differentiated replication of Raemaekers
et al. with a new bytecode tool (Maracas).

**Results, with their conditions.** 119,879 library upgrades and 293,817 clients: 83.4%
of upgrades comply with semver, and compliance rose over time; still 20.1% of non-major
upgrades break; most breaking changes touch code no client uses; 7.9% of clients are
affected (abstract, §6).

Full-read details (Tables 5.1, 5.2): in the 2005-2018 set, breaking upgrades are 61.8%
of major, 37.9% of minor, 14.6% of patch and 26.7% of initial-development (0.y.z)
upgrades. Clients broken: 11.7% on major, 7.8% minor, 5.0% patch, and **16.8% on
0.y.z upgrades, the highest of all** (χ², p < 2.2e-16). When a client uses a declaration
that a change breaks, it usually breaks; most clients never use it. Breaking non-major
upgrades fell from 67.7% (2005) to 16.0% (2018). The five most frequent breaking changes
are all removals. Unstable code is marked by unstandardized conventions (`@Beta`,
`@Internal`, `internal` packages); the authors call for a standard mechanism and for
running a compatibility checker (japicmp, Maracas) in CI, as Apache Commons does. This
is a differentiated **replication** that rejected the original study's H3 (breaking
changes have a large impact on clients).

**Limits.** Java only; static compile-level breakage, not behavioural changes. Maracas:
precision 96.3%, recall 98.5% on a Java evolution benchmark; unstable-API detection by a
fixed list of conventions.

**Takeaways for Everygraph.**
- One in five non-major releases breaking, even in a disciplined ecosystem, is the base
  rate a project without automated checks should expect. Supports the CI API-diff of
  `bogart-2016-breakapi`.
- "Most breaking changes affect code no client uses" argues for a small public surface:
  every public name is a liability only if used, but Everygraph cannot see use (no
  telemetry, D7). A small surface (Choice 13, § 8 non-goals) is the cheap substitute.
- Everygraph will ship 0.y.z releases first; in Maven those broke the largest share of
  clients (16.8%). Semver allows anything in 0.y.z, but users still pay; the CI API diff
  matters most before 1.0, not after.
- Removals dominate breaking changes: a deprecation period before any removal of a
  stable name is the cheapest rule (api-sketch § 2.10).
- Behavioural changes (different results) are outside such tools; Everygraph's
  algorithm version in the cache key and "not identical across versions" (§ 2.10) is the
  honest counterpart.

**Safe claims and do-not-claim.** Safe: "83.4% of Maven Central upgrades complied with
semver; 20.1% of non-major upgrades still broke (2022)". Do not transfer the rates to
PyPI or crates.io.

**Citation leads.** Raemaekers et al. 2017; Decan and Mens 2019 (semver in four
ecosystems); cargo-semver-checks studies of crates.io.

**Decision proposed.** adopt (supporting evidence).

## orlanski-2026-librarydesign

```yaml
title: "Can Agents Design Libraries for Agents?"
authors: Gabriel Orlanski, Alex L. Zhang, Avi Trost, Vincent Sunn Chen, Frederic Sala, Aws Albarghouthi, Ludwig Schmidt
year: 2026
venue: arXiv preprint (cs.AI), 29 Sep 2026; not peer reviewed
doi: 10.48550/arXiv.2609.36730
arxiv: 2609.36730
fulltext: https://arxiv.org/pdf/2609.36730
local: /home/tux/graphlab/papers/r12-interfaces/2026-agents-libraries.pdf sha256:cf3848a67a7e905e2548de505ea5f9f76a5f18df4d63844f7408990545c3af4d
read: full
read_parts: [§1-6 with Tables 1-3 and Fig. 1-6; Appendix H (how agents search libraries, Tables 10-11); Appendices A-G, I-J skimmed]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (rank 209, linked to 3 seeds); arXiv:2609.36730
cites: [ellis-2007-factory, piccioni-2013-apiusability, robillard-2009-hardtolearn, myers-2016-apiusability]
cited_by: []
```

**Problem and contract.** How good is a library for *agent* users, and do agents use a
library well? LibraryDesignBench: 15 library-design tasks in 4 languages (one is a Rust
CLI parser scored against clap), 242 expert-validated downstream problems. A library is
scored only by how correct and how small the programs of three downstream agents are
(score = tests-passed² × simplicity against an idiomatic reference built on the
production library; simplicity averages four static measures).

**Results, with their conditions.** (Table 1; three designs per task, 95% CIs.)
Correctness does not separate libraries (84-87% of tests pass everywhere, 86.4% with no
library). Production libraries add 12.3 points over no library, by shorter programs. An
audit of 810 too-long solutions: 64% of excess code comes from **rigid or verbose
interfaces**, 14% from missing capabilities. Appendix H (10,164 trials, 412,802 shell
commands): agents **search by identifier-shaped names they already expect** (64-87% of
grep patterns); with a minimal prompt 24% of trials never open a well-known library and
import it from memory; 88-91% of "the library lacks X" claims come before the first
write, and only 22-38% follow a search for X; solutions import from the library root in
91% of Python cases, copying the documented idiom (`import pandas as pd`). Higher
reasoning effort reads 15 files instead of 2.

**Limits.** Preprint; agents only, specific 2026 models and harnesses (the same designer
scores 47.5 or 39.9 by harness); static simplicity, not runtime or maintainability; three
runs per task.

**Takeaways for Everygraph.**
- Agents are a stated user group (ux-contract, r10). For a new library they cannot recall,
  they find functions by guessing names from libraries they know. This strengthens T13:
  NetworkX and igraph names as aliases or search keywords in the docs and stubs, so a
  grep for `betweenness_centrality` or `community_multilevel` lands on Everygraph's name.
- Agents copy the README idiom and import from the root: `import everygraph as eg` and
  every common call reachable as `eg.x` or `g.x` (api-sketch already does this) — keep
  the README's first example the canonical one.
- Agents conclude early that a capability is missing. Errors for unknown names should
  name the closest existing operation (as Python's own "Did you mean" does), and
  `eg.help()`-style listings help; cheap, and it serves humans too (T14).
- Rigid or verbose interfaces, not missing features, made agents write more code: an
  argument for one-call operations with good defaults (api-sketch's `g.pagerank()`) over
  builder chains.

**Safe claims and do-not-claim.** Safe: "in a 2026 benchmark (preprint), most excess code
agents wrote came from rigid or verbose interfaces (64%), and agents searched libraries by
names they already expected". Do not transfer the scores to humans, and do not cite the
model rankings.

**Citation leads.** Ma et al. 2026 (agents pass tests while leaving the library unused);
Trivedi and Schmitt 2026 (cognitive complexity and agent effort); LibraryUseBench.

**Decision proposed.** adopt (name aliases in docs and stubs; "did you mean" errors),
both inside T13 and T14.

## palkar-2019-splitannotations

```yaml
title: "Optimizing Data-Intensive Computations in Existing Libraries with Split Annotations"
authors: Shoumik Palkar, Matei Zaharia
year: 2019
venue: SOSP 2019
doi: 10.1145/3341301.3359652
fulltext: https://cs.stanford.edu/~matei/papers/2019/sosp_split_annotations.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2019-palkar-splitannotations.pdf sha256:96a0798d04cc2515288135d1d9cbea7daa30c263db067804a0b6fa0955bfa267
read: partial
read_parts: [abstract, §1, §2 overview, §4 (Future<T>, determining evaluation points in Python and C), §5 implementation size, §6 headline results]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/3341301.3359652 (seed resolution)
cites: []
cited_by: []
```

**Problem and contract.** Pipelining and parallelizing chains of calls to existing
libraries (NumPy, pandas, MKL, ImageMagick) without rewriting them: annotate each
function with how its arguments split into pieces.

**How it works.** Annotated functions return lazy placeholders (`Future<T>` in C; in
Python, objects whose `__getattribute__` forces evaluation); calls build a task graph;
on access, the runtime (Mozart) splits inputs into cache-sized pieces and runs the chain
piece by piece across threads (§4). About 3,000 lines of Rust plus 1,500 of Python.

**Results, with their conditions.** Up to 14.9× over single-threaded libraries and up to
4.7× over already-parallel ones by data movement; within 1.2× of compilers on most of
15 workloads and faster than them in two by reusing hand-tuned code (§6; 16 threads).

**Limits.** Gains need chains of element-wise or splittable steps; forcing points must be
caught everywhere (memory protection in C).

**Takeaways for Everygraph.**
- The API-level form of "scan sharing and operator fusion" (QUESTIONS.md, the engine):
  laziness at the call boundary lets a runtime fuse several calls into one pass. In
  Everygraph the lazy part is the view (api-sketch § 3.3); whole-graph results are eager.
  Fusing two kernels over one edge pass (for example `degrees` and `pagerank` on a view)
  would need lazy results or an explicit batch call. Proposal for r11: a batch form
  (`g.compute(["pagerank", "kcore"])` or the planner noticing repeated passes) rather than
  lazy results, which would break "results are eager and printed" (api-sketch § 2.6).
  Cost unknown; the edge-map framework decides feasibility.

**Safe claims and do-not-claim.** Safe: "lazy wrappers around existing library calls
enabled cross-call pipelining with up to 4.7× over parallel libraries (SOSP 2019)". Do
not transfer the speedups to graph kernels.

**Citation leads.** Weld (Palkar et al. CIDR 2017; VLDB 2018); Dask delayed; Polars lazy.

**Decision proposed.** defer (to r11: batch calls vs lazy results).

## petersohn-2020-dataframes

```yaml
title: "Towards Scalable Dataframe Systems"
authors: Devin Petersohn, Stephen Macke, Doris Xin, William Ma, Doris Lee, Xiangxi Mo, Joseph E. Gonzalez, Joseph M. Hellerstein, Anthony D. Joseph, Aditya Parameswaran
year: 2020
venue: PVLDB 13(11), 2033-2046
doi: 10.14778/3407790.3407807
arxiv: 2001.00888
fulltext: https://arxiv.org/pdf/2001.00888
local: /home/tux/graphlab/papers/r12-interfaces/2020-petersohn-dataframes.pdf sha256:d73d3f96dad8724fdab0a4a6dc0774f31b9a830ed9eb96b2f931a01fcb351ff5
read: partial
read_parts: [§1, §2 (example session, Fig. 1), §4 data model and algebra (Table 1), §5.1 usage study of pandas functions, §6.1 interactive feedback, think time, opportunistic evaluation]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2001.00888
cites: []
cited_by: [lee-2021-lux]
```

**Problem and contract.** A formal data model and algebra for dataframes (ordered,
symmetric rows and columns, lazily induced schema) and the research agenda for making
them scale, based on Modin.

**How it works.** Dataframe sessions are incremental trial-and-error: a few operators, a
display of a prefix or suffix, think time, next step (§2, Fig. 1). §6.1 compares eager
evaluation (pandas: results inspectable at once, the user waits for discarded
intermediates) with lazy evaluation (control returns, optimizations possible, but bugs
appear only when computation is triggered) and proposes "opportunistic" evaluation:
start computing in the background at once, return a future, prioritize what the user
asks to see, use think time.

**Results, with their conditions.** Agenda paper. Cites a 500 ms latency threshold beyond
which users explore fewer hypotheses (§6.1, ref. 51). Usage counts of pandas functions in
notebooks (§5.1).

**Limits.** Proposals, not measured; Modin details omitted from this read.

**Takeaways for Everygraph.**
- The api-sketch mixes the two modes deliberately: views are lazy (a definition, nothing
  read, api-sketch § 3.3) while algorithms are eager and planned. That avoids the
  lazy-mode debugging cost the authors name, because a filter is parsed and checked when
  `filter()` is called (`InvalidExpression` raised at once, § 3.3). Keep that check eager.
- Opportunistic evaluation is the idea behind a "start counting the view in the
  background" option; it would conflict with "nothing printed starts work" and with
  determinism of the budget. Monitor only.
- The display of a prefix is the dominant inspection act; `t.head()` and the footer of
  § 2.6 match it.

**Safe claims and do-not-claim.** Safe: "lazy evaluation delays error discovery until
computation is triggered (Petersohn et al. 2020, §6.1)". Do not cite opportunistic
evaluation as a measured technique.

**Citation leads.** Modin; Xin et al. on think time (ref. 22); Liu and Heer 2014 on
latency (ref. 51); Lux.

**Decision proposed.** adopt (rationale for eager filter checking); monitor the rest.

## petgraph-2026

```yaml
title: "petgraph: capability traits for generic graph algorithms (released visit traits and the petgraph-core rewrite at HEAD)"
authors: petgraph developers
year: 2026
venue: software (petgraph HEAD, petgraph-core 0.1.0 unpublished)
code: https://github.com/petgraph/petgraph @ 926546ca7a02c4c9d4cc8608ca9fa708816f5db7 (MIT OR Apache-2.0)
read: code
read_parts: [crates/core/Cargo.toml; crates/core/src/lib.rs; crates/core/src/graph/mod.rs:1-80; crates/core/src/graph/adjacent.rs:1-20; crates/petgraph/src/lib.rs; rustworkx-core's use of the released visit traits (rustworkx-2026)]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: [rust-api-guidelines-2026, rustworkx-2026]
```

**Problem and contract.** The standard Rust graph crate; how it lets one algorithm run on
many graph types.

**How it works.** Released petgraph (0.8) has many small "visit" traits that algorithms
bound on (`NodeIndexable + IntoNodeIdentifiers + IntoNeighborsDirected + NodeCount + …`,
as rustworkx-core's `betweenness_centrality` shows). HEAD is a rewrite in progress:
`petgraph-core` (no_std, "bootstrap" lints, `publish = false`) defines a base `Graph`
trait with associated id and data types (GATs for node and edge data references) and
capability traits on top: `Successors`, `Predecessors`, `DirectedGraph`,
`UndirectedGraph`, `EditableGraph`, `StorableGraph` (graph/mod.rs:1-80,
adjacent.rs:1-20); the old crate is kept behind a `petgraph-old` feature.

**Results, with their conditions.** None.

**Limits.** HEAD is unfinished; conclusions about the new design are provisional.

**Takeaways for Everygraph.**
- Two Rust styles exist: many fine-grained capability traits (petgraph, rustworkx-core)
  and one concrete reference trait (`GraphRef` in api-sketch § 4, plus the edge-map
  `Source`). Fine-grained traits give generality at the cost of long bounds and
  compile-time monomorphization; petgraph itself is redesigning them. Everygraph's
  single trait is simpler and matches its one-engine design; keep it, and if external
  representations must plug in, add capability traits for what the planner needs
  (sequential lists, random access, in-lists) rather than per-algorithm bounds. Owner of
  the decision: r11.
- petgraph is not a dependency candidate for the core (in-memory, payload-oriented,
  mid-rewrite).

**Safe claims and do-not-claim.** Safe: "petgraph's HEAD is rewriting its trait design
into a petgraph-core crate (2026-11)". Do not describe the rewrite's final API.

**Citation leads.** petgraph 0.8 docs (visit module); graph crates survey on lib.rs.

**Decision proposed.** monitor.

## piccioni-2013-apiusability

```yaml
title: "An Empirical Study of API Usability"
authors: Marco Piccioni, Carlo A. Furia, Bertrand Meyer
year: 2013
venue: ESEM 2013
doi: 10.1109/ESEM.2013.14
fulltext: https://bugcounting.net/pubs/esem13.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2013-piccioni-apiusability.pdf sha256:e5c3c6dbf9fd61b30d059ab6741f462594067adc5b637b9711a84a25d9799e24
read: partial
read_parts: [abstract, §I, §II research questions, §III method (cognitive-dimensions interview and usability tokens), §VI summary of findings (A-C)]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (top candidate, linked to 14 seeds); DOI https://doi.org/10.1109/esem.2013.14
cites: [stylos-2007-constructors]
cited_by: []
```

**Problem and contract.** A study design for API usability that combines Clarke's
cognitive-dimensions interview with "usability tokens" tallied from screen recordings,
applied to a persistence library (Eiffel); 25 programmers (students, researchers,
professionals).

**Results, with their conditions.** Finding good, unambiguous names is hard because
programmers bring different terminologies; discovering relations between types costs
effort, so simple designs help, especially novices; all major usability flaws traced back
to documentation (signatures, comments, contracts); flexibility helps experts and
confuses novices; the one confusing argumentless constructor was confusing because its
documentation did not state the default behaviour. Contrary to Stylos and Clarke 2007,
constructors with arguments caused no particular difficulty here (§VI).

**Limits.** One library, one language, 25 participants; tokens coded by the authors.

**Takeaways for Everygraph.**
- Independent of the CMU group, it confirms naming and documentation as the main levers
  (with `horvath-2019-longtail`, `robillard-2009-hardtolearn`), and that the effect of
  required parameters is not settled (`stylos-2007-constructors`). Keep `reveal=` required.
- "Document every default": Everygraph's defaults that depend on the machine (`memory`
  half of free RAM, `threads` physical cores) and the † placeholders are documented in
  api-sketch § 2.4; the docstrings and the printed plan (the `budget` line says where the
  value came from) carry them. Keep the plan's "default:" wording.
- The method (cognitive-dimensions questions plus observed tokens) is a ready protocol for
  the agent-driven sessions of m8-08; r10 owns the evaluation-method question.

**Safe claims and do-not-claim.** Safe: "in a 25-programmer study, every major API
usability flaw traced to documentation". Do not generalize beyond one Eiffel library.

**Citation leads.** Clarke's questionnaire; Scheller and Kühn 2013/2015 (structural
measures); Zibran et al. 2011 (WCRE).

**Decision proposed.** adopt (supporting evidence for docs and defaults).

## polars-2026-pyapi

```yaml
title: "Polars Python API: lazy and eager frames, interruption, memory budget configuration, errors, stability marking (code)"
authors: Polars developers
year: 2026
venue: software (polars 2.2.0)
code: https://github.com/pola-rs/polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2 (MIT)
read: code
read_parts: [crates/polars-error/src/abort.rs:1-160; crates/polars-python/src/utils.rs:75-150; crates/polars-python/src/exceptions.rs:1-30; crates/polars-config/src/lib.rs:79-110, 850-890; py-polars/src/polars/config.py:935-990; py-polars/src/polars/lazyframe/frame.py:805-830, 2056-2100; py-polars/src/polars/exceptions.py:1-60; py-polars/src/polars/_utils/unstable.py:30-60]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
```

**Problem and contract.** How the most successful Rust-and-PyO3 data library answers the
same interface questions as Everygraph. r11 owns its out-of-core engine
(`polars-2026-ooc`) and plugins (`polars-2026-plugins`); this card is about the API.

**How it works.**
- **Lazy and eager.** `LazyFrame` builds a plan; `collect(engine="auto" | "in-memory" |
  "streaming" | …)` runs it (frame.py:2056-2100). `str(lf)` prints the naive plan and
  `repr(lf)` only the class and address: displaying never runs the query
  (frame.py:808-817). `explain()` returns the plan text.
- **Interruption.** Polars installs its own SIGINT handler (`signal_hook`) that sets a
  bit in a global atomic only while a "catcher" is active; kernels call the cheap
  `try_raise_polars_abort()` and unwind by a tagged panic, caught at the API boundary
  and turned into `KeyboardInterrupt` (abort.rs:5-160). Every long call goes through
  `enter_polars`, which releases the GIL and catches aborts (utils.rs:82-147). The same
  mechanism aborts a query whose spill exceeds the disk budget, reported as
  `ComputeError` naming `POLARS_OOC_DISK_BUDGET_MB` (utils.rs:144).
- **Memory budget.** Process-wide, not per call: `pl.Config.set_memory_budget(mb)`
  (marked unstable) or `POLARS_OOC_MEMORY_BUDGET_MB`; effective budget is the smaller of
  that and 0.8 × total memory; above it the streaming engine spills (config.py:965-990;
  polars-config lib.rs:82-95). Disk budget default 64 GB. A context manager
  (`with pl.Config(memory_budget=…)`) scopes it.
- **Errors.** One base `PolarsError(Exception)` with about 13 subclasses created in Rust
  (`ColumnNotFoundError`, `ComputeError`, `SchemaError`, …); they do not also derive from
  `ValueError` or `LookupError` (exceptions.rs:7-20).
- **Stability marking.** `@unstable()` marks functions; a warning `UnstableWarning` is
  issued only when `POLARS_WARN_UNSTABLE=1` (unstable.py:36-60).
- **Packaging.** `polars` is a pure-Python shim over `polars-runtime-32/64/compat`
  abi3 wheels of 45-52 MB (PyPI JSON, 2026-11-30; `pypi-wheels-2026`).

**Results, with their conditions.** None measured.

**Limits.** Read at a development commit.

**Takeaways for Everygraph.**
- Two valid interruption designs: Polars' own SIGINT flag (no GIL needed at checks) and
  DuckDB's and igraph's `PyErr_CheckSignals` under the GIL at chunk boundaries
  (`duckdb-python-2026`, `antonov-2023-igraph`). Everygraph chose the second (api-sketch
  § 2.9: no handler installed). Polars shows the first works at scale and costs one atomic
  load per check; it would remove the GIL round trip of rule C-4. Not urgent: C-4 checks
  are coarse. Monitor; revisit if the check shows up in profiles.
- Smooth degradation: Polars spills above the budget instead of refusing. Everygraph
  refuses before work when per-node state does not fit. Evidence for r1 and r11 on the
  owner's "use the budget smoothly" concern; on the API side, Polars exposes one
  process-wide budget plus a scoped context, while Everygraph has per-call `memory=`
  with defaults from `eg.open` and the environment. Everygraph's is finer; consider
  adding a scoped default (`with eg.config(memory="8GB"):`) only if dogfooding asks.
- "Display never computes" is shared by Polars' LazyFrame and api-sketch § 2.6.
- A runtime stability marker is a cheap way to ship ‡ names before the 0.1 freeze: an
  `eg.UnstableWarning`, silent by default. Where: api-sketch § 2.10. Cost: one decorator.
- Everygraph's exceptions mix in built-in bases (`ValueError`, `LookupError`,
  `FileExistsError`); Polars does not. Everygraph's choice lets generic `except
  ValueError` code work and should stay.

**Safe claims and do-not-claim.** Safe: "Polars sets its memory budget per process and
spills above it". Do not claim Polars has per-call memory limits.

**Citation leads.** pyo3-polars; the Polars streaming engine design notes; r11 cards.

**Decision proposed.** adopt (an unstable-name marker); monitor the rest.

## pypi-wheels-2026

```yaml
title: "Wheels of comparable Rust and C++ Python packages: sizes, tags and release workflows (PyPI JSON API and workflow files)"
authors: (data) PyPI; Polars, rustworkx, DuckDB, NetworKit, igraph and others
year: 2026
venue: PyPI JSON API (https://pypi.org/pypi/<name>/json), queried 2026-11-30; release workflows in clones
code: polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2 (.github/workflows/release-python.yml:39-44, 163-200, 255-300, 467-483; py-polars/pyproject.toml:36-48; py-polars/src/polars/_cpu_check.py:244-284; py-polars/src/polars/_plr.py:14-49); rustworkx @ 0175620ebb9579eb1766c398754334f18f37bede (.github/workflows/wheels.yml:30-56, 165-207)
read: code
read_parts: [PyPI JSON for 22 packages (script /home/tux/graphlab/scratch/r12/wheels.py); the workflow and loader lines above]
retrieved: 2026-11-30
area: r12-interfaces
record: none (data)
cites: [python-packaging-2026]
cited_by: []
```

**Problem and contract.** What size and shape of wheels the comparable packages ship,
and how they build them, to set m6-02's targets (wheel ≤ 5 MB, CPU dispatch, free
runners only).

**Results, with their conditions.** Latest release on 2026-11-30, manylinux x86_64 /
macOS arm64 wheel size:

| Package | Version | Tag | Linux x86_64 | macOS arm64 |
|---|---|---|---|---|
| polars-runtime-32 | 2.2.0 | cp311-abi3 | 52.1 MB | 45.6 MB |
| duckdb | 2.0.1 | cp311-cp311 (per version) | 24.9 MB | 18.0 MB |
| pyarrow | 26.0.1 | per version | 55.0 MB | 37.3 MB |
| networkit | 11.3 | per version | 12.3 MB | 10.1 MB |
| grafeo | 0.6.3 | cp312-abi3 | 8.9 MB | 8.1 MB |
| real_ladybug | 0.15.3 | per version | 7.8 MB | 4.0 MB |
| scikit-network | 0.33.5 | per version | 7.7 MB | 2.8 MB |
| igraph | 1.0.0 | cp39-abi3 | 5.7 MB | 2.0 MB |
| arro3-core | 0.9.1 | cp311-abi3 | 3.1 MB | 2.8 MB |
| rustworkx | 0.18.1 | cp310-abi3 | 2.4 MB | 2.1 MB |
| nanoarrow | 0.9.0 | per version | 1.2 MB | 0.9 MB |
| ruff (binary only) | 0.17.6 | py3-none | 10.6 MB | 9.6 MB |
| uv (binary only) | 0.13.10 | py3-none | 17.7 MB | 14.8 MB |

graph-tool has no wheels on PyPI. raphtory 0.18.5 ships a 97 MB macOS wheel and no
manylinux wheel in its latest release.

**How they build.**
- Polars: `polars` is a pure-Python package that depends on one of three runtimes:
  `polars-runtime-32` (default), `-64` (64-bit row index, extra `rt64`) and `-compat`
  (old CPUs, extra `rtcompat`) (pyproject.toml:36-48). x86-64 wheels are compiled with a
  fixed feature level (AVX2, FMA, BMI2… or SSE4.2-only for compat; release-python.yml:39-44),
  and a pure-Python CPUID check warns before the binary loads (_cpu_check.py:244-284).
  Linux arm64 builds use a larger paid runner (`linux-arm-large`). Trusted publishing
  (`id-token: write`, `pypa/gh-action-pypi-publish`).
- rustworkx: cibuildwheel on free hosted runners only (`ubuntu-latest`, `windows-latest`,
  `macos-15-intel`, `macos-15`, `ubuntu-26.04-arm`), a Pyodide wheel
  (`cibuildwheel --platform pyodide`, `cp314-pyodide_wasm32`), trusted publishing
  (wheels.yml:30-56, 165-207).

**Limits.** One release per package; sizes include debug info choices we did not inspect.

**Takeaways for Everygraph.**
- m6-02's 5 MB budget is in the range of rustworkx, arro3 and igraph, and far below
  Polars and DuckDB. ADR 0019's 525 KB is an unsourced estimate; the shipped wheel will
  grow with the viewer assets (m6-02, #75). Keep the budget, measure per release, and
  state it with the viewer included.
- rustworkx's workflow is the template under the owner's no-paid-CI rule: free arm64
  Linux runners exist (`ubuntu-26.04-arm`), and the Pyodide wheel costs one job.
- Polars' 32/64 runtime split is the packaging precedent for Everygraph's u32 vs u64
  node-id builds (D3, #114): one default wheel and an extra for the large build. Cost:
  doubles release builds; only when #114 lands (r8-scale).
- Polars chose fixed feature levels per wheel with a load-time check over runtime
  dispatch inside the binary; m6-02 asks for runtime dispatch. Either is defensible;
  runtime dispatch keeps one wheel and must be tested on a non-AVX2 runner (QEMU or
  `-C target-cpu=x86-64` builds in CI).

**Safe claims and do-not-claim.** Safe: the sizes in the table, with the date. Do not
compare install sizes as quality.

**Citation leads.** cibuildwheel docs; Polars "runtime" split announcement; PyPI
statistics on wheel downloads.

**Decision proposed.** adopt (template for m6-02; restate the size budget).

## python-packaging-2026

```yaml
title: "Python binary packaging in late 2026: abi3t (PEP 803), Emscripten wheels (PEP 783), attestations (PEP 740), PyO3 and maturin support"
authors: Python Steering Council and PEP authors (Viktorin, Goldbaum; Emscripten packaging authors; Lopes et al.); PyO3 and maturin developers
year: 2026
venue: Python Enhancement Proposals; software documentation and changelogs
fulltext: https://peps.python.org/pep-0803/ ; https://peps.python.org/pep-0783/ ; https://peps.python.org/pep-0740/ ; https://pyo3.rs/main/free-threading.html
code: https://github.com/PyO3/maturin @ 0796ba6b87ae6d0d769b35f735f1d4afaf7ab2f4 (Apache-2.0 OR MIT); Changelog.md:1-130, 363, 437, 440, 621; src/ci/mod.rs:40-110; src/util.rs:40-44; src/sbom.rs
read: full
read_parts: [PEP 803 and PEP 783: full reStructuredText sources read 2026-11-30 (python/peps main, local /home/tux/graphlab/scratch/r12/dl2/); PEP 740 through a WebFetch summary (status line quoted); PyO3 free-threading guide; maturin changelog and code lines listed; PyPI JSON of polars-runtime-32/64 2.2.0]
retrieved: 2026-11-30
area: r12-interfaces
record: none (standards and software)
cites: []
cited_by: [pypi-wheels-2026]
```

**Problem and contract.** What the packaging platform offers for Everygraph's wheels
(m6-02) and a later browser build (m9-01).

**How it works.**
- **PEP 803, "abi3t": Stable ABI for free-threaded builds.** Status Final (resolved
  2026-03-30), for CPython 3.15 and later. `PyObject` becomes opaque; one extension can
  target both ABIs with the wheel tag `abi3.abi3t`. Not available for 3.14t and earlier;
  free-threaded builds refuse plain abi3 extensions. It makes modules loadable, not
  thread-safe.
  The full text adds what the summary missed. The compatibility table: a
  `cp315-abi3.abi3t` wheel loads on 3.15+ only, GIL and free-threaded; `cp314-abi3.abi3t`
  is "reserved" and cannot be built with CPython's headers. An `abi3t` extension "will
  not be backwards-compatible with older CPython releases, neither at the source level
  nor in compiled form" (it needs PEP 793's `PyModExport`). So a package that supports
  3.10-3.14 needs **two** wheels per platform: `cp310-abi3` for GIL 3.10+ and
  `cp315-abi3.abi3t` for every 3.15+ interpreter. Free-threaded 3.15 refuses plain
  `abi3` extensions with a message and an exception.
- **PyO3**: free-threaded builds supported since 0.23; since 0.28 modules are assumed
  thread-safe by default (`gil_used = false`); `#[pyclass]` mutable borrows can raise
  "Already borrowed" under true concurrency. The main-branch guide still says abi3 is
  ignored for free-threaded builds; maturin's changelog shows abi3t support "on Python
  3.15 and PyO3 0.29" (maturin 1.14.0, #3113), so the guide lags the code. Polars' HEAD
  already enables `abi3-py311` and `abi3t-py315` together
  (py-polars/runtime/polars-runtime-64/Cargo.toml:15), but its released 2.2.0 runtime
  wheels on PyPI are `cp311-abi3` only (checked 2026-11-30): no project read here ships
  an `abi3t` wheel yet.
- **PEP 783, Emscripten packaging.** Status Accepted (2026-04-06). One platform tag per
  Emscripten ABI, each tied to one Python version (`pyemscripten_2026_0` for 3.14), so
  a Pyodide wheel is rebuilt for each Pyodide platform; there is no stable ABI there. Tag
  `pyemscripten_<year>_<patch>_wasm32`; PyPI accepts such wheels; **no `-pthread`**.
  maturin builds and uploads them (changelog 1.16: "upload emscripten wheels to pypi";
  `generate-ci` has an Emscripten platform, src/ci/mod.rs:40-108); rustworkx builds a
  Pyodide wheel with cibuildwheel (`rustworkx-2026`, wheels.yml:186).
- **PEP 740, digital attestations.** Final (2024-07-17); PyPI verifies attestations tied
  to Trusted Publishing identities. maturin adds them to its own releases and offers
  trusted-publishing options in `generate-ci` (changelog 1.14.1 #3230, #3176).
- **Reproducibility.** maturin honours `SOURCE_DATE_EPOCH` for sdists
  (source_distribution/mod.rs:959-971) and sorts external libraries for wheel
  reproducibility (#2261); it also writes SBOMs (src/sbom.rs). Bit-reproducible wheels
  are not claimed.

**Results, with their conditions.** None measured.

**Limits.** PEP 740 read through a fetch tool; PyO3 docs lag the release; free-threaded
safety of Everygraph's `#[pyclass]` types not checked.

**Takeaways for Everygraph.**
- ADR 0019's "what would change our mind" (free-threaded CPython needs per-version
  wheels) is now answered: build two stable-ABI wheels per platform: `cp310-abi3` (GIL
  3.10+) and `cp315-abi3.abi3t` (all 3.15+, GIL and free-threaded), with PyO3 ≥ 0.29.
  Only 3.13t and 3.14t would need per-version wheels, and they can be skipped. (The
  first version of this card said "one wheel per platform"; the full PEP text shows an
  `abi3t` build cannot load on 3.14 or earlier.) Where: ADR 0019, m6-02 scope (replace
  "separate free-threaded wheels"). Test: import and run the story-10 script on 3.15t.
  Everygraph's module already builds with PyO3 0.30 (crates/everygraph-py/Cargo.toml),
  so it declares itself free-threading safe by PyO3's default; both its classes are
  `#[pyclass(frozen)]` (graph.rs:248, table.rs:138), which suits that. No test runs it
  on a free-threaded interpreter yet; the progress callback path (run.rs) and the
  future `Map` widget state are the parts to review.
- A Pyodide wheel is a cheap second browser path beside #108: it runs Everygraph inside
  JupyterLite or a Pyodide page with the Python API, single-threaded by rule. Where: new
  issue under M9, linked to #108 and ADR 0022. Cost: one CI job; the core's no-thread
  build already exists for wasm32 (ADR 0002). Test: story 10 in Pyodide.
- Trusted publishing plus PEP 740 attestations cost no money on GitHub's hosted runners
  and answer the supply-chain part of m8-08; `cargo auditable` and SBOMs are the Rust
  side (r7-trust owns the threat model).

**Safe claims and do-not-claim.** Safe: "PEP 803 (Final) defines a stable ABI for
free-threaded CPython from 3.15". Do not claim PyO3 releases support it without checking
the PyO3 version actually used.

**Citation leads.** PEP 703, 779 (free-threading phases); PEP 817/825 (wheel variants);
cibuildwheel docs; pyodide-build.

**Decision proposed.** adopt (abi3.abi3t plan in m6-02 and ADR 0019); experiment
(Pyodide wheel).

## pythongraphblas-2026

```yaml
title: "python-graphblas: deferred expressions assigned with `<<`, and a recorder of the native calls (code)"
authors: python-graphblas developers (Erik Welch, Jim Kitchen and contributors)
year: 2026
venue: software (python-graphblas HEAD)
code: https://github.com/python-graphblas/python-graphblas @ c23dc85066f3715b1d77337b027b9c6923bbb6a7 (Apache-2.0); graphblas/core/expr.py:273-330, 497-560; graphblas/core/recorder.py:34-60
read: code
read_parts: [the lines above]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
```

**Problem and contract.** A Pythonic API over SuiteSparse:GraphBLAS that keeps the C
API's control over masks, accumulators and output placement.

**How it works.** Operations build expression objects without computing
(`A.mxm(B)`, `A @ B`); they run when assigned into an existing object
(`C << A.mxm(B)`, with optional mask and accumulator) or materialized with `.new()`
(expr.py:273-330, 497-530). Expressions have their own text and HTML forms that show the
expression, not values (expr.py:542-560). A `Recorder` context manager captures the
GraphBLAS C calls issued (`'GrB_mxm(C, NULL, NULL, GrB_PLUS_TIMES_SEMIRING_INT64, A, B,
NULL)'`) (recorder.py:34-48).

**Results, with their conditions.** None.

**Limits.** A thin, expert-oriented layer; graph algorithms live in graphblas-algorithms
(r6).

**Takeaways for Everygraph.**
- A recorder of the engine calls is a cheap reproducibility and teaching aid: Everygraph
  already has its equivalent in the plan document and the provenance stored with each
  result (api-sketch § 2.8, `Table.meta`). The CLI-equivalent line in every `Way`
  (`command` beside `python`, § 2.7) goes further: each Python call has its command-line
  twin. Consider a "show the command" helper on results (`t.meta["command"]`) for
  sharing; small. Monitor.
- Deferred expressions with explicit materialization (`<<`, `.new()`) suit experts; the
  api-sketch's eager results are the better default for Everygraph's users (Choice 4).

**Safe claims and do-not-claim.** Safe: "python-graphblas defers operations until `<<` or
`.new()`". Do not claim performance.

**Citation leads.** SuiteSparse:GraphBLAS (Davis, TOMS 2019 and 2023); LAGraph.

**Decision proposed.** monitor.

## raasveldt-2017-hostage

```yaml
title: "Don't Hold My Data Hostage: A Case For Client Protocol Redesign"
authors: Mark Raasveldt, Hannes Mühleisen
year: 2017
venue: PVLDB 10(10)
doi: 10.14778/3115404.3115408
fulltext: https://www.vldb.org/pvldb/vol10/p1022-muehleisen.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2017-raasveldt-hostage.pdf sha256:ece46e5c95a9b24667043ede938803f473c912fa3b5c9f06477a2801b7197a19
read: partial
read_parts: [abstract, §1, §2 intro, §3 row/column-wise and chunk size, §5 and 5.1, Fig. 1]
retrieved: 2026-11-30
area: r12-interfaces
record: doi:10.14778/3115404.3115408
cites: []
cited_by: [kohn-2022-duckdbwasm]
```

**Problem and contract.** Moving a large result from a database to a client program is
slow; the paper measures why and proposes a protocol.

**How it works.** Measures `SELECT * FROM lineitem` over ODBC across systems (Fig. 1)
and splits the cost into serialization, transfer and deserialization (§2). Proposes
chunks of rows encoded column-major, so a client caches one chunk, with light
compression chosen by heuristics (§3, §4).

**Results, with their conditions.** Fig. 1 (same machine, one table): netcat moves the
data in 10.25 s; MySQL 101.3 s, DB2 170.9 s, "DBMS X" 189.6 s. The proposed protocol is
about an order of magnitude faster than the state of the art on their data sets (§4,
§5). Per-row overhead and (de)serialization dominate (§5).

**Limits.** About client-server protocols; an in-process library has no socket. Old
systems and versions.

**Takeaways for Everygraph.**
- The motivating fact behind DuckDB's in-process design, and behind ADR 0019's zero-copy
  Arrow exchange: the result hand-over can cost more than the query. Everygraph's tables
  are lazily materialized handles streamed in batches (api-sketch § 3.4): column-major
  chunks, exactly the paper's recommended shape. Keep it.
- The identifier column is the one column that cannot be zero-copy (it is decoded from
  the dictionary). For a 212 M-node result the `node` column dominates the hand-over.
  Cheapest test: time `pa.table(g.pagerank())` with and without the `node` column on lj
  and twitter, exploratory.

**Safe claims and do-not-claim.** Safe: "result transfer can dominate query time for
large results (Raasveldt and Mühleisen 2017)". Do not quote their absolute times for
in-process exchange.

**Citation leads.** ConnectorX (VLDB 2022); Arrow Flight; ADBC.

**Decision proposed.** adopt (rationale only); experiment on the identifier column.

## ripgrep-2026

```yaml
title: "ripgrep: exit statuses, closed pipes, JSON Lines output, generated man page and completions (code)"
authors: Andrew Gallant and contributors
year: 2026
venue: software (ripgrep, HEAD)
code: https://github.com/BurntSushi/ripgrep @ 3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f (MIT OR Unlicense)
read: code
read_parts: [crates/core/main.rs:43-100, 129, 214, 264, 333, 341-381; crates/core/flags/defs.rs:2401-2445; crates/printer/src/json.rs:145, 385-450]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: [clig-2026]
```

**Problem and contract.** A widely used Rust command line whose conventions users carry
into other tools.

**How it works.**
- Exit statuses: 0 a match, 1 no match, 2 an error (main.rs:93-100). A broken pipe ends
  with 0 and no message, because Rust ignores SIGPIPE and gets an I/O error instead; the
  code walks the error chain for `BrokenPipe` (main.rs:46-63).
- `--json` streams **JSON Lines**: one object per line with a `type` of `begin`, `match`,
  `context`, `end` or `summary` (json.rs:145, 385-450). Output can be as large as the
  search.
- `--generate man|complete-bash|complete-zsh|complete-fish|complete-powershell|
  complete-nushell` writes the man page and completions from the same flag definitions
  that produce `-h` and `--help` (defs.rs:2401-2445; main.rs:367-381).

**Results, with their conditions.** None measured.

**Limits.** A search tool; its 1 = "nothing found" convention is grep's, not general.

**Takeaways for Everygraph.**
- Closed pipe → 0, quietly: same as `design/DECISIONS.md` "A closed pipe" and
  crates/everygraph-cli/src/table.rs (piped writer). Confirmed practice.
- Everygraph's `--json` prints one bounded document (first rows; the full data by
  `--out`, api-sketch § 5.3). ripgrep streams JSON Lines instead. For results, a bounded
  document plus Parquet is right at graph scale. For **progress**, the CLI exposes no
  machine stream: ux-contract § 9 item 12 says machine-readable progress is the Python
  event stream only, though the events already exist as JSON objects (golden
  transcripts store them one per line, ux-contract § 8). A `--events FILE|-` option
  writing those objects as JSON Lines would serve workflow engines, the desktop shell
  (m9-06) and GUIs without new design. Where: m8-12. Cost: small. Test: the S-1 test
  with the events file validated against the § 4.6 schemas.
- Man page and completions generated from the one definition of the flags: m8-12 plans
  it from `clap`; ripgrep shows a `--generate` subcommand is enough, no build-time step.

**Safe claims and do-not-claim.** Safe: "ripgrep exits 0 on a broken pipe and streams
JSON Lines with --json". Do not claim its exit codes as a standard.

**Citation leads.** clig.dev; the JSON Lines specification; sysexits.h.

**Decision proposed.** experiment (`--events` JSON Lines on the CLI).

## robillard-2009-hardtolearn

```yaml
title: "What Makes APIs Hard to Learn? Answers from Developers"
authors: Martin P. Robillard
year: 2009
venue: IEEE Software 26(6), 27-34
doi: 10.1109/MS.2009.193
fulltext: https://www.cs.mcgill.ca/~martin/papers/software2009a.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2009-robillard-hardtolearn.pdf sha256:f2206f981e11caa55442dbdce89b118138924a192d69290dc62e1ee34666b3a6
read: full
read_parts: [all sections, Table 1, Fig. 1]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (the query returned doi:10.1109/MS.2009.116 for the 2011 reprint; DOI to confirm in references.bib)
cites: []
cited_by: [myers-2016-apiusability]
```

**Problem and contract.** What obstacles do professional developers meet when they learn
an API? Survey of 1,000 randomly sampled Microsoft developers (83 replied, 80 usable,
54 distinct APIs), then interviews.

**How it works.** Open questions, coded into categories (Table 1): resources, structure,
background, technical environment, process.

**Results, with their conditions.** 78% learn by reading documentation, 55% by code
examples, 34% by experimenting (respondents). Resources topped the obstacles: 50 of 74
respondents named at least one resource obstacle. Documentation must include good
examples, be complete, support many use cases, be in the desired format, and explain
the high-level design and its rationale. Examples hinder when their tacit purpose does
not match the reader's goal.

**Limits.** One company, 8% response, self-report, 2009.

**Takeaways for Everygraph.**
- Design intent belongs in user documentation: why the API refuses instead of degrading,
  why graphs are immutable, why results are cached in the file, why `reveal=` has no
  default. Today these reasons live in ADRs and `design/DECISIONS.md`, not in the user
  docs. Where: m8-02 docs site ("concepts" pages); m7-10 tutorials. Cost: writing.
- The ten user stories already serve as task-aligned examples; Robillard's mismatch
  warning argues for keeping each example tied to a stated goal.

**Safe claims and do-not-claim.** Safe: "in a Microsoft survey, documentation and
examples were the most cited obstacles to learning an API". Do not generalize the
percentages beyond that sample.

**Citation leads.** Robillard and DeLine 2011 (EMSE, follow-up field study); Uddin and
Robillard 2015 (documentation problems).

**Decision proposed.** adopt (concept pages that state design intent, in m8-02).

## rust-api-guidelines-2026

```yaml
title: "Rust API Guidelines checklist, applied to Everygraph's Rust embedding API (api-sketch § 4) and its crates"
authors: Rust library team (API guidelines)
year: 2026
venue: online guidelines (rust-lang.github.io/api-guidelines)
fulltext: https://rust-lang.github.io/api-guidelines/checklist.html
read: secondary
read_parts: [the checklist (WebFetch, item codes verified); Everygraph: docs/api-sketch.md § 4 (lines 1748-2107); crates/everygraph-kernels/src/pagerank.rs:145-195; crates/everygraph-kernels/src/lib.rs:78-88; grep of #[non_exhaustive] in crates/; Cargo.toml workspace version and publish]
retrieved: 2026-11-30
area: r12-interfaces
record: none (guidelines)
cites: [petgraph-2026, rustworkx-2026]
cited_by: []
```

**Problem and contract.** The Rust community's checklist for library APIs, used as a
heuristic evaluation of § 4 before any crate is published.

**How it works.** Items grouped as interoperability (C-COMMON-TRAITS, C-SEND-SYNC,
C-GOOD-ERR), predictability (C-METHOD, C-CTOR), flexibility (C-INTERMEDIATE,
C-CALLER-CONTROL, C-GENERIC, C-OBJECT), type safety (C-NEWTYPE, C-CUSTOM-TYPE, C-BUILDER),
dependability (C-VALIDATE, C-DTOR-FAIL), future proofing (C-SEALED, C-STRUCT-PRIVATE,
C-NEWTYPE-HIDE), necessities (C-STABLE: "public dependencies of a stable crate are
stable"; C-PERMISSIVE), documentation (C-CRATE-DOC, C-FAILURE, C-RELNOTES).

**Results, with their conditions.** Heuristic check of Everygraph today:
- **C-STRUCT-PRIVATE / future proofing.** § 4's parameter structs (`PageRank`, `Read`,
  `Communities`, `PathParams`, `Run`) have public fields; in code, `PageRank` has public
  fields and `Default` and no `#[non_exhaustive]` (pagerank.rs:153-176), and § 4 already
  lists fields the code lacks (`weight`, `precision`). Adding a field breaks every caller
  that writes a struct literal without `..Default::default()`. 71 items in the
  workspace use `#[non_exhaustive]`, so the tool is known. Fix before publishing:
  `#[non_exhaustive]` plus `Default` (callers mutate a default), or builders (C-BUILDER).
- **C-STABLE.** § 4 says result columns are "Arrow-compatible buffers" and the Python
  crate depends on `arrow-* = "58"`. If a published crate's public types come from
  arrow-rs (a new major version every few weeks), its API breaks with each arrow bump.
  Keep arrow types out of the public Rust API (own `Table`/`Column` types, with an
  `arrow` feature for conversions), as § 4 sketches.
- **C-SEALED vs extension.** `GraphRef` is the trait algorithms run on. Sealing it
  freezes the set of graph kinds; leaving it open is what "running directly on external
  representations (Arrow CSR, Icebug, GraphAr)" (QUESTIONS.md, the engine) needs. A
  decision for r11's architecture note; § 4 says nothing.
- **C-CUSTOM-TYPE.** `components(g, strong: bool, run)` and `save(…, overwrite: bool, …)`
  take bare booleans; enums read better at call sites. Low cost.
- **C-GOOD-ERR.** `Error::Storage(Box<dyn Error + Send + Sync>)` hides `OutputExists`,
  `CorruptFile` and I/O errors behind a box so `everygraph-core` stays free of file types
  (D2); callers must downcast to tell them apart. Acceptable, but document the downcast
  targets (C-FAILURE).
- **Facade crate.** Workspace version 0.0.0, `publish = false`; § 7 notes that no crate
  gives a Rust user "everything". Polars and DataFusion publish a facade crate with a
  prelude over sub-crates (r11: `datafusion-2026-extension-traits`). m8-08 plans
  `cargo install everygraph-cli` only; decide whether an `everygraph` facade crate is a
  0.1 deliverable.

**Limits.** A checklist, not evidence of user benefit.

**Takeaways for Everygraph.** The Rust API is "unstable in 0.1" (api-sketch § 2.10), so
none of this blocks 0.1; but C-STABLE (arrow types) and C-STRUCT-PRIVATE are cheap now
and costly after users exist. Where: api-sketch § 4 and m8-08. Test: `cargo semver-checks`
in CI from the first published version.

**Safe claims and do-not-claim.** Safe: "the Rust API Guidelines ask for private fields
or non-exhaustive structs and stable public dependencies". Do not claim the guidelines
are mandatory.

**Citation leads.** cargo-semver-checks; RFC 1105 (API evolution); RFC 2008
(`non_exhaustive`).

**Decision proposed.** adopt (non-exhaustive parameter structs and no arrow types in the
published Rust API); defer the facade crate to the 0.1 scope decision.

## rustworkx-2026

```yaml
title: "rustworkx and rustworkx-core: a Rust graph library with a PyO3 Python layer (code)"
authors: Qiskit / rustworkx developers
year: 2026
venue: software (rustworkx 0.18.1; rustworkx-core 0.18)
code: https://github.com/Qiskit/rustworkx @ 0175620ebb9579eb1766c398754334f18f37bede (Apache-2.0)
read: code
read_parts: [JOSS paper (Treinish et al. 2022, doi:10.21105/joss.03968; local /home/tux/graphlab/papers/r12-interfaces/2022-treinish-rustworkx.pdf sha256:fc1a51c7b4736c20c3f5cfca70321cc669445e2ccbd60aa1f2f0f3c115ee7fbd) in full; Cargo.toml:6-80; src/lib.rs:195-210; src/link_analysis.rs:96-110; src/iterators.rs (count of return-type macros); rustworkx/__init__.py:951-960; rustworkx-core/src/lib.rs:1-90; rustworkx-core/src/centrality.rs:70-85; grep for GIL release]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
```

**Problem and contract.** The closest analogue to Everygraph's binding layer: graph
algorithms in Rust on petgraph, exposed to Python with PyO3, and also offered to Rust
users as a separate crate.

**How it works.**
- Two crates: `rustworkx-core`, generic algorithms over petgraph's visit traits
  (`betweenness_centrality<G: NodeIndexable + IntoNodeIdentifiers + …>`,
  centrality.rs:70-85), plus extension traits that add methods to petgraph types
  (lib.rs:58-90); and the PyO3 crate, whose graph is
  `StableGraph<Py<PyAny>, Py<PyAny>>`: node and edge payloads are Python objects
  (src/lib.rs:201).
- One abi3 wheel per platform: `pyo3` with `abi3-py310` (Cargo.toml:73-74); wheels of
  2.1-2.4 MB (PyPI, `pypi-wheels-2026`).
- Results are custom Rust-backed mapping and sequence types (`CentralityMapping`,
  `NodeIndices`, …; 27 macro-generated return types in iterators.rs), not Arrow tables.
- Weights are given as Python callables called per edge (`weight_fn`,
  link_analysis.rs:96-106).
- No `allow_threads` or `detach` anywhere in src/ (grep): long calls hold the GIL.
- `networkx_converter(G)` converts from NetworkX (`__init__.py:951`); no NetworkX
  backend.

**Results, with their conditions.** None measured here.

**Limits.** In memory only; Python payloads per node cost memory and block parallel
access from Python.

**Takeaways for Everygraph.**
- A separate "core" crate for Rust users is how rustworkx serves both audiences; it pays
  with petgraph's trait-heavy signatures. Everygraph's § 4 instead names one concrete
  `GraphRef` trait and parameter structs; simpler for users, fewer generic instantiations
  (see `rust-api-guidelines-2026` and `petgraph-2026`).
- Per-edge Python callables for weights and Python-object payloads are exactly what
  api-sketch constraint 1 forbids; rustworkx shows the cost is accepted by its users
  (quantum-circuit graphs are small). For Everygraph's scale, keep weights as columns.
- Releasing the GIL is a real difference from rustworkx and igraph and is worth stating
  in the comparison page.
- Custom mapping types vs Arrow tables: Everygraph's tables flow into Polars and DuckDB
  without code; rustworkx results need conversion. Keep Choice 4.

**Safe claims and do-not-claim.** Safe: "rustworkx ships one abi3 wheel per platform and
does not release the GIL in its algorithms (code, 2026-11)". Do not claim rustworkx is
slow; not measured here.

**Paper (JOSS 2022).** The authors' statement: rustworkx keeps "the ease of use of
NetworkX without sacrificing performance"; it is "not a drop-in replacement for
NetworkX" and offers a conversion guide instead; payloads are any Python objects,
reached through callbacks; node and edge indices are stable across removals.

**Citation leads.** petgraph; the rustworkx NetworkX conversion guide.

**Decision proposed.** monitor.

## staudt-2016-networkit

```yaml
title: "NetworKit: A tool suite for large-scale complex network analysis"
authors: Christian L. Staudt, Aleksejs Sazonovs, Henning Meyerhenke
year: 2016
venue: Network Science 4(4), 508-530 (arXiv 1403.3005, v4)
doi: 10.1017/nws.2016.20
arxiv: 1403.3005
fulltext: https://arxiv.org/pdf/1403.3005
local: /home/tux/graphlab/papers/r12-interfaces/2014-staudt-networkit.pdf sha256:b7fba3e11ff8b91f96980d71543ccce36aaa4bb2bc194b7259e122c9294ab36d
code: https://github.com/networkit/networkit @ 0c622017978899c9e8dfc052ee16ae62d935990d (MIT)
read: partial
read_parts: [§1-2, §3.4, §6, §7, §8.2 (memory and I/O paragraphs), §9; code: networkit/base.pyx:21-65, include/networkit/base/Algorithm.hpp, include/networkit/centrality/Centrality.hpp:20, networkit/cpp/auxiliary/SignalHandling.cpp]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:1403.3005; doi:10.1017/nws.2016.20
cites: []
cited_by: [angriman-2022-networkit]
```

**Problem and contract.** The design of NetworKit: a C++/OpenMP core with a Cython layer
and a Python front end, for interactive analysis of large networks in memory.

**How it works.** Two layers (§2.2, Fig. 1): C++ data structures and algorithms, Cython
wrappers, a "task-oriented" Python layer of about 4,000 lines over 45,000 lines of C++.
Algorithms are objects: construct with parameters, call `run()`, read the result
(`scores()`, `ranking()`). The C++ base class `Algorithm` holds only `run()` and
`hasFinished()`; `Centrality : Algorithm` holds the shared code, so a new centrality is
one subclass and gets derived measures (centralization, assortativity) "almost for free"
(§3.4). In the code, `Algorithm.run()` drops the GIL (`with nogil`, base.pyx:48).
Interruption is opt-in per algorithm: a RAII `SignalHandler` installs a SIGINT handler and
the algorithm polls `assureRunning()` (SignalHandling.cpp); 32 non-test source files use
it. Network profiles (§6.2) assemble many kernels into one report for Jupyter, HTML or
LaTeX: size, density, centrality distributions, their rank correlations, and the size
distributions of components, communities and k-shells. A node-link drawing is absent on
purpose.

**Results, with their conditions.** uk-2002 (260 M edges) occupies 9 GB in NetworKit,
93 GB in igraph and 14 GB in graph-tool (§8.2; 2014-era versions, machine in §8.1). The
authors note that loading a large graph "often takes far longer than the actual analysis"
(§8.2, GML input).

**Limits.** In-memory only. The three-step object pattern is verbose for one-off calls.
Interruption covers only the algorithms that poll it. The benchmark versions are old.

**Takeaways for Everygraph.**
- Network profile = the "graph profile in one call" of `m6-09-api-gaps`: a published,
  used precedent, with a list of contents. Where: m6-09. Cost: assembling kernels that
  0.1 has. Test: the profile of lj in one call within a few times the sum of its kernels.
- A base class with shared derived measures is the extension pattern r11 asks about:
  adding a centrality touches one subclass. Compare with Everygraph's registry (r11).
- Opt-in interruption is a known weakness: Everygraph's rule C-4 (every kernel checks at
  chunk boundaries) is stricter and should stay.
- Loading dominates analysis at scale: the same reason api-sketch constraint 3 makes
  loading through Everygraph the easy path.

**Safe claims and do-not-claim.** Safe: "NetworKit ships a one-call network profile";
"NetworKit's interruption is per algorithm". Do not quote the 2014 memory figures as
current.

**Citation leads.** Angriman 2022 (update); Koch et al. 2016 (NetworKit vs distributed
systems); Gephi streaming module.

**Decision proposed.** adopt (profile as precedent for m6-09); monitor the rest.

## stylos-2007-constructors

```yaml
title: "Usability Implications of Requiring Parameters in Objects' Constructors"
authors: Jeffrey Stylos, Steven Clarke
year: 2007
venue: ICSE 2007, 529-539
doi: 10.1109/ICSE.2007.92
fulltext: http://www.cs.cmu.edu/~NatProg/papers/Stylos2007CreateSetCall.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2007-stylos-constructors.pdf sha256:16a5c02f69c44d271d8700f1f8655d79a462eb3fc9abcd9d816bc5a530b5620b
read: partial
read_parts: [abstract, §1, §3 method and participants]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (DOI to confirm in references.bib)
cites: []
cited_by: [myers-2016-apiusability]
```

**Problem and contract.** Do required constructor parameters guide programmers, or hinder
them? Thirty professional programmers (personas: opportunistic, pragmatic, systematic)
used .NET APIs in both styles, think-aloud, 2 h 15 min sessions (§3).

**Results, with their conditions.** Contrary to the hypothesis, all three personas
preferred and were more effective with "create-set-call" (an empty object, then
properties) than with required constructor parameters; required parameters caused
"premature commitment" (abstract, §1).

**Limits.** C#/VB, 2007 tools; the paper measures learning, not long-term use.

**Takeaways for Everygraph.**
- `m.export(path, reveal=…)` deliberately has a required parameter with no default
  (api-sketch § 3.8). This is premature commitment on purpose: a privacy forcing function.
  The evidence says it costs learners time; the error message with two ways forward
  (api-sketch § 3.8) is the mitigation and should stay. No change.
- Rust parameter structs with public fields and `Default` (api-sketch § 4) are the Rust
  analogue of create-set-call and fit this evidence; the semver risk is separate
  (`rust-api-guidelines-2026`).

**Safe claims and do-not-claim.** Safe: "professionals preferred optional-then-set to
required constructor parameters in a .NET study (n = 30)". Do not stretch to keyword
arguments in Python, which the study did not test.

**Citation leads.** Clarke's cognitive dimensions work at Microsoft.

**Decision proposed.** monitor.

## stylos-2007-designspace

```yaml
title: "Mapping the Space of API Design Decisions"
authors: Jeffrey Stylos, Brad Myers
year: 2007
venue: VL/HCC 2007
doi: 10.1109/VLHCC.2007.44
fulltext: http://www.cs.cmu.edu/~NatProg/papers/Stylos2007APIDesignDecisions.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2007-stylos-designspace.pdf sha256:d4d7db572194455ef65019c4668be614e29e3769ddacb6259fca7f6b4848baf4
read: partial
read_parts: [abstract, §1-2 terminology, §6 the space of design decisions (Fig. 1, 3)]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (linked to 9 seeds); DOI https://doi.org/10.1109/vlhcc.2007.44
cites: []
cited_by: [myers-2016-apiusability]
```

**Problem and contract.** A map of the decisions an API designer makes (architecture,
class and method level, naming, parameters, errors, documentation, tools) and the quality
attributes each affects: performance, power (expressiveness, extensibility,
evolvability) and usability (learnability, productivity, error prevention).

**Results, with their conditions.** A taxonomy built from expert guideline books and
language constructs; no measurements.

**Limits.** Java and C# focus; a framing paper.

**Takeaways for Everygraph.** The api-sketch already records each decision with its
reason (§ 9, DECISIONS.md), which is what the map recommends making explicit. The
quality-attribute split (performance, power, usability) is a useful column for the
pre-launch heuristic review (T12). No change.

**Safe claims and do-not-claim.** Safe: "API design decisions trade performance, power
and usability (Stylos and Myers 2007)". Nothing more.

**Citation leads.** Bloch 2006; Henning 2007 (API: Design Matters, ACM Queue).

**Decision proposed.** monitor.

## stylos-2008-placement

```yaml
title: "The implications of method placement on API learnability"
authors: Jeffrey Stylos, Brad A. Myers
year: 2008
venue: FSE 2008 (16th ACM SIGSOFT International Symposium on Foundations of Software Engineering)
doi: 10.1145/1453101.1453117
fulltext: https://www.cs.cmu.edu/~NatProg/papers/FSE2008-p105-stylos.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2008-stylos-methodplacement.pdf sha256:1398fcf2c641383be0c555383cf6ee08ee1efb978dcdcc39fea6c7834a13f03b
read: full
read_parts: [§1-7, Fig. 2]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/1453101.1453117
cites: []
cited_by: [myers-2016-apiusability]
```

**Problem and contract.** Does it matter on which class a method sits? Controlled study of
three APIs, each in two versions: the method on a helper class (A), or on the class
programmers start from (B).

**How it works.** Ten Java programmers (1-11 years, median 3), randomly assigned per task,
30 minutes per task, think-aloud, real APIs (email, web authentication) and a nonsense one
("thingies"). Time to combine objects measured with the time to find the starting class
factored out (§4-5).

**Results, with their conditions.** Programmers converged on the same starting classes and
were 2.4-11.2× faster in version B: email 11.2 vs 1 minute; web 15.2 vs 2 minutes;
thingies 6.8 vs 2.8 minutes; Wilcoxon rank-sum p < 0.05 for each task (§5). In A, two of
five did not finish two of the tasks. Causes: not finding an expected method made people
doubt a correct starting class; they had to realize another class was needed, then find
it (§6).

**Limits.** n = 10, all male, Java and Javadoc in 2008; IDE completion and search have
changed; small effect sizes cannot be estimated reliably.

**Takeaways for Everygraph.**
- Supports approved Choice 3 (algorithms as methods on the graph, found with Tab): the
  `Graph` is the starting object. Where: `design/preview/api.md` Choice 3. No change.
- The same rule applies to the other objects users hold. A user holding `c =
  g.communities()` will look on `c` for "analyse community 4"; today that needs
  `g.subgraph(c[4])`, a method on another object. Cheap mitigations already partly
  present: `Table.on_map()`, `Path.on_map()`. Candidates: `c[i].view()` or `c[i].subgraph()`
  returning the view; `pr.top(100).on_map()`. Where: m6-10, m6-09. Test: an agent-driven
  cognitive walkthrough of story 7 starting from `c`.
- Module functions that take the graph (`eg.from_edges`, `eg.read`) are fine: they are
  where a user starts before a graph exists.

**Safe claims and do-not-claim.** Safe: "in a controlled study (n = 10), placing the
method on the starting class made programmers 2.4-11.2× faster at the combining step".
Do not claim a general speed-up factor.

**Citation leads.** Stylos and Clarke ICSE 2007 (required constructor parameters); Ellis
et al. ICSE 2007 (factory pattern); Clarke's Cognitive Dimensions of APIs; Stylos 2009
thesis.

**Decision proposed.** adopt (supports Choice 3); experiment (methods on `Community` and
result tables that lead back to the graph).

## stylos-2008-sap

```yaml
title: "A Case Study of API Redesign for Improved Usability"
authors: Jeffrey Stylos, Benjamin Graf, Daniela K. Busse, Carsten Ziegler, Ralf Ehret, Jan Karstens
year: 2008
venue: VL/HCC 2008
doi: 10.1109/VLHCC.2008.4639083
fulltext: http://www.cs.cmu.edu/~NatProg/papers/Stylos2008SAPCaseStudy.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2008-stylos-sap.pdf sha256:3e6579bf8f754e59ec997521dbf7d1657be792e841827ce8d7954b88a5f2a931
read: full
read_parts: [all sections]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (linked to 10 seeds); DOI https://doi.org/10.1109/vlhcc.2008.4639083
cites: []
cited_by: [myers-2016-apiusability]
```

**Problem and contract.** SAP's business-rules API (BRFplus) was hard for application
developers; the team designed a task-level wrapper with user-centred methods and tested
it.

**How it works.** Stakeholder interviews, requirements sessions and a pseudo-code study
(six participants wrote the code they would expect: high-level, about a dozen lines, rules
as tables); a wrapper API from that; a think-aloud evaluation.

**Results, with their conditions.** Six remote participants, 90 minutes: five finished the
first task, four the first two, three all three. A BRFplus developer with intimate
knowledge of the original API needed 120 minutes for the same tasks on it. No controlled
comparison.

**Limits.** Small, informal, one company.

**Takeaways for Everygraph.**
- Everygraph's Python layer is such a task-level wrapper over the Rust API (api-sketch
  § 4 mirrors § 3 by design). The pseudo-code (natural programming) step is cheap to run
  with agents before the 0.1 freeze: give the ten stories without the API and compare the
  code written with ours (formative only; r10 for method). Where: m8-08.

**Safe claims and do-not-claim.** Safe: "a task-level wrapper designed from users'
pseudo-code let most of six developers finish tasks an expert needed 120 minutes for on
the original API". Do not present it as a controlled result.

**Citation leads.** Natural programming (Myers, Pane, Ko 2004).

**Decision proposed.** adopt (an elicitation step in m8-08).

## wasm-platform-2026

```yaml
title: "The WebAssembly platform for a Rust engine in late 2026: browser feature support, Rust targets, and the wasm-bindgen toolchain after the rustwasm organization closed"
authors: WebAssembly community group (feature data); Rust project (target documentation; Inside Rust blog, Alex Crichton)
year: 2026
venue: feature table (WebAssembly/website features.json), rustc platform-support page, Inside Rust blog post of 2025-07-21; GitHub API
fulltext: https://raw.githubusercontent.com/WebAssembly/website/main/features.json ; https://doc.rust-lang.org/nightly/rustc/platform-support/wasm32-unknown-unknown.html ; https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org/
read: secondary
read_parts: [features.json (downloaded 2026-11-30 to /home/tux/graphlab/scratch/r12/dl/, parsed for 9 features and all engines); the Rust target page and the blog post through WebFetch; gh api repos/rustwasm/wasm-pack and wasm-bindgen/wasm-bindgen (redirect, archived flag, last push)]
retrieved: 2026-11-30
area: r12-interfaces
record: none (platform data)
cites: [kohn-2022-duckdbwasm, haas-2017-wasm]
cited_by: []
```

**Problem and contract.** Which platform facts ADR 0022 and `m9-01-browser-tier` rest on
have changed since the lab experiment.

**How it works / results.** From features.json (first version with the feature):

| Feature | Chrome | Firefox | Safari | Node |
|---|---|---|---|---|
| threads and atomics | 74 | 79 | 14.1 | 16.4 |
| memory64 | 133 | 134 | flag (Technology Preview 251) | 24.0 |
| relaxed SIMD | 114 | 145 | flag | 21.0 |
| JS Promise Integration (JSPI) | 137 | 153 | 27 | 26.0 |
| exception handling (final) | 137 | 131 | 18.4 | 24.15 |

Rust: on `wasm32-unknown-unknown` "`std::thread::spawn` will panic"; default features
now include `bulk-memory` and `nontrapping-fptoint` (Rust 1.87+); threads still need
nightly and `-Zbuild-std`, as ADR 0022 records. Toolchain: the rustwasm GitHub
organization was archived in September 2025; wasm-bindgen moved to a new
`wasm-bindgen` organization with new maintainers; `rustwasm/wasm-pack` now redirects to
`wasm-bindgen/wasm-pack`, not archived, last push 2026-11-11 (GitHub API).

**Limits.** Feature data is community-maintained; performance not measured here.

**Takeaways for Everygraph.**
- memory64 is now in Chrome and Firefox releases but still behind a flag in Safari, so
  ADR 0022's 4 GiB ceiling stays the portable limit; its "what would change our mind"
  (memory64 at wasm32 speed in all three engines) has not fired.
- JSPI is in all three engines. It lets synchronous Wasm code wait on asynchronous
  browser APIs (OPFS, `fetch` range requests) without a worker per request. That could
  give the browser tier a streamed, out-of-core read path on a single thread — a
  candidate for the "open a remote `.eg` via HTTP range requests" box of #108. Cost: a
  prototype; Rust support goes through wasm-bindgen. Monitor until #108 starts.
- The toolchain risk ADR 0022 did not name: the main crates changed hands in 2025.
  wasm-bindgen and wasm-pack are active under new maintainers; record the dependency in
  #108 and keep the core free of wasm-bindgen (only the `everygraph-wasm` shell uses it).
- With DuckDB-Wasm's single-threaded default and PEP 783's no-threads rule for Pyodide
  wheels, two of three browser routes are single-threaded: the core's no-threads build
  is a first-class target, not a fallback.

**Safe claims and do-not-claim.** Safe: "as of 2026-11-30, memory64 ships in Chrome 133+
and Firefox 134+ and is behind a flag in Safari". Do not claim browser speeds from this
table.

**Citation leads.** Memory64 performance measurements; JSPI explainer; wasm-bindgen
threads guide; Watt et al. 2019.

**Decision proposed.** monitor (update ADR 0022's evidence when #108 starts).

## wootton-2024-chartingeda

```yaml
title: "Charting EDA: Characterizing Interactive Visualization Use in Computational Notebooks with a Mixed-Methods Formalism"
authors: Dylan Wootton, Amy Rae Fox, Evan Peck, Arvind Satyanarayan
year: 2024
venue: IEEE TVCG (VIS 2024)
doi: 10.1109/TVCG.2024.3456217
arxiv: 2409.10450
fulltext: https://arxiv.org/pdf/2409.10450
local: /home/tux/graphlab/papers/r12-interfaces/2024-chartingeda.pdf sha256:3aaac3794f49d56504c3c3522503f1562aeb656a7ebc778288da9374703e006c
read: partial
read_parts: [abstract, §1, §3 method (Altair Express, within-subjects design, 25-minute tasks), the results passages on earlier relationship observations, the 80-20 pattern and pan-zoom, §7.1 limitations; found by keyword search in the text, not read in order]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (rank 275); arXiv:2409.10450
cites: [lee-2021-lux]
cited_by: []
```

**Problem and contract.** Do interactive charts in a notebook change what analysts
observe? Within-subjects lab study: 13 professional data scientists, two datasets
(counterbalanced), static vs interactive condition, think-aloud, interaction traces;
a purpose-built library (Altair Express) with a 20-minute tutorial.

**Results, with their conditions.** Interactive sessions gave observations about
relationships between attributes earlier (about 15% earlier in the session) and more
complex ones. A few representations drove most observations (top 20% of charts: 2.8
observations each; the rest 0.2). Pan-zoom was used 16 times and helped once. The
authors note earlier studies that found **no accuracy gain** from interactive
visualization on specific tasks.

**Limits.** n = 13; lab setting; a new library; partial read.

**Takeaways for Everygraph.**
- Evidence for m5-10 is mixed, not one-sided: interactivity changes the *timing and kind*
  of insight, not proven accuracy. Keep the widget's first version small: selection and
  linked highlighting (which made relationships visible), not navigation features.
- Altair Express also offers copy-and-paste of selections into code, the same need
  mage found (`kery-2020-mage`), now from a second group.

**Safe claims and do-not-claim.** Safe: "in a lab study (n = 13), interactive charts led
to earlier relationship observations; pan-zoom rarely helped". Do not claim accuracy
gains.

**Citation leads.** Batch and Elmqvist 2017 (the interactive visualization gap); B2.

**Decision proposed.** monitor (supports a small m5-10 scope).

## zimmerle-2024-uax

```yaml
title: "UAX: Measuring the Usability of TypeScript APIs"
authors: Carlos Zimmerle, Kiev Gama
year: 2024
venue: SBES 2024 (Brazilian Symposium on Software Engineering)
doi: 10.5753/sbes.2024.3658
fulltext: https://sol.sbc.org.br/index.php/sbes/article/download/30429/30235
local: /home/tux/graphlab/papers/r12-interfaces/2024-uax-typescript.pdf sha256:add22776e176ca17c8aa01190e690caad9ccb9e83ade1f9e921fc8aaf21b4f06
read: full
read_parts: [all sections, Tables 1-2, Fig. 1-4]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (rank 263); DOI 10.5753/sbes.2024.3658
cites: [myers-2016-apiusability, robillard-2009-hardtolearn]
cited_by: []
```

**Problem and contract.** Structural API usability metrics exist (Rama and Kak; Scheller
and Kühn) but their tools are unavailable. UAX implements six of Rama and Kak's eight
metrics for TypeScript (overload return types, confusing names, grouping of similar
functions, parameter-order consistency, parameter-list complexity with a threshold of
four, documentation length with a threshold of 50 words) and a dashboard.

**Results, with their conditions.** Applied to three reactive-programming libraries:
RxJS 0.87, Bacon.js 0.81, xstream 0.73; the ranking follows GitHub stars. No user study,
no validation of the metrics against task performance; n = 3 libraries.

**Limits.** The metrics are formalized "common beliefs"; thresholds are borrowed; the
correlation with stars rests on three points.

**Takeaways for Everygraph.**
- This is the anti-echo-chamber check on T12's alternative: an automated usability score
  in CI. The metrics it computes are either already enforced by review rules
  (parameter-order consistency, short parameter lists, one return type per call:
  api-sketch § 3) or are proxies (word counts of docs). None is validated against users.
  Decision: do not add a usability metric to CI; keep the API *diff* (T11) and the
  heuristic review (T12). This settles missing.md #5 (Scheller and Kühn) as low priority.

**Safe claims and do-not-claim.** Safe: "public tools for structural API usability metrics
exist for TypeScript (UAX), unvalidated against users". Do not claim the scores measure
usability.

**Citation leads.** Rama and Kak 2015 (the metric definitions); Venigalla and
Chimalakonda 2021 (game engines).

**Decision proposed.** reject (automated usability metric in CI).
