---
title: Unsafe code: a panic-safety checklist, and SIMD paths equal on arm64 and in Node
milestone: F2 · Engine on every machine
labels: type:infra, area:engine, P2, risk:medium, size:S
---
**Goal.** Every `unsafe` block in product code holds its invariants when a panic unwinds through it, and every SIMD path gives the same bytes as the scalar path on x86-64, arm64 (NEON) and wasm32 (simd128).

**Context**
- Review r7 E9 (proposed, not run; `docs/research/review-2026-12/r7-trust/synthesis.md`): NEON and simd128 equivalence on arm64 and in Node is untested; the panic-safety of raw-pointer writes in parallel code has no checklist.
- Free GitHub-hosted arm64 Linux and macOS arm64 runners exist (REPORT § 8.3); CI already runs a wasm32 hash check for some kernels (`tools/check_wasm_toy.py`).

**Design.** The practice of the Rust standard library and `rayon`: a guard that restores the invariant on unwind, written next to each `unsafe` block, and the scalar path as the reference in equivalence tests.

**Acceptance criteria**
- [ ] CONTRIBUTING.md rule 3 gains the checklist (unwind, aliasing, initialization, bounds). The `// SAFETY:` line is already enforced (`Cargo.toml`: `undocumented_unsafe_blocks` and `multiple_unsafe_ops_per_block` at `deny`).
- [ ] A property test per SIMD routine compares it with the scalar path; it runs on the x86-64, arm64 Linux, macOS arm64 runners and on wasm32 in Node.
- [ ] Miri covers every module with `unsafe`: the tests of each run under `miri-core` (`tools/gate.sh full --miri`, long-run queue) or under `ci.yml`'s Miri on a push that changes `unsafe` code; a module that neither runs is added (the cadence is `docs/checks.md`'s, not nightly)
- [ ] No code assumes a 4 KiB page where the system's page size matters: macOS arm64 and some Linux arm64 kernels use 16 KiB pages. Every use of a fixed 4096 (`SEGMENT_ALIGN`, the container's `BLOCK`, the Arrow column `PAGE`, `madvise` ranges, direct-I/O alignment, the written-pages count) is either a format constant independent of the page size, said so in its comment, or reads the page size from the system; a test on the macOS arm64 runner maps, advises and reads a file at offsets that are 4 KiB but not 16 KiB aligned (2026-12-06)

**Depends on** {{#m0-02-ci}}, {{#f0-11-close}}

Found by PR #684 (the `unsafe` list from the code): the Miri test of `crates/everygraph-io/src/heap.rs` (`cargo +nightly miri test -p everygraph-io --lib heap::`) is named by its module header but no job of `ci.yml` and no `tools/gate.sh --miri` step runs it.
