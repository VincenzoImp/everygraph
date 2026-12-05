---
title: Public API stability checks before the first release
milestone: F5 · Packages and v0.1 launch
labels: type:infra, area:foundations, P0, risk:low, size:M, later
---
**Goal.** From 0.1 on, a change to a public name, signature, schema or result is seen in CI before it is released, and is either intended or reverted.

**Context**
- 0.y.z releases break the largest share of clients (16.8% in Maven, `ochoa-2022-breaking`); removals are the most frequent breaking change; ecosystems that keep a stability promise enforce it with tools (`bogart-2016-breakapi`). Scientific users also count a changed *result* as a break (r12 § 2.12, T11).
- The Rust parameter structs in `docs/api-sketch.md` § 4 have public fields without `#[non_exhaustive]`, and arrow-rs types in a published signature would break the API with every arrow major release (r12 § 2.8, T11).
- Three public surfaces exist: the Python package (stubs from {{#f5-01-python-core}}), the Rust crates, the JSON schemas of `docs/api-sketch.md` § 5.3 and `docs/ux-contract.md` § 4.7. With the registry ({{#f1-01-engine-registry}}) every operation also has a version.

**Design**
- Production practice: `cargo semver-checks` (Rust), a stub diff (as typeshed and Polars do), Polars' `@unstable` marker for names not yet frozen.
- One CI job, `api-diff`, against the last release tag (before the first release: against a baseline file committed with this issue):
  - `cargo semver-checks` on the published crates;
  - a diff of the generated `.pyi` stubs;
  - a diff of the JSON schemas and of the registry listing (names, parameters, defaults, result schema, operation version).
- A breaking diff fails the job unless the pull request carries the label `api-change` and a changelog line. A changed operation version needs a changelog line that names the algorithm whose output changed.
- Rust: parameter structs get `#[non_exhaustive]` and constructors; no arrow-rs type in a public signature of a published crate (Arrow goes through the C data interface).
- Names marked ‡ in `docs/api-sketch.md` § 2.10 carry a runtime `unstable` mark until the pre-launch review of {{#m8-08-release}} freezes them.

**Acceptance criteria**
- [ ] The `api-diff` job runs on every pull request. A test pull request that removes a Python parameter, renames a Rust public function and changes a schema field fails it; with the label and a changelog line it passes.
- [ ] Every public parameter struct is `#[non_exhaustive]`; a `cargo public-api` (or rustdoc JSON) listing shows no arrow-rs type in public signatures of the published crates.
- [ ] Calling a name marked unstable emits the unstable warning once per process (test).
- [ ] `CONTRIBUTING.md` says how to make an intended break.

**Depends on** {{#f5-01-python-core}}

**Design reference.** `docs/api-sketch.md` § 2.10 (stability of names) and § 4 (the Rust API).
