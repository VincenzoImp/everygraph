---
title: Ledger: a reclaimable memory kind, a shrink hook, reservation at pass start, a reclaim order
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** The memory ledger can hold memory that a holder gives back on request. A resident share, a raw copy or a cache is reserved as reclaimable; when a later reservation does not fit, reclaimable holders shrink first, in a stated order, and the run goes on with the same bits. Each pass reserves what it needs at its start and allocates freely inside it.

**Context**
- REPORT § 6.9 and `docs/DESIGN.md` ("The executor and the ledger", D11): "A reclaimable `MemoryKind` and a `shrink_to` hook. Reserve at the start of a pass; allocate freely inside it. On refusal, reclaimable holders shrink first, in an order set by the phase's re-read and write costs. Never evict clean data the phase re-reads."
- Today: `MemoryKind` has `Anonymous` and `FileBacked` only (`crates/everygraph-core/src/memory.rs` l. 99–108). A `Reservation` can `shrink` and `try_resize` (l. 369–399), but the ledger cannot ask a holder to give memory back. The ledger is lock-free with 64 slots. Settings are copied at `Plan::new`. The only holder that could resize, `BlockCache`, is deleted by {{#f0-06-block-cache}}.
- Users of the kind: the resident share of a compressed source ({{#f2-01-read-mode-residency}}) and the raw copy built at a pass boundary ({{#f1-07-planner-v2}}, step 3); later the out-of-core Leiden working copy ({{#m4-04-ooc-leiden}}).
- Production practice: Velox's memory arbitrator asks operators to reclaim (spill or shrink) before it fails a reservation, and reclaim changes time, not results; DuckDB's buffer manager evicts unpinned blocks before it refuses. The open point of REPORT § 6.9: the eviction rule rests on one relational paper, so the order is kept simple and measured on the matrix.

**Design.** The simplest form that serves the two users above.
- A third kind, `Reclaimable`, counted against the budget like anonymous memory.
- A holder of that kind registers a shrink hook: `shrink_to(bytes) -> bytes_now_held`. The hook runs at the holder's next safe point (a pass boundary or between lists), never inside a list loop; the holder answers with what it released.
- Reserve at pass start: the executor reserves each holder's bytes for the pass before the pass begins (the registry's counted work). Inside the pass, allocation draws on that reservation; a pass never fails half-way for want of a reservation it could have asked for at its start.
- On a refused reservation, the ledger asks reclaimable holders to shrink, in order: first data the running phase does not read again, then data with the lowest re-read cost per byte (from the counted passes left). Clean data that the running phase re-reads is never taken. If shrinking does not free enough, the reservation is refused as today, with the smallest budget.
- Every shrink is reported to the executor, which records it as a run fact ({{#f1-02-result-model}}) and shows it in `explain` after the run.

**Acceptance criteria**
- [ ] `MemoryKind::Reclaimable` and the shrink hook exist; a test holder of the kind shrinks when a later reservation would not fit, and the later reservation succeeds
- [ ] The reclaim order is tested: of two reclaimable holders, the one the phase does not re-read shrinks first; a holder the running phase re-reads is never shrunk (a test)
- [ ] A forced shrink at every pass boundary leaves result hashes unchanged (determinism grid, on a test operation with a reclaimable holder)
- [ ] A refusal after shrinking still names the smallest budget, and that budget runs
- [ ] The ledger's existing tests and the memory bound against `Budget::peak` on the oracle corpus hold
- [ ] Tier-2 review (memory accounting, lock-free state)

**Depends on** {{#f0-02-one-node-array}}, {{#f0-06-block-cache}}
