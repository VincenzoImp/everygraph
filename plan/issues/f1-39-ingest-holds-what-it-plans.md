---
title: An admitted ingest never fails before or after its cut: the build holds what its plan counts
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P0, risk:high, size:L
---
**Goal.** Every budget the ingest plan admits or names completes, on every input: no refusal with the build's own message, no memory outside the ledger. Split out of {{#f1-35-ingest-planner}}, whose parts 1 and 2 (PRs #689, #704) put the build through the planner and made its cut the checkpoint.

**Context**
- The reviews of PR #704 swept random inputs at the admitted least: 29 of 240 were refused before the cut with the build's own message (id dictionary distinct keys, its write buffers, item counts), because the reservations before the cut are planned from a sample. The dictionary's working set is planned at a 2 MiB estimate.
- With an in-adjacency (the default for a directed graph), the transposition's cut is not planned: 4 of 41 budgets just above the least failed at "spill buffers". The refusal there names no exact budget (`design/DECISIONS.md`, rows of 2026-12-06).
- PR #707 found a 1 MiB buffer in `for_each_record_chunk` taken from the pages with no reservation; it hides behind the process reserve until the branch `f1-33-process-reserve` lands.
- Folded in on 2026-12-06, because they change the same reservations: {{#f1-20-ingest-many-threads-in-budget}} (closed into this issue), the remainder of {{#m3-28-ingest-first-pass}}, the first box of {{#f2-41-dictionary-leftovers}} and the `seal` box of {{#f2-38-verify-hash-buffers-reserved}}. The f1-20 case: the ptwiki clickstream with a header, repeated 4 times (338 MB of text identifiers, `$EVERYGRAPH_DATA/wiki-clickstream-ptwiki-2024-01/`), `everygraph ingest big.tsv --weight n -m B -t 16` under `MemoryMax=B`.

**Acceptance criteria.** What was open on 2026-12-08 moved to F2 (`87465c446a1a:plan/f1-close-plan.md` § D): the late refusals to {{#f2-41-dictionary-leftovers}}, the reservations to {{#f2-52-ingest-buffers-reserved}}, the mutants to {{#f1-30-ids-mutation-audit}}, the budget's accuracy to {{#f2-47-identifier-sketch-per-bin}}, the sample of a compressed input and the one-thread speed to {{#f2-06-ingest-product}}.

*Slice 1* (PR #715): the dictionary's working set has a model and its read buffer is reserved.
- [x] `for_each_record_chunk` (`ids/build.rs`, called from `Dictionary::open_sections`) reserves its buffer, sized `min(1 MiB, section length)`; then `"id dictionary"` leaves memtest's `INGEST_PHASES` (PR #707)
- [x] The reservations before the cut are planned from the read, not a sample: at the admitted least a build is never refused before its cut with its own message (a random sweep found 29 of 240 inputs: id dictionary distinct keys, its write buffers, item counts; and 4,000,000 rows on 4 threads at 48.5 MB, text blocks in flight), and the dictionary's working set has a model, not the 2 MiB estimate (review of PR 704)

*Slice 2*, every box that changes a planned figure:
- [x] The transposition's cut (in-adjacency of a directed graph) is a second checkpoint (PR #740): its smallest budget is exact and works, and the claim is lowered there (PR 704: 4 of 41 budgets just above the least failed at "spill buffers")
- The per-node state known only after the read: moved to {{#f2-41-dictionary-leftovers}} (2026-12-08)
- The in-list band after the out-adjacency: moved to {{#f2-41-dictionary-leftovers}} (2026-12-08)
- [x] The build compares the budget with its plan's least (`build/needs.rs`, `Plan::admit`) before its first read and refuses below it with `InsufficientBudget`: a test at half the least refuses before reading the input, and memtest's ingest entries pass with `refuses_late: false` (from m3-28) (PR #788: `Progress::admit` before the first read)
- [x] A build's plan counts the column-digest phase of `seal` before any work: at most `2 × layout + 8192 × width + 1040` bytes per column (PR #644; from f2-38) (PR #788)
- [x] `everygraph ingest --threads N` uses at most N threads, as its help says: when the budget cannot hold one block in flight per thread, the plan chooses fewer threads instead of refusing and suggesting `--threads 1` (found in PR #576; moved from {{#f1-08-cli-planner}}, 2026-12-06). (PR #788: the threads fall to the most that fit; checkpoint ways name them)
- The cut after the rows are given back: moved to {{#f2-41-dictionary-leftovers}} (2026-12-08)
- [x] The dictionary's Phase B guess (`ids/scratch.rs::in_rounds`, `sampled × 1024 × (100 + 2 · average key)`) refuses no build that fits: the 600-key case (keys up to 64 KiB) runs at the smallest budget its plan names (64 MiB or less), and a property test over key lengths and sample sparsity finds no build refused at a budget its plan accepts (from f2-41) (PR #775: the cause was `Table::grow`'s arena growth)
- A compressed input's sample: moved to {{#f2-06-ingest-product}} (2026-12-08)
- [x] The P-15 exceptions (b) and (c) of the 2026-12-06 row go: a way forward of a build refused before any work completes, or reaches the cut and is refused there with a budget that works (a property test over random inputs, text and integer ids, single and multi-block, directed with and without in-adjacency)
- The f1-20 case at its smallest budget: moved to {{#f2-41-dictionary-leftovers}} (2026-12-08)
- [x] Test names and docs say what they check, not which review found it (`the_reviewed_builds_complete_where_they_went_wrong` and others); `Cut::needs` drops its "# Panics: Never" heading
- [x] A bitmap across several blocks never fails a build before its cut: its set takes what its identifiers give (containers), the plan counts the first block's before the read, and a budget that does not hold it is refused once the identifiers are read, with a budget that holds it (PR #759)
- [x] The phase-C share bound holds for any key set: when a unit goes over its 4-sigma bound, the build retries with the next seed instead of failing (150,000 rows over text ids chosen so every key falls in unit 0: refused before the cut at "id dictionary distinct keys"; review round 2 of PR #715)
- [x] The property tests (`memtest/tests/builds.rs` `reaches_its_cut`, engine `a_build_is_decided_at_its_cut_with_the_exact_smallest_budget`) accept only "bytes needed for" refusals of the named holders of the two tracked exceptions; with an in-adjacency the graph is compared to an unlimited build; `first_cut` fails on a refusal before the cut at the admitted least instead of stepping past it (review round 2 of PR #715)
- [x] `BuildStage::before_cut` has no reader since PR #712: deleted; `Sample` says explicitly when its figures are a model's guess

*Slice 3* (ingest, core pages, io, memtest; no engine):
- [x] After the `for_each_record_chunk` box of slice 1, the branch `f1-33-process-reserve` lands (`PROCESS_ITSELF` left out of the untracked ledger, so `untracked_peak_bytes` sees heap below the process reserve; test `everygraph-memtest/tests/reserve.rs`), and the CLI test `the_smallest_budget_holds_the_open_graph_and_the_printed_rows` is green: the about 100 KB left after the 1 MiB is found, or the slack is set from the allocator's resolution (PR #707, criterion 3 of {{#f1-33-nightly-no-oom-green}})

- [x] `verify` inside `Graph::open` runs on the call's thread pool, not rayon's global registry of one thread per core (about 267 kB outside the ledger in the CLI test `the_smallest_budget_holds_the_open_graph_and_the_printed_rows`; found by PR #715), so the `f1-33-process-reserve` box can land without a larger slack
- [x] `TextKeys`' per-block tallies (problems included) are reserved for the whole first pass (from m3-28)
- [x] The ingest entries leave memtest's `KNOWN` (`crates/everygraph-memtest/src/ops.rs`: the entry for every ingest with `INGEST_BOUND`, and `WIDE_INGEST` and `DIRECTED_INGESTS[1]` with `WIDE_INGEST_UNTRACKED`): `cargo test -p everygraph-memtest --test no_oom` passes with `KNOWN` empty, and the `untracked` check of `tests/cgroup.rs` applies to them again (from f1-20 and m3-28) — PR #780: the ingest-crate causes are gone; `refuses_late` stays until admission before the first read (PR #788: `KNOWN` is empty)

*Each slice*
- [x] Tier-2 review (memory accounting) (PR #775)
- [x] memtest's timing waits: `tests/monitor.rs`'s `until` gets a deadline that only catches a hang (120 s; the "within two steps" check counts steps, not time), and the `probe.rs` warm-up goes from 1 s to 60 s (PR #729 left them because memtest was held)
- [x] The ingest's sample before any reservation (`Sample::of` parsing block 0, about 15 MiB at 2^20 sparse text ids since PR #715) is reserved or freed before the build, or named in memtest's `Known::untracked` with this issue; the `INGEST_BOUND` comment ("about 1 MiB before any reservation") corrected (diagnosis of run 47673675906)
- [x] `native::held` ("this file is the graph of this input, up to date") compares the build's parameters both ways, not only the given ones as a subset: today `ingest w.csv --weight value` then plain `ingest w.csv` says "up to date: opened" and keeps the weight column the user did not ask for (and the `--json` job id hashes the new parameters); Python's `eg.read` does the same; a `touch` with the same bytes is refused as another graph, which the contract should say (review of PR #743)
- [x] A text input whose first row is longer than about 64 KiB (one identifier of 65,536 B, or two of 60,000 B) builds: today it fails at any budget, also with no limit, with "not supported: the kind given does not fit the column" under `ids` kind Bytes (found in the review of round 3 of PR #744; check it on `dev`)
- [x] A text build in 64 KiB blocks holds no memory beyond its ledger from the first pass to the cut: today about 6.74 MB (about 17 B per row) on `dev` too (found by PR #754) (PR #775)
- [x] The CLI test `the_smallest_budget_holds_the_open_graph_and_the_printed_rows` holds in `--release` too (its slack is `LARGE_BLOCK × (threads + 1)` since PR #755; release untested): its slack becomes the allocator's counting resolution (`LARGE_BLOCK × (threads + 1)`), or the 133,344 B seen during `verify` in release is found (PR #754) (PR #788: passes in --release)
- [x] `TextReader::open` holds no sample outside the ledger when the first 64 KiB holds no two whole lines (today up to 2 × `max_line` = 2 MiB, more through `read_to_end` on gzip/zstd, plus the decompressor's 1 MiB; PR #754) (PR #775: `open_within`; its callers are the box below)
- `Sample::within` and `refuses_late`: moved to {{#f2-52-ingest-buffers-reserved}} (2026-12-08)
- The missed mutants of #710 and #762: moved to {{#f1-30-ids-mutation-audit}} (2026-12-08)
- The identifiers checkpoint exact for ranges: moved to {{#f2-47-identifier-sketch-per-bin}} (2026-12-08)
- [x] One thread is not slower than before the containers on dense identifiers from 0 (1.11 on 20,000,000 identifiers, one more load of the table of groups): a flat table of 65,536 entries, or another way, measured (review of PR #759) (PR #775: 1.04; the rest is the box below)
- [x] A worker beyond the base that is still reading its chunk after `give_room` keeps its state (6 KiB at the most) inside a reservation (review of PR #759) (PR #775)
- [x] The settled set is never larger than the flat table it replaced: the place of a range in its group in cells of 8 B (16 B, not 32 B; today 540,672 B more at 2^32 identifiers), and the tables of bitmaps not counted while the input is read where a safe way to free them exists (PR #759) (PR #775)
- `Collected::sure`: moved to {{#f2-47-identifier-sketch-per-bin}} (2026-12-08)
- The full mutant run without `ids/`: moved to {{#f1-30-ids-mutation-audit}} (2026-12-08)
- [x] The crash the nightly fuzz of the `text` target found (reporter issue #769, a 155-byte zstd input) is fixed with a test that fails before, and the input joins the text corpus (PR #775)
- `open_within`: moved to {{#f2-52-ingest-buffers-reserved}} (2026-12-08)
- The rest of the nightly list of ingest mutants: moved to {{#f1-30-ids-mutation-audit}} (2026-12-08)
- [x] A zstd source reserves the window of every frame it streams, not only the first (`text/decompress.rs`, `reading_bytes`/`first_window`): a small first frame then a frame of a larger window holds up to 48 MB beyond the ledger; a two-frame case in the layout-sample heap test. Must before product callers move to `open_within` (review of PR #775) (PR #780)
- [x] `Collector::give_room` cannot stall on a nested `par` inside `read_chunk` or on a pool larger than the threads: do not count rooms held by the waiting thread, or document the stall (review of PR #775) (PR #780: the rooms of waiting threads are not waited for; `waits_ended`)
- [x] `GZIP_DECODER` covers a gzip header with long FEXTRA, FNAME and FCOMMENT fields (178 kB beyond the ledger today) (review of PR #775) (PR #780)
- [x] `first_window` checks the zstd magic, so bytes that are not a frame give `Damaged`, not a budget refusal (review of PR #775) (PR #780: the frame walk checks each magic)
- [x] A text header of very many columns is held inside a reservation (tens of MB for 500,000 one-byte columns today); `DenseBits::settle` frees each block before its bytes are released, as its doc says (review of PR #775) (PR #780: 35.5 MB → 54 B; the `Layout` names are the box below)
- One thread on dense identifiers: moved to {{#f2-06-ingest-product}} (2026-12-08)
- `Layout` header names: moved to {{#f2-52-ingest-buffers-reserved}} (2026-12-08)
- [x] The zstd frame walk stops a frame once it has what the sample needs (`out + least >= upto` and `most >= window`), instead of reading every frame to its end; one large frame is not walked twice per open (review of PR #780) (PR #788)
- [x] A test where the first thread out of `give_room` keeps its workers until the other returns, so the stall `Pool::waits_ended` prevents is covered (check of PR #780) (PR #788)
- Under a container limit, `--memory` equal to the limit: moved to {{#f2-58-default-budget-holds}} (2026-12-08)
- The disk checks of P-5 for the build: moved to {{#f2-06-ingest-product}} (2026-12-06)

**Depends on** {{#f1-01-engine-registry}}, {{#f1-04-source-seal}}
