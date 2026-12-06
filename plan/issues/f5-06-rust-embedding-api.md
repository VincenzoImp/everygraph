---
title: A Rust program embeds the engine through one API over the registry: GraphRef, Run, Planned and Outcome, Cancel, Events
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:engine, P0, risk:medium, size:M, later
---
**Goal.** The Rust embedding API of `docs/api-sketch.md` § 4 exists over the registry, so a developer who embeds a graph or a map in an application (`docs/DESIGN.md` § 2) calls the same operations, plans, refusals, events and stops as Python and the command line. Python and the command line are thin layers over it.

**Context**
- `docs/api-sketch.md` § 4 specifies the shape: `Run` (memory, threads, scratch, events, cancel), `Events` and `Event` one to one with `docs/ux-contract.md` § 4.6, `Cancel` with a `StopReason`, `Outcome<T>` (`Done` or `Stopped`) and `Planned<T>`, `Plan`, `Error` with `ways_forward()`, `changed()` and `to_json()`, and `GraphRef` implemented by `Graph` and `View`. After the review of 2026-12, the per-operation functions are thin wrappers over the registry ({{#f1-01-engine-registry}}) or a call by name with typed parameters.
- Today the registry, plan and admission are in `everygraph-engine` and `everygraph-host`; Python and the command line call them, but no public Rust surface of this shape exists. {{#f5-02-api-stability}} only adds the semver checks over whatever is published.
- A stop is a stop reason of the contract (`interrupt`, `terminate`, `exception`; ux § 5.4), not an error: the Rust `Cancel` carries one of these, and Python's `Ctrl-C` path (C-6) sets it.

**Design.** The public crate re-exports the types of § 4 and one generic call by name (`run(g, "pagerank", params, &run)`), with typed wrappers generated from the registry for the operations of § 3. Parameter structs are `#[non_exhaustive]` with builders, and no arrow-rs type appears in a published signature ({{#f5-02-api-stability}}). Production practice: DataFusion's `SessionContext` and function registry; DuckDB's C API over its catalog.

**Acceptance criteria**
- [ ] The types of `docs/api-sketch.md` § 4 exist with those names and shapes, or the sketch is amended in the same pull request with the reason.
- [ ] Every registry operation is callable from Rust by name and by its typed wrapper; for each, the Rust result has the same bits as Python's and the command line's on the oracle graphs (test over the registry).
- [ ] `Events` receives exactly the events of ux § 4.6 in the sequence the schema check of § 8 asserts; a `Cancel` set from another thread stops the call within C-4's bound and returns `Outcome::Stopped` with its reason; the ledger is back at its baseline.
- [ ] An `Error` refusal carries the smallest budget and the ways forward of P-15; `to_json()` validates against the error schema.
- [ ] Python and the command line call this API (no second path into the engine): `rg` finds no call from `everygraph-py` or `everygraph-cli` into the engine outside it.
- [ ] An example of the public crate (`cargo run --example`) embeds a graph, runs PageRank under a budget and prints the plan; it builds in CI.

**Depends on** {{#f1-01-engine-registry}}, {{#f1-02-result-model}}, {{#f2-44-progress-and-stop-checks}}, {{#f2-07-expose-kernels}}

**Design reference.** `docs/api-sketch.md` § 4; `docs/ux-contract.md` § 3.6, § 4.6, § 5.4, § 6.1.
