---
id: python-packaging-2026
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
---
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
