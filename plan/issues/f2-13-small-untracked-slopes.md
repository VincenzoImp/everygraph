---
title: A run holds no memory beyond its plan's estimate: the read window, views, core's heap and result columns
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:high, size:L, correctness
---
**Goal.** What a run holds stays within what its plan estimates and its ledger counts. The estimate is what `admit` claims, so a holder the estimate misses breaks the no-OOM promise at the smallest budget. The read window's box is a correctness finding of the F1 close, and the release waits for it.

**Context**
- The review of PR #829 measured a streamed run's anonymous peak above its plan's estimate, growing with the read window, and found a view's run that counts none of its mask.
- A result column is copied outside the budget (PR #790). The two readers that the fuzz heap bound found (PR #515) are {{#f2-52-ingest-buffers-reserved}}'s (2026-12-08), with the other readers.
- Done here: the four slopes the nightly search flagged on commit 3ca779a7 were run-to-run spread before the first reservation (PRs #676 and #707; audit D-02, note 5).
- The memory that macOS counts as the process's own and the ledger does not track is {{#f2-21-cgroup-monitor}}'s (moved 2026-12-08).

**Design.** Count each holder that grows with the window or the view in the plan's stages, as the other holders are (ADR 0031). A holder gets a reservation when it grows with the nodes, the entries, the threads or the window; one of a fixed size below 1 MiB lives in the process's part of the reserve (ADR 0035, decision 1). The window and the view are one pull request on the planner's stages, after {{#f2-57-reserve-counts-what-the-plan-holds}} changes them; core's heap, the result column and the format crate's boxes (the i686 bound and heap test, the dead code) are one pull request per crate. Each has a Tier-2 review (memory accounting).

**Acceptance criteria**
- [ ] `index_bytes_bound` (format) counts 8 B for each select sample where a 32-bit target holds 4: on i686 the bound is 131,102 B above the peak of 786,738 B for 2^20 nodes without an edge; count the sample at its target's size (the review of PR #859)
- [ ] `heap::an_index_built_holds_no_more_than_its_bound` (format) holds on i686 with several test threads: "8000 lists of half a block … 24 B beyond the ledger" failed 11 of 30 runs on a branch and 8 of 30 on dev, 0 of 15 with one thread as the gate runs it; another thread's allocation counted in the scope (the review of PR #860; moved from {{#f2-48-reports-say-what-ran}}) — the fix is in memtest's counting scope: {{#f2-62-counting-scope-of-named-threads}} (PR #872)
- [ ] Dead code of the format crate that the mutant audit showed: `stream.rs::out_of_memory`, the unreachable branch of `tail_is_zero`, the overflow and subnormal branches of `compose`, the pushed byte end in `adjacency/reader.rs` that no reader reads, the comparison in `identity/scan.rs` that equals `events.is_some()` (PR #859)
- [ ] Core's heap beyond what callers reserve is counted and tested: `par.rs` scatter puts a part per cell on the heap outside its reserved table, and `segment.rs` (`+` in the kernel window) goes 1 byte over its reservation; a core `tests/heap.rs` with the counting allocator, as format's, kills the five heap survivors of the core mutant audit (PR #848)
- [ ] A streamed run with a large read window holds more anonymous memory than its plan's estimated peak: com-orkut PageRank, forced streamed, 16 threads, from 380 MB of budget up, the anonymous peak is 8–20 MB above the estimate (anon − ledger 68–76 MB at 450 MB–2 GB, 7.4 MB at the smallest budget); rmat-20-a450 the same shape; the validation matrix's wide-window cell shows it on every run (com-orkut PageRank 325.4 MB against an estimate of 296.8 MB at 658 MB; europe-osm PageRank 1,905.5 MB against 1,888.0 MB at 2,055 MB). The budget held (direct reads left 34–130 MB), but the estimate is what `admit` claims: count what grows with the window (the review of PR #829; exploratory, loaded host). A correctness finding: the release waits for it
- [ ] A view's run counts its mask's bitsets, parent map and offsets; today only the planner's estimate of a view is checked against its parent's (the review of PR #829)
- [ ] `everygraph-io`'s `table::Values::array` copies each result column inside the budget (today outside it, allowed by the lint with that reason) (PR #790) — `TableWriter` has no `Memory`, and its callers are in everygraph-cli (`table.rs`, `export.rs`): one io + cli pull request, with the next box (PR #872's report)
- [ ] `TableWriter`'s Parquet sink holds its in-progress row group inside the budget: `ArrowWriter::try_new(file, schema, None)` keeps up to 1,048,576 rows on the heap (parquet's default row-group size), more than the batch copy above 2^14 rows; bound it (`max_row_group_bytes`, `flush`) or count it (`in_progress_size`) (read from the code, PR #872's report)
- [x] One checkbox per operation in the pull request with its recipe, the slope before and after, and the cause (PR #676: spread before the first reservation over 3,072 nodes).
- [x] The nightly search passes on these four operations (PRs #676 and #707, nightly sizes run locally: every operation at most 0.152 B per node, hops/mapped, sssp, verify and Leiden included).
- [ ] The `stats` fuzz target also goes through the hosts' open path, not only the engine's planning API (found in PR #761) (from {{#f1-36-planner-v2-leftovers}})
- [ ] Core's other header arrays that grow with segments or threads are reserved or shown below ADR 0035's fixed size: `SegVec`'s segment table, the lists of `SegColumns::parts` and of ranged writes that cross a segment, `ScratchPool`'s slot headers, `SegmentReader`'s buffer; memtest's `counting.rs` lists core's `tests/heap.rs` among its users (the report of PR #871)

**Depends on** {{#f2-57-reserve-counts-what-the-plan-holds}}
