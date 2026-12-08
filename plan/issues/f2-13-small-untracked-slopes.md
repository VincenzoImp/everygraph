---
title: A run holds no memory beyond its plan's estimate: the read window, views, readers and result columns
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:high, size:M, correctness
---
**Goal.** What a run holds stays within what its plan estimates and its ledger counts. The estimate is what `admit` claims, so a holder the estimate misses breaks the no-OOM promise at the smallest budget. The first box comes first: it is a correctness finding of the F1 close, and the release waits for it.

**Context**
- The review of PR #829 measured a streamed run's anonymous peak above its plan's estimate, growing with the read window (box 1), and found a view's run that counts none of its mask (box 2).
- The fuzz heap bound (PR #515) found two readers that hold heap out of proportion to what they decode (boxes 4 and 5); the statistics' heap bound is loose (box 3, PR #820); a result column is copied outside the budget (box 6, PR #790).
- Done here: the four slopes the nightly search flagged on commit 3ca779a7 were run-to-run spread before the first reservation (PRs #676 and #707; audit D-02, note 5).
- The memory that macOS counts as the process's own and the ledger does not track is {{#f2-21-cgroup-monitor}}'s (moved 2026-12-08).

**Design.** Count each holder that grows with the window or the view in the plan's stages, as the other holders are (ADR 0031); bound each reader by what it has decoded. Memory accounting: one mechanism per pull request, each with a Tier-2 review (`docs/WORKER.md` § 7).

**Acceptance criteria**
- [ ] Core's heap beyond what callers reserve is counted and tested: `par.rs` scatter puts a part per cell on the heap outside its reserved table, and `segment.rs` (`+` in the kernel window) goes 1 byte over its reservation; a core `tests/heap.rs` with the counting allocator, as format's, kills the five heap survivors of the core mutant audit (PR #848)
- [ ] A streamed run with a large read window holds more anonymous memory than its plan's estimated peak: com-orkut PageRank, forced streamed, 16 threads, from 380 MB of budget up, the anonymous peak is 8–20 MB above the estimate (anon − ledger 68–76 MB at 450 MB–2 GB, 7.4 MB at the smallest budget); rmat-20-a450 the same shape; the validation matrix's wide-window cell shows it on every run (com-orkut PageRank 325.4 MB against an estimate of 296.8 MB at 658 MB; europe-osm PageRank 1,905.5 MB against 1,888.0 MB at 2,055 MB). The budget held (direct reads left 34–130 MB), but the estimate is what `admit` claims: count what grows with the window (the review of PR #829; exploratory, loaded host). A correctness finding: the release waits for it
- [ ] A view's run counts its mask's bitsets, parent map and offsets; today only the planner's estimate of a view is checked against its parent's (the review of PR #829)
- [ ] `STATS_HEAP_BYTES` (format `stats.rs`) is 3,728 B above the real peak of the statistics (it sizes a partial count by `FIXED`, 640 B, not `size_of::<DegreeProfile>()`, 592 B); tighten it to the peak the test of PR #820 models, so a test at the edge kills a smaller cut
- [ ] The text reader holds heap in proportion to what it decodes on damaged zstd input: a 34-byte frame with the dictionary-id flag set holds 2.3 MB with 0 rows today, a valid 22-byte file 10 KB (found by the fuzz heap bound, PR #515).
- [ ] The column reader holds no fixed ~16.7 KB per batch for 1-row batches (255 batches hold 4.27 MB today; PR #515).
- [ ] `everygraph-io`'s `table::Values::array` copies each result column inside the budget (today outside it, allowed by the lint with that reason) (PR #790)
- [x] One checkbox per operation in the pull request with its recipe, the slope before and after, and the cause (PR #676: spread before the first reservation over 3,072 nodes).
- [x] The nightly search passes on these four operations (PRs #676 and #707, nightly sizes run locally: every operation at most 0.152 B per node, hops/mapped, sssp, verify and Leiden included).
- [ ] The `stats` fuzz target also goes through the hosts' open path, not only the engine's planning API (found in PR #761) (from {{#f1-36-planner-v2-leftovers}})

**Depends on** nothing.
