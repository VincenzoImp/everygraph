---
title: The ingest lane's crates hold no open finding that F2's exit needs
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P1, risk:low, size:M
---
**Goal.** One place for the findings on the crates of the Ingest lane (`docs/ROADMAP.md`, "F2's lanes") that F2's exit needs (`CLAUDE.md` § 2): a lane on these crates takes the ready boxes here into its next block. A bug goes to the issue it concerns first; when it lands here, this issue carries the label `correctness` while it holds it.

**Crates.** `everygraph-ingest` and its `ingest-dict` lock.

**Acceptance criteria**
- [ ] `crates/everygraph-ingest/tests/heap_peak.rs` (2,267 lines) is split into one module per reader or phase, so that two lanes on ingest touch different test files (the process review of 2026-12-09)

**Depends on** nothing.
