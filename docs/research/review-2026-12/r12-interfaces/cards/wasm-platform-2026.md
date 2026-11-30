---
id: wasm-platform-2026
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
---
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
