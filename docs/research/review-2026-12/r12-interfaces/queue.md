# r12-interfaces: queue

## Scope

- **Question.** How should Everygraph's public interfaces be designed and delivered — the
  Python API, NetworkX backend dispatching, the Rust API and crate surface, the command
  line, packaging (wheels, abi3, free-threading, manylinux, macOS, Windows, wasm), the
  browser build, notebooks and widgets — and how is an interface's usability evaluated?
  For each plan issue in the area (M6, M8 and the interface issues of M1, M5, M7, M9),
  which literature and which reference systems back it, contradict it, or are missing?
- **Plan issues mapped.** m6-00, m6-01, m6-02, m6-03, m6-04, m6-05, m6-06, m6-09, m6-10;
  m8-00, m8-01, m8-02, m8-08, m8-09, m8-12, m8-13, m8-15, m8-16; m1-19; m5-10; m7-06,
  m7-09, m7-10; m9-01, m9-06. ADRs 0019, 0020, 0022; `docs/api-sketch.md`,
  `docs/ux-contract.md`, `design/preview/api.md`, `cli.md`, `choices.md`.
- **Terms.** API usability, API learnability, method placement, cognitive dimensions,
  API design review, API evolution, breaking changes, deprecation, semantic versioning;
  Python extension, PyO3, maturin, abi3, abi3t, free-threaded CPython, manylinux,
  musllinux, cibuildwheel, trusted publishing, attestations, reproducible builds, SBOM;
  Arrow C data interface, PyCapsule, zero copy, result set transfer; dataframe API, lazy
  evaluation, eager evaluation, query plan display; NetworkX dispatch, backend,
  `__array_function__`, array API standard; Jupyter widget, anywidget, ipywidgets,
  notebook, progress indicator, interruption, cancellation; command line interface
  guidelines, exit status, JSON Lines, porcelain output; WebAssembly, Wasm threads,
  memory64, Emscripten wheels, Pyodide, DuckDB-Wasm; graph library API (NetworkX,
  igraph, graph-tool, NetworKit, scikit-network, rustworkx, petgraph, python-graphblas).
- **Inclusion.** Papers with a design rationale, a study with people, or a measurement
  that bears on an interface decision; maintained reference systems (a release or commit
  in 2025-2026) read at the code level; standards and specifications the plan depends on
  (PEPs, Arrow, Wasm). 1985-2026.
- **Exclusion.** Generic HCI evaluation methods and LLM-simulated users (owned by
  r10-users); visualization architectures and selection models (r4-maps); engine
  extension and memory architecture of DuckDB, DataFusion and Polars (r11-architecture);
  supply-chain threat models (r7-trust); competitor performance (r6-systems); works on
  web APIs (REST) with no transfer to libraries.
- **Scale.** Full survey where literature exists (API usability, notebooks, Wasm,
  dataframes); software and specifications read at code or document level elsewhere.
- **Stopping rule.** Two search passes in a row, with different query families and one
  hop of citation chasing both ways from the five most relevant works, find no new
  technique that changes a decision; then the anti-echo-chamber checks of PROTOCOL.md.
- **Status at checkpoint 3.** Passes 1 and 2 done; the citation graph (400 of 8,399
  candidates) is triaged in full; the anti-echo-chamber checks are run (search-log.md).
  No `pending` row is left: the frontier not expanded is marked "frontier, not expanded"
  with a reason. Saturation is declared for the decisions of this area, with the limits
  stated in synthesis § 7.

## Candidates

Decision values: accepted (carded), rejected: reason, owned: area, missing, frontier not expanded.

