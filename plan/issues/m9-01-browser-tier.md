---
title: Browser tier: drop a file, get a map, nothing installed
milestone: 0.x · Interfaces
labels: type:feature, area:wasm, P1, risk:medium, size:L, lab-evidence, later
---
**Goal.** A user drops a CSV or Parquet file on a static page and gets a map, with nothing installed and the same results as the native build.

**Context**
- Lab (FINDINGS § G): the Rust core compiled to wasm32 with threads ran lj (35 M edges) end to end in Chromium with results identical to native. Kernels must run as many short calls (V8 kept one-shot kernels in its baseline tier, 4.6× slower in the lab). OPFS can persist results but gives no mmap.
- DuckDB-Wasm defaults to a single-threaded build and opts into threads only in cross-origin-isolated pages; a shared map on a static host cannot set COOP/COEP. So ADR 0022's "ship only the threaded build" needs a single-threaded fallback (r12 T4, `kohn-2022-duckdbwasm` read in full).
- The 4 GiB linear-memory ceiling stays: memory64 ships in Chrome 133 and Firefox 134 but not in Safari. JSPI ships in all three and may give a single-threaded streamed read path (r12 § 2.10).
- A failed memory growth must become a refusal; NaN bits are the one other cross-platform difference Wasm leaves (r12 T19, `haas-2017-wasm`). Compiled-module caching gave an order of magnitude on warm start there: cold and warm start are measured apart.
- ADR 0022's memory limits were set from the lab; REPORT § 4 (r4 § 6) asks to measure them before they are fixed. On wasm32 the per-node array keeps 1 GiB segments ({{#f1-03-node-array}}).
- `everygraph-wasm` is 6 lines today (audit `issues.md` #108). WebGPU layout moved to {{#m9-05-gpu-layout}}.

**Design**
- Production practice: DuckDB-Wasm's two builds (single-threaded default, threaded where isolated), feature detection at load.
- Two builds: threaded (the nightly named in `tools/nightly-toolchain`, `-Z build-std=panic_abort,std`, `+atomics,+bulk-memory,+mutable-globals`, `--shared-memory --import-memory --max-memory=…`) and single-threaded. The page picks by `crossOriginIsolated`.
- `everygraph-wasm` bindings over the registry: ingest from a dropped `File` (two-pass streaming), the registry's operations, communities, layout, in-memory tiles for the viewer.
- The planner with the wasm32 limits, measured first (largest allocation, total memory per browser) and written into ADR 0022. A failed `memory.grow` returns `InsufficientBudget` with the smallest budget the browser cannot give and the way forward (the native build).
- A static page: drop a file → map; export `.eg` and `.egmap`. Opening a remote `.eg` by HTTP range requests for neighbour queries without downloading it.

**Acceptance criteria**
- [ ] CI builds both wasm builds on free runners and runs a Node or headless-browser test under SharedArrayBuffer for the threaded one and without it for the other.
- [ ] Results are hash-identical to native for every registry operation on the oracle graphs, in both builds (test).
- [ ] The measured limits (largest allocation, total memory) per browser are recorded and ADR 0022 is amended from them.
- [ ] A forced growth failure gives `InsufficientBudget`, not a crash (test).
- [ ] Playwright runs the drop-a-file flow in Chromium and Firefox; WebKit where its libraries exist on the runner, otherwise recorded as not run.
- [ ] Cold and warm start and the end-to-end time of a fixed file are recorded per browser beside the native build on the same host (exploratory).

**Depends on** {{#m5-05-viewer-core}}, {{#m2-06-parquet-reader}}, {{#f1-01-engine-registry}}, {{#m8-08-release}}
