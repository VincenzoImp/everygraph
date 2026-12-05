---
title: The identifier dictionary holds heap outside the ledger that grows with the nodes
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P0, risk:medium, size:S
---
**Goal.** The identifier dictionary of the build holds no heap that grows with the number of nodes outside its reservations.

**Context**
- The nightly no-OOM search found untracked heap of 38.7 B per node in the dictionary (sparse ids, stride 2^20), against the suite's limit of 1.0 B per node (CI runs 46003959049 and 46143975098 on commit 3ca779a7, `crates/everygraph-memtest/tests/no_oom.rs`; audit D-02, note 5). No issue recorded it. Extrapolation only: 38.7 B per node on Friendster's 65.6 M nodes is about 2.5 GB outside the budget.
- Code: `crates/everygraph-ingest/src/ids/` (dictionary, perfect hash, scratch). {{#f0-07-ingest-ids}} kept the dictionary (ADR 0008, 2026-12-05). Its comparison saw the anonymous peak up to 0.2 GiB above a 4 GiB budget (URL keys, 500 M endpoints, 9.09 M distinct keys; PR #620, exploratory), and the prefix index reserves 16 B per key plus twice its key arena while it grows.

- The key-kind sample (`ids/build.rs`, `detect_from`, the first 4,096 keys) is copied before any reservation: about 210 kB on short keys, flat with the graph (f1-33, PR #676); with keys up to 65,537 bytes it could reach about 268 MB (estimate from the constants, not measured).

**Design.** Every growing structure is reserved before it grows, as the rest of the build does (`build/rows.rs`, `Flight`).

**Acceptance criteria**
- [ ] A recipe in `everygraph_memtest::graphs` reproduces the finding at three sizes; the slope test of the built suite (PR #251) fails on it before the fix and passes after.
- [ ] The cause is named in the pull request.
- [ ] The nightly search passes on the dictionary's inputs.

**Depends on** {{#f0-07-ingest-ids}}
