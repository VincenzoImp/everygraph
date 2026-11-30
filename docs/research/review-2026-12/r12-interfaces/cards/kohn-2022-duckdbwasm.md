---
id: kohn-2022-duckdbwasm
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
---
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
