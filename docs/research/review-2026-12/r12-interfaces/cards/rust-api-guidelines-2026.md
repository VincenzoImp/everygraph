---
id: rust-api-guidelines-2026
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
---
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
