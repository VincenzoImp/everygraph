---
title: An admitted ingest never fails before or after its cut: the build holds what its plan counts
milestone: F1 · Foundations
labels: type:feature, area:ingest, P0, risk:high, size:L
---
**Goal.** Every budget the ingest plan admits or names completes, on every input: no refusal with the build's own message, no memory outside the ledger. Split out of {{#f1-35-ingest-planner}}, whose parts 1 and 2 (PRs #689, #704) put the build through the planner and made its cut the checkpoint.

**Context**
- The reviews of PR #704 swept random inputs at the admitted least: 29 of 240 were refused before the cut with the build's own message (id dictionary distinct keys, its write buffers, item counts), because the reservations before the cut are planned from a sample. The dictionary's working set is planned at a 2 MiB estimate.
- With an in-adjacency (the default for a directed graph), the transposition's cut is not planned: 4 of 41 budgets just above the least failed at "spill buffers". The refusal there names no exact budget (`design/DECISIONS.md`, rows of 2026-12-06).
- PR #707 found a 1 MiB buffer in `for_each_record_chunk` taken from the pages with no reservation; it hides behind the process reserve until the branch `f1-33-process-reserve` lands.
- Folded in on 2026-12-06, because they change the same reservations: {{#f1-20-ingest-many-threads-in-budget}} (closed into this issue), the remainder of {{#m3-28-ingest-first-pass}}, the first box of {{#f2-41-dictionary-leftovers}} and the `seal` box of {{#f2-38-verify-hash-buffers-reserved}}. The f1-20 case: the ptwiki clickstream with a header, repeated 4 times (338 MB of text identifiers, `$EVERYGRAPH_DATA/wiki-clickstream-ptwiki-2024-01/`), `everygraph ingest big.tsv --weight n -m B -t 16` under `MemoryMax=B`.

**Acceptance criteria**

*Slice 1* (PR #715): the dictionary's working set has a model and its read buffer is reserved.
- [ ] `for_each_record_chunk` (`ids/build.rs`, called from `Dictionary::open_sections`) reserves its buffer, sized `min(1 MiB, section length)`; then `"id dictionary"` leaves memtest's `INGEST_PHASES` (PR #707)
- [ ] The reservations before the cut are planned from the read, not a sample: at the admitted least a build is never refused before its cut with its own message (a random sweep found 29 of 240 inputs: id dictionary distinct keys, its write buffers, item counts; and 4,000,000 rows on 4 threads at 48.5 MB, text blocks in flight), and the dictionary's working set has a model, not the 2 MiB estimate (review of PR 704)

*Slice 2* (E1; ingest, engine `planner/build.rs`, memtest): every box that changes a planned figure. Until E0 of {{#f1-36-planner-v2-leftovers}} lands, no other pull request that changes a planned figure runs beside it.
- [x] The transposition's cut (in-adjacency of a directed graph) is a second checkpoint (PR #740): its smallest budget is exact and works, and the claim is lowered there (PR 704: 4 of 41 budgets just above the least failed at "spill buffers")
- [ ] The plan's smallest budget counts the per-node state that is known only after the read (the index builder, the bucket of the longest list, the spill buffers of many rounds), or the build checks at the end of `identifiers` with the real counts and refuses there with the smallest budget. On the f1-20 case the plan names 34.3, 74.7 and 236.2 MB at 1, 4 and 16 threads; the smallest budgets that finished are 174.5, 180.3 and 238.9 MB (exploratory, PR #576; from f1-20)
- [ ] A directed graph whose longest in-list is far longer than its longest out-list is not refused after the out-adjacency is written: the out pass's counting pass counts the in-degrees (4 bytes a node), and the out cut checks the in pass's largest bucket and graph identity. Under `--duplicates collapse` or `sum` these counts are an upper bound, so the check does not refuse what the in pass would fit. On the f1-20 case with `--directed --source curr --target prev -t 4`, budgets of 120 to 180 MB are refused with "needs 139 MB for the largest bucket of lists" after 72 MiB of output (exploratory, PR #576; from f1-20)
- [ ] The build compares the budget with its plan's least (`build/needs.rs`, `Plan::admit`) before its first read and refuses below it with `InsufficientBudget`: a test at half the least refuses before reading the input, and memtest's ingest entries pass with `refuses_late: false` (from m3-28)
- [ ] A build's plan counts the column-digest phase of `seal` before any work: at most `2 × layout + 8192 × width + 1040` bytes per column (PR #644; from f2-38)
- [ ] `everygraph ingest --threads N` uses at most N threads, as its help says: when the budget cannot hold one block in flight per thread, the plan chooses fewer threads instead of refusing and suggesting `--threads 1` (found in PR #576; moved from {{#f1-08-cli-planner}}, 2026-12-06).
- [ ] After the rows are given back at the cut, the build cuts again in the room the plan counted, or a test pins plan and layout equal on that path (`lists.rs::fill_lists`, review round 2 of PR 704)
- [ ] The dictionary's Phase B guess (`ids/scratch.rs::in_rounds`, `sampled × 1024 × (100 + 2 · average key)`) refuses no build that fits: the 600-key case (keys up to 64 KiB) runs at the smallest budget its plan names (64 MiB or less), and a property test over key lengths and sample sparsity finds no build refused at a budget its plan accepts (from f2-41)
- [ ] A compressed input is sampled before its plain copy (`Sample::of`), so its plan has `sampled` figures and `MODEL_COMPRESSION_RATIO` / `MODEL_LINE_BYTES` go (`crates/everygraph-cli/src/plan.rs`; review of PR #712); `Sample` says explicitly when it is a model's guess
- [ ] The P-15 exceptions (b) and (c) of the 2026-12-06 row go: a way forward of a build refused before any work completes, or reaches the cut and is refused there with a budget that works (a property test over random inputs, text and integer ids, single and multi-block, directed with and without in-adjacency)
- [ ] The f1-20 case at the smallest budget the plan names, at 16 threads: it finishes, or it is refused before any work with the smallest budget (from f1-20)
- [ ] Test names and docs say what they check, not which review found it (`the_reviewed_builds_complete_where_they_went_wrong` and others); `Cut::needs` drops its "# Panics: Never" heading
- [ ] A bitmap across several blocks is planned up to `bitmap_limit`: today the plan sizes it from block 0, while the build holds the segments of every block read before the bitmap ends (block 0 of 87,000 rows `2i 2i+1` in 1 MiB blocks, then 3,000 rows `0 k*65536` inside 8 MiB of `5 7`: refused before the cut at "id dictionary dense bitmap", 35,135,488 B; review round 2 of PR #715)
- [ ] The phase-C share bound holds for any key set: when a unit goes over its 4-sigma bound, the build retries with the next seed instead of failing (150,000 rows over text ids chosen so every key falls in unit 0: refused before the cut at "id dictionary distinct keys"; review round 2 of PR #715)
- [ ] The property tests (`memtest/tests/builds.rs` `reaches_its_cut`, engine `a_build_is_decided_at_its_cut_with_the_exact_smallest_budget`) accept only "bytes needed for" refusals of the named holders of the two tracked exceptions; with an in-adjacency the graph is compared to an unlimited build; `first_cut` fails on a refusal before the cut at the admitted least instead of stepping past it (review round 2 of PR #715)
- [ ] `BuildStage::before_cut` has no reader since PR #712: deleted; `Sample` says explicitly when its figures are a model's guess

*Slice 3* (ingest, core pages, io, memtest; no engine): it can run beside {{#f1-36-planner-v2-leftovers}}.
- [ ] After the `for_each_record_chunk` box of slice 1, the branch `f1-33-process-reserve` lands (`PROCESS_ITSELF` left out of the untracked ledger, so `untracked_peak_bytes` sees heap below the process reserve; test `everygraph-memtest/tests/reserve.rs`), and the CLI test `the_smallest_budget_holds_the_open_graph_and_the_printed_rows` is green: the about 100 KB left after the 1 MiB is found, or the slack is set from the allocator's resolution (PR #707, criterion 3 of {{#f1-33-nightly-no-oom-green}})
- [ ] `verify` inside `Graph::open` runs on the call's thread pool, not rayon's global registry of one thread per core (about 267 kB outside the ledger in the CLI test `the_smallest_budget_holds_the_open_graph_and_the_printed_rows`; found by PR #715), so the `f1-33-process-reserve` box can land without a larger slack
- [ ] `TextKeys`' per-block tallies (problems included) are reserved for the whole first pass (from m3-28)
- [ ] The ingest entries leave memtest's `KNOWN` (`crates/everygraph-memtest/src/ops.rs`: the entry for every ingest with `INGEST_BOUND`, and `WIDE_INGEST` and `DIRECTED_INGESTS[1]` with `WIDE_INGEST_UNTRACKED`): `cargo test -p everygraph-memtest --test no_oom` passes with `KNOWN` empty, and the `untracked` check of `tests/cgroup.rs` applies to them again (from f1-20 and m3-28)

*Each slice*
- [ ] Tier-2 review (memory accounting)
- [ ] memtest's timing waits: `tests/monitor.rs`'s `until` gets a deadline that only catches a hang (120 s; the "within two steps" check counts steps, not time), and the `probe.rs` warm-up goes from 1 s to 60 s (PR #729 left them because memtest was held)
- [ ] The ingest's sample before any reservation (`Sample::of` parsing block 0, about 15 MiB at 2^20 sparse text ids since PR #715) is reserved or freed before the build, or named in memtest's `Known::untracked` with this issue; the `INGEST_BOUND` comment ("about 1 MiB before any reservation") corrected (diagnosis of run 47673675906)
- The disk checks of P-5 for the build: moved to {{#f2-06-ingest-product}} (2026-12-06)

**Depends on** {{#f1-01-engine-registry}}, {{#f1-04-source-seal}}