| Title | Id | Found via | Decision |
|---|---|---|---|
| API design for machine learning software: scikit-learn | arXiv:1309.0238 | seed | accepted (buitinck-2013-sklearn) |
| NetworKit: a tool suite for large-scale complex network analysis | 10.1017/nws.2016.20 | seed | accepted (staudt-2016-networkit) |
| Algorithms for large-scale network analysis and the NetworKit toolkit | 10.1007/978-3-031-21534-6_1 | seed | accepted (angriman-2022-networkit) |
| igraph enables fast and robust network analysis across programming languages | arXiv:2311.10260 | seed | accepted (antonov-2023-igraph) |
| Scikit-network: graph analysis in Python | arXiv:2009.07660 | seed | accepted (bonald-2020-sknetwork) |
| Don't hold my data hostage | 10.14778/3115404.3115408 | seed | accepted (raasveldt-2017-hostage) |
| DuckDB-Wasm | 10.14778/3554821.3554847 | seed | accepted (kohn-2022-duckdbwasm) |
| Not so fast: WebAssembly vs native | USENIX ATC 2019 | seed | accepted (jangda-2019-notsofast) |
| Lux: always-on visualization recommendations | 10.14778/3494124.3494151 | seed | accepted (lee-2021-lux) |
| mage: fluid moves between code and graphical work | 10.1145/3379337.3415842 | Lux citation leads | accepted (kery-2020-mage) |
| The implications of method placement on API learnability | 10.1145/1453101.1453117 | seed | accepted (stylos-2008-placement) |
| Improving API usability | 10.1145/2896587 | seed | accepted (myers-2016-apiusability) |
| Usability implications of requiring parameters in constructors | 10.1109/ICSE.2007.92 | Myers 2016 references | accepted (stylos-2007-constructors) |
| The factory pattern in API design | 10.1109/ICSE.2007.85 | Myers 2016 references | accepted (ellis-2007-factory) |
| What makes APIs hard to learn? | 10.1109/MS.2009.193 | seed | accepted (robillard-2009-hardtolearn) |
| The long tail: discoverability of API functionality | 10.1109/VLHCC.2019.8818681 | CMU API usability page | accepted (horvath-2019-longtail) |
| API designers in the field | 10.1109/VLHCC.2018.8506523 | CMU API usability page | accepted (murphy-2018-designers) |
| anywidget (JOSS) and Any notebook served (SciPy) | 10.21105/joss.06939 | seed | accepted (manz-2024-anywidget) |
| Python array API standard | 10.25080/gerudo-f2bc6f59-001 | seed | accepted (meurer-2023-arrayapi) |
| Array programming with NumPy | 10.1038/s41586-020-2649-2 | seed | accepted (harris-2020-numpy) |
| Towards scalable dataframe systems | 10.14778/3407790.3407807 | Lux citation leads | accepted (petersohn-2020-dataframes) |
| NetworkX dispatching (code and docs) | software | AREAS scope | accepted (networkx-dispatch-2026) |
| nx-cugraph (code) | software | NetworkX backends page | accepted (nxcugraph-2026) |
| Polars Python API (code) | software | AREAS scope | accepted (polars-2026-pyapi) |
| DuckDB Python client (code) | software | AREAS scope | accepted (duckdb-python-2026) |
| rustworkx (code) | software | search: Rust graph library PyO3 | accepted (rustworkx-2026) |
| PEP 803, 783, 740; PyO3 and maturin status | standards | m6-02 scope | accepted (python-packaging-2026) |
| PyPI wheels of comparable packages | data | m6-02 scope | accepted (pypi-wheels-2026) |
| ripgrep (code) | software | AREAS scope | accepted (ripgrep-2026) |
| GDAL unified CLI, RFC 104 | software docs | AREAS scope | accepted (gdal-2026-cli) |
| clig.dev and git porcelain | guidelines | AREAS scope | accepted (clig-2026) |
| Rust API Guidelines | guidelines | AREAS scope | accepted (rust-api-guidelines-2026) |
| petgraph (code) | software | rustworkx-core dependency | accepted (petgraph-2026) |
| Arrow PyCapsule interface, pyo3-arrow, narwhals | specification | ADR 0019 | accepted (arrow-pycapsule-2026) |
| Mosaic: scalable and interoperable data views | 10.1109/TVCG.2023.3327189 | seed | owned: r4-maps (heer-2024-mosaic) |
| Apache Arrow DataFusion | 10.1145/3626246.3653368 | seed | owned: r11-architecture (datafusion cards) |
| Polars out-of-core and plugins | software | — | owned: r11-architecture (polars-2026-ooc, polars-2026-plugins) |
| Reproducible builds (Lamb, Zacchiroli) | 10.1109/MS.2021.3073045 | seed | owned: r7-trust (lamb-2022-reproducible) |
| Taxonomy of attacks on OSS supply chains | arXiv:2204.04008 | seed | owned: r7-trust (ladisa-2023-supply-chain) |
| Sigstore | 10.1145/3548606.3560596 | seed | owned: r7-trust |
| in-toto | USENIX Security 2019 | supply-chain search | owned: r7-trust (downloaded, not carded here) |
| Revisiting graph analytics benchmark (LLM API usability) | arXiv:2506.21811 | r6 card | owned: r6-systems / r10-users (meng-2025-revisiting) |
| Breaking bad? Semantic versioning in Maven Central | arXiv:2110.07889 | API evolution search | accepted (ochoa-2022-breaking) |
| How to break an API (Bogart et al.) | 10.1145/2950290.2950325 | seed | accepted (bogart-2016-breakapi) |
| Do developers read compiler error messages? | 10.1109/ICSE.2017.59 | seed | missing (author URL failed; web search budget spent) |
| Compiler error messages considered unhelpful | 10.1145/3344429.3372508 | r10 lead | missing |
| What's wrong with computational notebooks? | 10.1145/3313831.3376729 | seed | accepted (chattopadhyay-2020-notebooks) |
| B2: bridging code and interactive visualization | 10.1145/3379337.3415851 | seed | rejected: duplicate row of the B2 entry below |
| Exploration and explanation in computational notebooks (Rule et al.) | CHI 2018 | Lux leads | rejected: duplicate row of the Rule 2018 entry below (missing) |
| Split annotations (Palkar et al.) | 10.1145/3341301.3359652 | seed | accepted (palkar-2019-splitannotations) |
| The importance of percent-done progress indicators | 10.1145/1165385.317459 | seed | missing |
| Rethinking the progress bar (Harrison et al.) | 10.1145/1294211.1294231 | progress search | accepted (harrison-2007-progressbar) |
| Bringing the web up to speed with WebAssembly | 10.1145/3062341.3062363 | seed | accepted (haas-2017-wasm) |
| Weakening WebAssembly (threads memory model) | 10.1145/3360559 | Wasm search | missing |
| Exploring network structure using NetworkX (Hagberg et al.) | SciPy 2008 | seed | missing (two URLs gave HTML) |
| rustworkx JOSS paper (Treinish et al.) | 10.21105/joss.03968 | rustworkx card | accepted (in rustworkx-2026) |
| Exploring how deprecated Python library APIs are (not) handled | FSE 2020 | API evolution search | rejected: duplicate row of the Wang 2020 entry below |
| How do programmers use unsafe Rust? | 10.1145/3428204 | FFI search | rejected: owned by r7-trust (Rust safety); not needed for an interface decision |
| Studies of bugs in Python native extensions | — | FFI search | rejected after abstract-level triage (search run 2026-11-30, failure query): 'A Comprehensive Study of Native Code Bugs in Python Applications' (arXiv:2608.29851) and Yang et al. FSE 2025 (10.1145/3715777) study Python-C bugs; their top classes (reference counting, foreign-object handling, cross-language exceptions) are what PyO3 automates; supports ADR 0019, changes no decision |
| GraphFrames | 10.1145/2960414.2960416 | graph API search | accepted (dave-2016-graphframes) |
| graph-tool API (GraphView, property maps) | software | AREAS seed | accepted (graphtool-2026-views) |
| python-graphblas lazy expressions | software | AREAS seed | accepted (pythongraphblas-2026) |
| When and how to make breaking changes, 18 ecosystems (Bogart et al. 2021) | TOSEM 2021 | Bogart 2016 citers | accepted (abstract, in bogart-2016-breakapi) |
| NetworkX API conventions (code) | software | m6-06 parity | accepted (networkx-api-2026) |
| DuckDB CLI and agent mode (code) | software | AREAS scope | accepted (duckdb-cli-2026) |
| Wasm platform data 2026 | data | ADR 0022 | accepted (wasm-platform-2026) |
| Grill et al. 2012, Methods towards API usability | 10.1007/978-3-642-34347-6_10 | Myers 2016 references | missing |
| Rauf et al. 2019, mapping study of API usability evaluation methods | 10.1016/j.cosrev.2019.05.001 | seed | missing |
| Scheller and Kühn 2015, API Concepts Framework | 10.1016/j.infsof.2015.01.009 | Myers 2016 references | missing |
| Clarke 2004, Measuring API usability (Dr Dobb's) | web article | Myers 2016 references | missing (site does not resolve) |
| Rule et al. 2018, Exploration and explanation in computational notebooks | 10.1145/3173574.3173606 | Lux leads | missing |
| Wu, Hellerstein, Satyanarayan 2020, B2 | 10.1145/3379337.3415851 | seed | frontier, not expanded: m5-10 is served by mage, Charting EDA and anywidget; B2 is an ACM paper (dl.acm.org/doi/pdf/10.1145/3379337.3415851) |
| Kery et al. 2018, The story in the notebook | 10.1145/3173574.3173748 | Chattopadhyay leads | frontier, not expanded: notebook practice, no interface decision depends on it |
| Lau et al. 2020, design space of notebooks | VL/HCC 2020 | Chattopadhyay leads | frontier, not expanded: superseded for m5-10 by SuperNOVA 2024 (163 tools, triaged below) |
| Wang et al. 2020, deprecated Python library APIs | FSE 2020 | evolution search | frontier, not expanded: would refine the deprecation rule of §2.12, which is already supported by Bogart 2016 and Ochoa 2022 |
| OpenAlex 2-hop citation graph of `citegraph/seeds.txt` | — | brief | done by the coordinator's run (15:49-15:51); `citegraph/r12-interfaces-seeds.tsv`, 400 of 8,399 candidates; top 80 triaged below |
| An Empirical Study of API Usability (Piccioni et al.) | 10.1109/esem.2013.14 | citegraph rank 1 | accepted (piccioni-2013-apiusability) |
| Some structural measures of API usability (Scheller, Kühn) | 10.1002/spe.2215 | citegraph rank 2 | rejected: structural metrics are unvalidated against users (checked through zimmerle-2024-uax, which implements the same family) |
| Useful, but usable? Factors affecting the usability of APIs (Zibran et al.) | 10.1109/wcre.2011.26 | citegraph | rejected: bug-report mining of API usability factors; the factors (docs, naming, parameters) are already in Robillard 2009 and Myers 2016 |
| A case study of API redesign for improved usability (SAP) | 10.1109/vlhcc.2008.4639083 | citegraph | accepted (stylos-2008-sap) |
| Mapping the space of API design decisions | 10.1109/vlhcc.2007.44 | citegraph | accepted (stylos-2007-designspace) |
| Asking and answering questions about unfamiliar APIs (Duala-Ekoko, Robillard) | 10.1109/icse.2012.6227187 | citegraph | rejected: Robillard group again (bias noted); its finding (learners ask how to reach a type) is the method-placement result already carded |
| Automatic evaluation of API usability using complexity metrics | 10.1109/icse-companion.2009.5071006 | citegraph | rejected: superseded by Scheller and Kühn 2015 for the same question |
| Building more usable APIs (McLellan et al. 1998) | 10.1109/52.676963 | citegraph | rejected: one Java case study, superseded by Stylos 2008 SAP and Myers 2016 |
| API: Design Matters (Henning 2007) | 10.1145/1255421.1255422 | citegraph (OA) | rejected: opinion essay, no evidence beyond the cards |
| How to design a good API and why it matters (Bloch 2006) | 10.1145/1176617.1176622 | citegraph | rejected: expert opinion, partly contradicted by studies already carded (Myers 2016) |
| Usable results from the field of API usability: a systematic mapping | 10.1109/vlhcc.2012.6344511 | citegraph | frontier, not expanded: the anti-echo check was run instead with non-CMU works (Orlanski 2026, Zimmerle 2024, Ahmad 2024 abstract); IEEE, not open |
| API peer reviews (Farooq et al. 2010) | 10.1145/1718918.1718957 | citegraph | missing (with Macvean 2016 and Ahmad 2024, the industrial review line for T12; see missing.md #11-12) |
| A large-scale study of linguistic antipatterns in APIs | 10.1109/icsme.2018.00012 | citegraph | rejected: Java identifier lint, no transfer to a small Python surface |
| MARBLE: mining boilerplate code to find API usability problems | 10.1109/ase.2019.00063 | citegraph | rejected: needs a corpus of user code Everygraph does not have before release |
| A systematic literature review of SE research on Jupyter notebooks | 10.1016/j.jss.2025.112758 | citegraph | frontier, not expanded: closed publisher; no m5-10 decision waits on it |
| EDAssistant (notebook EDA support) | 10.1145/3545995 | citegraph | rejected: code-search assistant, not an interface decision |
| The perfection paradox: AI-assisted API design | 10.1145/3772363.3798429 | citegraph | rejected after abstract: API designers using LLMs (Google API governance group), not agents as API users; arXiv:2603.12475 if needed |
| Blindspots in Python and Java APIs result in vulnerable code | 10.1145/3571850 | citegraph | rejected: security API misuse; owned by r7-trust |
| Interactive visualization of terascale data in the browser | arXiv:2009.03254 | citegraph | owned: r4-maps (browser rendering); downloaded |
| Six learning barriers in end-user programming systems (Ko et al. 2004) | 10.1109/vlhcc.2004.47 | citegraph | frontier, not expanded: seminal for help and error design; IEEE, not open; the error-message line is in missing.md #1-2 |
| scikit-image, Matplotlib, PyMC, Astropy, NeuroKit2, pulsar and biology papers | various | citegraph | rejected: cite the seeds for their software, no interface design content |
| D3, Voyager, Reactive Vega | various | citegraph | owned: r4-maps |

### Citation graph, checkpoint 3: the rest of the 400 candidates

Triaged 2026-11-30 from `citegraph/r12-interfaces-seeds.tsv` (ranks are the TSV's row
numbers). The graph's ranking favours the API-usability line, because 14 of the 27 seeds
belong to it or cite it. To correct for that, this pass read the lower ranks with the
area's other topics in mind (notebooks, Wasm, packaging, agents, evolution) and promoted
across lines, not by score. Works that cite a seed only for its software (scientific
packages, astronomy, biology, physics, ML models) are rejected as a group.

| Title | Id | Found via | Decision |
|---|---|---|---|
| Can Agents Design Libraries for Agents? (Orlanski et al.) | arXiv:2609.36730 | citegraph rank 209 | accepted (orlanski-2026-librarydesign), read in full |
| UAX: Measuring the Usability of TypeScript APIs | 10.5753/sbes.2024.3658 | citegraph rank 263 | accepted (zimmerle-2024-uax), read in full; negative check for an automated usability metric |
| Charting EDA (Wootton et al.) | 10.1109/TVCG.2024.3456217 | citegraph rank 275 | accepted (wootton-2024-chartingeda), partial |
| API Governance at Scale (Ahmad, Geewax, Macvean, Karger, Ma) | 10.1145/3639477.3639713 | citegraph rank 260 | missing (MIT DSpace copy returns an HTML page to scripts; missing.md #11); abstract read: AIPs, an API linter and API readability; producers positive, newer producers less so |
| API Design Reviews at Scale (Macvean et al.) | 10.1145/2851581.2851602 | citegraph rank 89 | missing (ACM; missing.md #12); the industrial counterpart of T12 |
| Discovering API usability problems at scale (Murphy-Hill et al.) | 10.1145/3194793.3194795 | citegraph rank 81 | missing (ACM; missing.md #13); low priority |
| Enabling data-driven API design with community usage data | 10.1145/3313831.3376382 | citegraph rank 384 | rejected: need-finding for usage dashboards; T2's usage ranking is already backed by meurer-2023-arrayapi |
| Issues and their causes in WebAssembly applications (Waseem et al.) | 10.1145/3661167.3661227, arXiv:2311.00646 | citegraph rank 257 | rejected after reading the abstract and results summary (failure query): 385 GitHub issues and 354 SO posts; compatibility and infrastructure issues dominate (28.16%); no data on memory limits or threads in browsers; supports measuring the browser build early (m9-01), changes no decision |
| Empowering web applications with WebAssembly: are we there yet? | 10.1109/ase51524.2021.9678831 | citegraph rank 348 | rejected: short NIER paper on JS-vs-Wasm speed; jangda-2019-notsofast covers it with more data |
| Understanding the performance of WebAssembly applications (Yan et al.) | 10.1145/3487552.3487827 | citegraph rank 139 | rejected: confirms jangda-2019 (Wasm slower than native, varies by browser); no decision changes; ACM |
| SuperNOVA: design strategies for notebook visualization (Wang et al.) | 10.1145/3613905.3650848, arXiv:2305.03039 | citegraph rank 112 | rejected after the abstract: 163 tools; "tools compatible with more notebook platforms have a greater impact", which supports anywidget (already adopted); downloaded |
| Design concerns for integrated scripting and visualization in notebooks | 10.1109/TVCG.2024.3354561, arXiv:2205.04557 | citegraph rank 274 | rejected after the abstract: one design study (calling context trees); downloaded for m5-10 later |
| Jupyter Scatter (Lekschas) | 10.21105/joss.07059 | citegraph | owned: r4-maps (large scatter widgets); a reference widget for m5-10 |
| Embedding Atlas; Pluot; PyGWalker; Vitessce | various | citegraph | owned: r4-maps |
| A Systematic Review of API Evolution Literature (Lamothe et al.) | 10.1145/3470133 | citegraph rank 371 | frontier, not expanded: a review that would widen §2.12; the decision (automated diff, deprecation before removal) is already supported by two full reads |
| Towards cost-effective API deprecation | — | citegraph rank 360 | rejected: Java deprecation; Bogart and Ochoa cover the decision |
| API beauty is in the eye of the clients (Maven usage spectrum) | — | citegraph rank 354 | rejected: Java client usage; transfers only as "most of an API is unused", already in ochoa-2022-breaking |
| How do API documentation and static typing affect API usability? (Endrikat et al. 2014); static vs dynamic type systems on API usage (2014) | — | citegraph ranks 185-186 | frontier, not expanded: would bear on shipping type stubs; the stubs are already planned (m6-01), no decision waits |
| Concept-annotated examples for library comparison | 10.1145/3526113.3545647 | citegraph rank 319 | frontier, not expanded: relevant to T13's cross-library name map; ACM |
| Data Management for Data Science: Towards Embedded Analytics (Raasveldt, Mühleisen) | CIDR 2020 | citegraph | rejected: the embedded-database rationale; DuckDB's API is read at code level (duckdb-python-2026) |
| The Case for API Communicability Evaluation (API-SI, Keras) | arXiv:1808.05891 | citegraph rank 39 | rejected: a semiotic inspection method shown on Keras; T12's heuristic review already covers inspection |
| Cognitive dimensions framework (Green and Petre 1996) | 10.1006/jvlc.1996.0009 | citegraph rank 26 | frontier, not expanded: seminal; Clarke's API version is in missing.md #10 |
| Security API usability (rank 17, 27, 29, 36, 37, 38, 54, 169, 179, 206, 382, 383) | various | citegraph | owned: r7-trust |
| Supply chain, signing, reproducible builds (ranks 111, 142, 156, 164, 210-216, 236-238, 265, 266, 296, 322, 388) | various | citegraph | owned: r7-trust |
| Web and REST API usability (ranks 50, 55, 71, 73, 119, 120, 154, 177, 207, 225, 235, 294, 356) | various | citegraph | rejected: REST web APIs, excluded by the Scope |
| Wasm runtimes, edge and serverless, TEEs, fuzzing, verification (ranks 127, 138, 161, 174, 205, 229, 249, 258, 259, 289-293, 312-318, 349-353, 377-381) | various | citegraph | rejected: server-side or edge runtimes and security; the browser tier's questions are in kohn-2022 and wasm-platform-2026 |
| Notebook assistants, storytelling, slides, LLM EDA tools (ranks 51, 52, 101, 107, 108, 113, 122, 131, 132, 217, 218, 220-224, 226, 239, 241, 271, 276, 298, 300, 301, 304, 305, 306, 359, 366, 369) | various | citegraph | rejected: notebook authoring tools, no bearing on Everygraph's interface; provenance and agent topics belong to r10 |
| Visualization recommendation and grammars (ranks 30, 32, 41, 42, 63, 85, 86, 121, 124, 130, 150, 151, 170, 201, 203, 244, 247, 299, 303, 308, 324, 328-330, 334, 367, 368, 370, 389, 400) | various | citegraph | owned: r4-maps |
| Reactive programming API studies (ranks 83, 91, 234, 331) | various | citegraph | rejected: a different paradigm; no transfer |
| API learning and documentation studies (ranks 87, 93, 94, 96-100, 153, 155, 162, 163, 183, 187, 189, 192-196, 198, 199, 295, 357, 385-387) | various | citegraph | rejected: the documentation and learning results they report are already carried by robillard-2009 and horvath-2019 for this area's decisions |
| Database and storage systems (ranks 104, 228, 230, 245, 246, 278, 279, 309) | various | citegraph | owned: r5-storage and r11-architecture |
| Revisiting graph analytics benchmark | arXiv:2506.21811 | citegraph rank 106 | owned: r6-systems / r10-users |
| Scientific software that cites seeds for its tools (ranks 18, 19, 28, 33, 34, 45, 47, 56, 57, 61, 62, 64-68, 78-80, 82, 90, 92, 95, 102, 105, 110, 114-118, 123, 125, 126, 133-137, 144-149, 152, 157, 158, 166-168, 171-173, 175, 176, 180, 181, 191, 197, 200, 219, 232, 233, 240, 242, 243, 250-256, 264, 267-269, 280-288, 307, 310, 311, 325-327, 332, 333, 335-347, 361-365, 372-376, 391-399) | various | citegraph | rejected: no interface design content (rank 202, Nielsen's Usability Engineering book, is generic HCI owned by r10; rank 390 is Lau 2020, listed above) |
