---
title: The identifier dictionary holds heap outside the ledger that grows with the nodes
milestone: F2 · Engine on every machine
labels: area:ingest, type:feature, P0, risk:medium, size:S
---
**Goal.** The identifier dictionary of the build holds no heap that grows with the number of nodes outside its reservations.

**Context**
- The nightly no-OOM search found untracked heap of 38.7 B per node in the dictionary (sparse ids, stride 2^20), against the suite's limit of 1.0 B per node (CI runs 46003959049 and 46143975098 on commit 3ca779a7, `crates/everygraph-memtest/tests/no_oom.rs`; audit D-02, note 5). No issue recorded it. Extrapolation only: 38.7 B per node on Friendster's 65.6 M nodes is about 2.5 GB outside the budget.
- Code: `crates/everygraph-ingest/src/ids/` (dictionary, perfect hash, scratch). The F0 rework may replace this id path with a sort-based mapping (REPORT § 6.13); this fix applies to whichever path ships.

**Design.** Every growing structure is reserved before it grows, as the rest of the build does (`build/rows.rs`, `Flight`).

**Acceptance criteria**
- [ ] A recipe in `everygraph_memtest::graphs` reproduces the finding at three sizes; the slope test of the built suite (PR #251) fails on it before the fix and passes after.
- [ ] The cause is named in the pull request.
- [ ] The nightly search passes on the dictionary's inputs.

**Depends on** {{#f0-07-ingest-ids}}
