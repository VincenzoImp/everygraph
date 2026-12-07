---
title: Cargo workspace, crate layout and coding rules
milestone: M0 · Foundations and decisions
labels: type:infra, area:foundations, P0, risk:low, size:M
---
**Why.** The crate boundaries encode the portability rules that keep the browser tier and the out-of-core modes possible (DESIGN D1, D2). Getting them wrong later means rewriting kernels.

**Scope**
- [x] Workspace with `everygraph-core`, `everygraph-io`, `everygraph-format`, `everygraph-ingest`, `everygraph-kernels`, `everygraph-community`, `everygraph-map`, `everygraph-query`, `everygraph-cli`, `everygraph-py`, `everygraph-wasm`, `everygraph-bench`
- [x] `everygraph-core` must not use `std::fs`, `std::thread` or mmap — enforced by clippy `disallowed-types`/`disallowed-methods` and by the wasm32 build in CI (Rust has no `forbid` attribute for this); it holds `NodeId`, `EdgeOffset`, the `ByteSource` trait, the parallel facade (rayon optional feature) and the memory accountant interface (segmentable arrays and the accountant's implementation belong to {{#m2-04-arrays-accountant}})
- [x] MSRV policy (stable Rust for everything except the threaded wasm build, which needs a pinned nightly)
- [x] `unsafe` policy: allowed only in named modules, each with a safety comment and a Miri test
- [x] Release profile (`lto = "fat"`, `codegen-units = 1`); **no** `target-cpu=native` in shipped builds — runtime CPU-feature dispatch instead (the lab used `native`)
- [x] Lints: clippy pedantic subset, rustfmt, `cargo deny` for licences

**Acceptance**
- `cargo build --workspace` and `cargo test --workspace` pass on a clean checkout
- `cargo build -p everygraph-core --target wasm32-unknown-unknown` passes with default features off
- A deliberately added `std::fs` call in `everygraph-core` fails CI

**Pointers.** Lab constraints list in FINDINGS § G; lab crates `79446ebc88b2:lab/b1-core`, `lab/g-wasm/core`.
