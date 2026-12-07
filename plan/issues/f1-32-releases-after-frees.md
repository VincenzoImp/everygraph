---
title: Every reservation is released after what it covers is freed
milestone: F1 · Foundations
labels: type:feature, area:foundations, P1, risk:medium, size:M
---
**Goal.** No reservation is given back to the ledger while the memory it covers is still allocated, in any product crate.

**Context.** PR #644 made the counting allocator of the tests record the heap beyond the ledger at each release (`counting::released`). It found and fixed three early releases in `everygraph-format`. The same check finds early releases outside format, which PR #644 did not fix: up to 22.5 MB under "buckets being finished" (ingest, `finish_round`), about 1 MB under "frontier" (Leiden's fast mode, in the no-OOM suite), 0.27 MB under "text blocks in flight", and others. Between the release and the free, another call can take those bytes: memory outside the ledger, the class of defect behind the red nightly of 2026-12. Until they are fixed, `probe::measure` (the no-OOM suite) and `crates/everygraph-ingest/tests/heap_peak.rs` turn the check off with `counting::check_releases(false)`.

**Design.** For each site the check names: free first, release after (a block scope, a drop order, or a guard that owns both). Then remove the two `check_releases(false)` calls, so the no-OOM suite and ingest's heap test fail on any early release.

**Acceptance criteria**
- [x] The list of early releases the check reports with the check on (purpose, bytes, site), each fixed
- [x] No `check_releases(false)` is left: the no-OOM suite and `heap_peak.rs` run with the check on
- [x] The nightly sizes job passes on the branch (CLAUDE.md § 4) — moved to {{#f1-33-nightly-no-oom-green}} (audit of 2026-12-07)

**Depends on** {{#f1-28-reservations-against-counting-allocator}}
