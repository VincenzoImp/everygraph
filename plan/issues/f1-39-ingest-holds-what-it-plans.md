---
title: An admitted ingest never fails before or after its cut: the build holds what its plan counts
milestone: F1 · Foundations
labels: type:feature, area:ingest, P0, risk:high, size:M
---
**Goal.** Every budget the ingest plan admits or names completes, on every input: no refusal with the build's own message, no memory outside the ledger. Split out of {{#f1-35-ingest-planner}}, whose parts 1 and 2 (PRs #689, #704) put the build through the planner and made its cut the checkpoint.

**Context**
- The reviews of PR #704 swept random inputs at the admitted least: 29 of 240 were refused before the cut with the build's own message (id dictionary distinct keys, its write buffers, item counts), because the reservations before the cut are planned from a sample. The dictionary's working set is planned at a 2 MiB estimate.
- With an in-adjacency (the default for a directed graph), the transposition's cut is not planned: 4 of 41 budgets just above the least failed at "spill buffers". The refusal there names no exact budget (`design/DECISIONS.md`, rows of 2026-12-06).
- PR #707 found a 1 MiB buffer in `for_each_record_chunk` taken from the pages with no reservation; it hides behind the process reserve until the branch `f1-33-process-reserve` lands.

**Acceptance criteria**
- [ ] `for_each_record_chunk` (`ids/build.rs`, called from `Dictionary::open_sections`) reserves its buffer, sized `min(1 MiB, section length)`; then `"id dictionary"` leaves memtest's `INGEST_PHASES` (PR #707)
- [ ] Then the branch `f1-33-process-reserve` lands (`PROCESS_ITSELF` left out of the untracked ledger, so `untracked_peak_bytes` sees heap below the process reserve; test `everygraph-memtest/tests/reserve.rs`), and the CLI test `the_smallest_budget_holds_the_open_graph_and_the_printed_rows` is green: the about 100 KB left after the 1 MiB is found, or the slack is set from the allocator's resolution (PR #707, criterion 3 of {{#f1-33-nightly-no-oom-green}})
- [ ] The reservations before the cut are planned from the read, not a sample: at the admitted least a build is never refused before its cut with its own message (a random sweep found 29 of 240 inputs: id dictionary distinct keys, its write buffers, item counts; and 4,000,000 rows on 4 threads at 48.5 MB, text blocks in flight), and the dictionary's working set has a model, not the 2 MiB estimate (review of PR 704)
- [ ] The transposition's cut (in-adjacency of a directed graph) is a second checkpoint: its smallest budget is exact and works, and the claim is lowered there (PR 704: 4 of 41 budgets just above the least failed at "spill buffers")
- [ ] After the rows are given back at the cut, the build cuts again in the room the plan counted, or a test pins plan and layout equal on that path (`lists.rs::fill_lists`, review round 2 of PR 704)
- [ ] Test names and docs say what they check, not which review found it (`the_reviewed_builds_complete_where_they_went_wrong` and others); `Cut::needs` drops its "# Panics: Never" heading
- [ ] The P-15 exceptions (b) and (c) of the 2026-12-06 row go: a way forward of a build refused before any work completes, or reaches the cut and is refused there with a budget that works (a property test over random inputs, text and integer ids, single and multi-block, directed with and without in-adjacency)
- [ ] Tier-2 review (memory accounting)

**Depends on** {{#f1-01-engine-registry}}, {{#f1-04-source-seal}}
