---
title: Each reservation of format and ingest is checked against the counting allocator
milestone: F1 · Foundations
labels: type:infra, area:foundations, P1, risk:medium, size:M
---
**Goal.** A change that makes format or ingest reserve less than it allocates fails a test. Every reservation of these two crates is compared with what the counting allocator sees, so heap outside the ledger cannot hide behind a mutant that "only" changes a size.

**Context**
- The survivors' audit ({{#f0-10-tests}}, PR #604) explained 175 format and 122 ingest mutants as "loosening a bound only reserves more". The group also holds mutants that reserve less: `Batch::heap_bytes -> 0` (`ingest/src/text/parse.rs`), `+ → -` in `bytes_for` (`format/src/adjacency/decode.rs`), `Reversed::held` (`ingest/src/build/transpose.rs`), `in_flight_bytes` (`ingest/src/build/rows.rs`). A reservation smaller than the allocation is memory outside the ledger: the class behind the red nightly no-OOM job of 2026-12 and most second review rounds of F0 (F0 retrospective, finding 5).
- A per-crate mutant run cannot see this: cargo-mutants runs only the mutated crate's own tests (`tools/mutants.sh`), and the tests that compare reservations with real allocations live in `everygraph-memtest`, another crate.
- The counted allocator is `everygraph_io::Heap` (`io/src/heap.rs`, one per process since {{#f1-22-one-counted-allocator}}); memtest's `counting` module reports the bytes beyond the ledger by phase.

**Design.**
- For each function of format and ingest that turns a size into a reservation (`heap_bytes`, `bytes_for`, `held`, `in_flight_bytes` and the like; the list in the pull request, found with `rg` and the audit's group (b)), a test in the crate's `tests/` runs the structure it sizes under `everygraph_io::Heap` and checks that the bytes allocated stay within the bytes reserved, plus a stated slack. Property tests over sizes, as memtest's slope test does, rather than single cases.
- Where a test can only live in memtest, the mutant run of format and ingest also runs memtest's PR suite (`tools/mutants.sh` gains a per-crate extra test command), so the mutants reach it.

**Acceptance criteria**
- [x] The four mutants named above, and every other mutant of group (b) that lowers a reservation, are caught: the `missed.txt` of a re-run of format and ingest lists none of them, or each one left is shown to reserve more, not less. — moved to {{#f1-12-close}} (format) and {{#f1-39-ingest-holds-what-it-plans}} (ingest) (audit of 2026-12-07)
- [x] The list of sizing functions of format and ingest, each with the test that checks it against `everygraph_io::Heap`.
- [x] The re-run's time stays within the mutants job's box, or the extra cost is stated. — moved to {{#f1-12-close}} and {{#f1-39-ingest-holds-what-it-plans}} (audit of 2026-12-07)

**Depends on** {{#f1-22-one-counted-allocator}}
