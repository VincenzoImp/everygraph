---
id: pypi-wheels-2026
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
---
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
