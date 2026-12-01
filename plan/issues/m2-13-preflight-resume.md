---
title: Resumable ingest: checkpoints, a manifest, and clean scratch
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P0, risk:medium, size:M
---
**Goal.** An ingest that stops (a crash, `kill -9`, Ctrl-C, a reboot) resumes from its last completed phase and produces the same bytes as an uninterrupted run. Scratch is cleaned on success, failure and cancellation.

**Context**
- The preflight half is built: the estimate (`crates/everygraph-ingest/src/build/estimate.rs` l. 115) and `everygraph ingest --dry-run` (`crates/everygraph-cli/src/ingest.rs` l. 63, 109) (audit `issues.md` § 6, #40). No manifest and no resume exist.
- A long ingest that cannot resume breaks the "works at any size" promise ({{#m0-12-ux-contract}}). `docs/ux-contract.md` § 5 specifies checkpoints, the scratch directory, the manifest, staleness and the words.
- The preflight estimates bytes (peak memory, scratch, output size). It predicts no wall time: the planner shows no predicted seconds (REPORT § 6.8). Ingest reports the write rate it measured ({{#f1-06-measured-rates}}).

**Design.** As `docs/ux-contract.md` § 3 and § 5 specify:
- Checkpoints at phase boundaries (dictionary built, buckets written, sections committed), with a manifest in the scratch directory `.everygraph-ID` beside the output; memory-backed scratch counted against the budget (P-5, P-18).
- The fingerprint of R-4: input identity, phase versions and budget-dependent layout checked against the manifest (R-3, R-7). A resume under another `--threads` or a smaller `--memory` is allowed where the layout does not depend on them, and refused with the R-7 message where it does.
- The `old-scratch` warning (R-10). Cleanup on success, failure and cancellation.
- A resume keeps the treatment order, storage order and ingest report of `docs/spec/graph-semantics.md` § 2.3, § 2.5 and § 2.8: it never counts a row twice nor changes which row `collapse` keeps.
- The preflight's wall-time estimate is removed with the other predicted seconds; its byte estimates stay.

**Acceptance criteria**
- [ ] Interruption at each phase, then resume under another `--threads` and a smaller `--memory`: the output is byte-identical to an uninterrupted run (the tests that `docs/ux-contract.md` § 8 assigns to this issue)
- [ ] `kill -9` at ten random points during a Friendster ingest: every resume completes, byte-identical to an uninterrupted run (under `systemd-run --user --scope -p MemoryMax=16G -p MemorySwapMax=0`)
- [ ] The ingest report's identities (`rows = rejected + dropped.self_loops + dropped.duplicates + merged + edges`, `edges = pairs + repeated`) hold on every oracle graph after an interruption and resume at each phase
- [ ] The fingerprint and R-7 table tests; the clean-up tests; the fault-injection sweep of the manifest ({{#m2-29-fault-injection-io}}), and an ALICE-style multi-file crash model of the manifest and of `everygraph_io::persist` (the rename and the directory sync), with short exhaustive workloads (pillai-2014-alice, mohan-2018-crashmonkey)
- [ ] `--dry-run` shows no predicted time

**Design reference.** `docs/ux-contract.md` § 3 (preflight), § 5 (stopping and continuing; § 5.4 the words), § 8 (test hooks); `docs/api-sketch.md` Story 9 (an interrupted job, resumed).

**Depends on** {{#m2-08-csr-build}}, {{#f0-03-planner-time-model}}
