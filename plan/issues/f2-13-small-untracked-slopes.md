---
title: The text reader on damaged zstd input and the column reader on small batches hold only what they decode
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:low, size:S
---
**Goal.** Two readers hold heap only in proportion to what they decode. The four operations that the nightly search flagged are done: their slopes were run-to-run spread (PRs #676 and #707).

**Context.** The nightly no-OOM search on commit 3ca779a7 reported slopes just above its limit of 1.0 B per node: k-hop on a mapped graph 1.64, SSSP on a mapped graph 1.06, `verify` 1.13, Leiden with the cache 1.19 (CI runs 46003959049, 46143975098; audit D-02, note 5). The same commit passed the next night, so the check was not repeatable. PR #676 found the cause: run-to-run spread before the first reservation over 3,072 nodes, and made the search repeatable.

**Design.** Bound what each reader holds by what it has decoded, checked by the fuzz heap bound and the counting allocator.

**Acceptance criteria**
- [ ] A streamed run with a large read window holds more anonymous memory than its plan's estimated peak: com-orkut PageRank, forced streamed, 16 threads, from 380 MB of budget up, the anonymous peak is 8–20 MB above the estimate (anon − ledger 68–76 MB at 450 MB–2 GB, 7.4 MB at the smallest budget); rmat-20-a450 the same shape; the validation matrix's wide-window cell shows it on every run (com-orkut PageRank 325.4 MB against an estimate of 296.8 MB at 658 MB; europe-osm PageRank 1,905.5 MB against 1,888.0 MB at 2,055 MB). The budget held (direct reads left 34–130 MB), but the estimate is what `admit` claims: count what grows with the window (the review of PR #829; exploratory, loaded host). A correctness finding: the release waits for it
- [ ] A view's run counts its mask's bitsets, parent map and offsets; today only the planner's estimate of a view is checked against its parent's (the review of PR #829)
- [ ] `STATS_HEAP_BYTES` (format `stats.rs`) is 3,728 B above the real peak of the statistics (it sizes a partial count by `FIXED`, 640 B, not `size_of::<DegreeProfile>()`, 592 B); tighten it to the peak the test of PR #820 models, so a test at the edge kills a smaller cut
- [ ] The text reader holds heap in proportion to what it decodes on damaged zstd input: a 34-byte frame with the dictionary-id flag set holds 2.3 MB with 0 rows today, a valid 22-byte file 10 KB (found by the fuzz heap bound, PR #515).
- [ ] The column reader holds no fixed ~16.7 KB per batch for 1-row batches (255 batches hold 4.27 MB today; PR #515).
- [x] One checkbox per operation in the pull request with its recipe, the slope before and after, and the cause (PR #676: spread before the first reservation over 3,072 nodes).
- [x] The nightly search passes on these four operations (PRs #676 and #707, nightly sizes run locally: every operation at most 0.152 B per node, hops/mapped, sssp, verify and Leiden included).
- [ ] The memory macOS counts as the process's own and the ledger does not track is found and bounded: footprint minus ledger is 2–22 MiB on the matrix cells, and in one cell (web-google PageRank, default threads, in memory, 55.3 MiB budget) it moves by 15 MiB across rounds (33.3–48.5 MiB footprint; review of PR #739)
