---
title: Ledger: a reclaimable memory kind, released by the executor at pass boundaries
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:medium, size:S
---
**Goal.** The memory ledger can hold memory that the run gives back when it needs room. A resident share or a raw copy is reserved as reclaimable. Before the executor reserves the next pass, it releases reclaimable holders that do not fit beside it, and the run goes on with the same bits. Each pass reserves what it needs at its start and allocates freely inside it.

**Context**
- REPORT § 6.9 and ADR 0031: "Reserve at the start of a pass; allocate freely inside it." Reclaim at pass boundaries is bookkeeping of one executor, not an arbitrator between concurrent queries (Velox's arbitrator serves many queries at once; here one run owns its holders).
- Today: `MemoryKind` has `Anonymous` and `FileBacked` only (`crates/everygraph-core/src/memory.rs`). A `Reservation` can `shrink` and `try_resize`. The only holder that could resize, `BlockCache`, is deleted by {{#f0-06-block-cache}}.
- Users: the resident share of a compressed source ({{#f2-01-read-mode-residency}}) and the raw copy built at a pass boundary ({{#f2-14-planner-adaptation}}); later the out-of-core Leiden working copy ({{#m4-04-ooc-leiden}}). None exists in F1, so this issue lands in F2 with its first user.
- Production practice: DuckDB's buffer manager evicts unpinned blocks before it refuses; reclaim changes time, not results.

**Design.** The simplest form that serves the users above.
- A third kind, `Reclaimable`, counted against the budget like anonymous memory.
- The executor owns its reclaimable holders. At a pass boundary, before it reserves the next pass, it releases those that do not fit beside the pass: first a holder the passes left do not read, then the one with the fewest passes left that read it, each released whole or shrunk with `Reservation::shrink`. Data the next pass reads is never released while the pass can still fit without it.
- No callback from the ledger into holders, no general eviction order: added only when a second run in the same process needs it, with a measured case.
- Every release is a run fact ({{#f1-02-result-model}}) and shows in `explain` after the run.

**Acceptance criteria**
- [ ] `MemoryKind::Reclaimable` exists; a test run with a reclaimable holder releases it at a pass boundary when the next pass would not fit, and the next reservation succeeds
- [ ] A holder the passes left read is released only after one they do not read (a test)
- [ ] A forced release at every pass boundary leaves result hashes unchanged (determinism grid, on a test operation with a reclaimable holder)
- [ ] A refusal after releasing still names the smallest budget, and that budget runs
- [ ] The ledger's existing tests and the memory bound against `Budget::peak` on the oracle corpus hold
- [ ] Tier-2 review (memory accounting)
- [ ] When the run alone fits and only the kept copy does not, the call goes on without the copy instead of being refused once (needs `trim_claim` to give back as well as lower) (found by PR #772) (from {{#f1-36-planner-v2-leftovers}}, 2026-12-08)

**Depends on** {{#f0-02-one-node-array}}, {{#f0-06-block-cache}}
