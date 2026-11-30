---
id: jung-2026-miri
title: "Miri: Practical Undefined Behavior Detection for Rust"
authors: Ralf Jung, Benjamin Kimock, Christian Poveda, Eduardo Sánchez Muñoz, Oli Scherer, Qian Wang
year: 2026
venue: POPL 2026 (PACMPL 10, POPL, art. 48)
doi: 10.1145/3776690
record: crossref:10.1145/3776690 (DOI printed on the paper)
fulltext: https://research.ralfj.de/papers/2026-popl-miri.pdf
local: /home/tux/graphlab/papers/r7-trust/2026-jung-miri.pdf sha256:2245db3aeef6da10d89061a47c5df945378376f154784871237d6c2f1918529c
read: partial
read_parts: [abstract, §1, §2 (what Miri checks; limits as a testing tool), §5 (intrinsics, FFI), §6 evaluation (Fig. 7 results over the registry, overhead), §7 bugs found (Fig. 10)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** Detect all de-facto Undefined Behavior of a deterministic Rust
execution: out-of-bounds and use-after-free with provenance, invalid values, aliasing
violations (Stacked or Tree Borrows), data races, weak-memory behaviours (sampled).

**How it works.** An interpreter of Rust's MIR with an instrumented memory model; shims for
common OS APIs; implementations of 100+ x86 vendor intrinsics (§ 5); random scheduling and
weak-memory exploration per seed.

**Results, with their conditions.** Over the test suites of more than 100,000 crates: 70.3%
of tests pass, 22.5% fail (UB, unsupported operation or assertion), 7.2% time out (Fig. 7b;
60 s per test, 1 h and 8 GiB per crate, AMD 3970X). Per crate: 7.8% show UB, 21.7% hit an
unsupported operation. Overhead: about 3,000× native, up to about 7,000× at the largest
input (§ 6), "too slow for typical fuzzing setups".

**Limits.** Only executed paths; only the schedules and weak-memory outcomes sampled;
FFI and many syscalls unsupported; too slow for large inputs.

**Takeaways for Everygraph.** We run Miri with many seeds on `par::` and `edge_map::`
under Tree Borrows (`determinism.yml`, `ci.yml` sanitizers) — **level** with the paper's
recommended use. Two gaps: (1) the SIMD decoder (`everygraph-format/src/adjacency/simd.rs`) has scalar, SSSE3, NEON
and wasm `simd128` paths; CI runs Miri on the scalar and SSSE3 paths (`ci.yml`, sanitizers job,
`RUSTFLAGS=-C target-feature=+ssse3`). The NEON and `simd128` paths never run under Miri.
Options: `cargo miri --target aarch64-unknown-linux-gnu` (Miri interprets other targets;
whether it implements the NEON intrinsics used here is not checked), or a test that
compares each path with the scalar one on the fuzz corpus on an arm64 runner. (2) Replay the fuzz corpora of the decoders under Miri
nightly (the corpus is small; at 3,000× a short corpus is minutes), which joins the two
dynamic tools on the inputs most likely to hit edge cases. Cost: one nightly job.

**Safe claims and do-not-claim.** Safe: "Miri finds UB on the paths the tests execute."
Do not claim Miri proves the absence of UB, or covers code that only runs on large inputs.

**Citation leads.** Tree Borrows (PLDI 2025); Stacked Borrows (POPL 2020); RUDRA;
`cargo-careful`; Kani (bounded model checking for Rust).

**Decision proposed.** adopt — add the nightly corpus replay under Miri; check which SIMD
paths Miri never sees.
