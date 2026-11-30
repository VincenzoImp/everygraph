---
title: Supply chain: no unused dependency, one effect scan of the lock file, a reproducible-build check planned
milestone: F2 · Engine on every machine
labels: area:foundations, type:infra, P2, risk:low, size:S
---
**Goal.** No product crate carries a dependency it does not use, every dependency's effects are known once, and the first binary release can be checked for reproducible builds.

**Context**
- One unused dependency in product code: `xxhash-rust` in `crates/everygraph-cli/Cargo.toml` (audit D-04; review r7 E8, `docs/research/review-2026-12/r7-trust/experiments/e8.md`). Its removal is {{#f1-10-defects}}'s; this issue keeps it from coming back.
- Review r7 § 4.4: an effect scan of `Cargo.lock` (build scripts, proc macros, `unsafe`, network or file access at build time) and a double-build check before the first binary release.

**Design.** What Rust projects do today: `cargo machete` (or `cargo udeps`) in CI, `cargo deny` already present (`deny.toml`), a one-time review of build scripts and proc macros, and two builds compared byte for byte.

**Acceptance criteria**
- [ ] `cargo machete` runs in the pull-request CI and fails on an unused dependency.
- [ ] A one-time effect scan of `Cargo.lock` recorded in CONTRIBUTING.md: each crate with a build script or proc macro, and what it does.
- [ ] A double-build check (two clean builds of the CLI and the Python wheel, compared) is written as a job ready for the release issue ({{#m8-08-release}}), and run once.

**Depends on** {{#m0-02-ci}}
