---
title: An ingest its plan admits completes: no refusal after the plan, at any cut
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P0, risk:high, size:M
---
**Goal.** Every budget the ingest plan admits or names completes, on every input: the build is never refused at a checkpoint or a cut after the plan said it fits. The first ingest work of F2: {{#m2-06-parquet-reader}} changes the same build code after it.

**Context**
- {{#f1-39-ingest-holds-what-it-plans}} (PRs #689 to #788) put the build through the planner, made its cut the checkpoint and planned the reservations before the cut from the read. What it left open on 2026-12-08 is here (late refusals) and in {{#f2-52-ingest-buffers-reserved}} (buffers not yet reserved); the dictionary's leftovers of {{#f2-12-dictionary-untracked-heap}} are split the same way.
- The f1-20 case: the ptwiki clickstream with a header, repeated 4 times (338 MB of text identifiers, `$EVERYGRAPH_DATA/wiki-clickstream-ptwiki-2024-01/`), `everygraph ingest big.tsv --weight n -m B -t 16` under `MemoryMax=B`.
- The dogfood of the F1 close: friendster at 4 GB refused after 2 min 24 s (needs 4.4 GB); orkut at 300 MB (327 MB).

**Design.** Count in the plan what is known only after the read, or check at the end of `identifiers` with the real counts and refuse there with the smallest budget (`docs/ux-contract.md` P-22): never later. Memory accounting: one mechanism per pull request, each with a Tier-2 review.

**Acceptance criteria**
- The 600-key case and its property test over key lengths and sample sparsity: done in {{#f1-39-ingest-holds-what-it-plans}}
- [ ] The plan's smallest budget counts the per-node state that is known only after the read (the index builder, the bucket of the longest list, the spill buffers of many rounds), or the build checks at the end of `identifiers` with the real counts and refuses there with the smallest budget. On the f1-20 case the plan names 34.3, 74.7 and 236.2 MB at 1, 4 and 16 threads; the smallest budgets that finished are 174.5, 180.3 and 238.9 MB (exploratory, PR #576; from f1-20) — f1-20 at 16 threads (PR #788): the plan names 233.6 MB, the identifiers checkpoint 238.6 MB, the cut 252.7 MB exact, which completes
- [ ] A directed graph whose longest in-list is far longer than its longest out-list is not refused after the out-adjacency is written: the out pass's counting pass counts the in-degrees (4 bytes a node), and the out cut checks the in pass's largest bucket and graph identity. Under `--duplicates collapse` or `sum` these counts are an upper bound, so the check does not refuse what the in pass would fit. On the f1-20 case with `--directed --source curr --target prev -t 4`, budgets of 120 to 180 MB are refused with "needs 139 MB for the largest bucket of lists" after 72 MiB of output (exploratory, PR #576; from f1-20) — PR #788 counts in-degrees and checks the in pass's longest list at the out cut (22.7 MB → 59.17 MB named, 59.20 MB exact); a band of 22.6 KB is still refused after the out-adjacency is written
- [x] After the rows are given back at the cut, the build cuts again in the room the plan counted, or a test pins plan and layout equal on that path (`lists.rs::fill_lists`, review round 2 of PR 704) — done: PR #947: met by dev's code: `lists.rs::fill_lists` cuts again after `MappedRows::GiveBack` and a `debug_assert_eq!` (on in the test profile) pins the layout's holders to the checkpoint's plan; seed: the recut replaced by `let _ = kept;` fails `build::the_cut_counts_what_the_ledger_held_before_it` (`tools`: the seed applied, `cargo nextest run -p everygraph-ingest -E 'test(/build/)'`, 1 of 63 failed).
- [ ] The f1-20 case at the smallest budget the plan names, at 16 threads: it finishes, or it is refused before any work with the smallest budget (from f1-20)
- [ ] `ingest` plans with the ids kind it builds with: the command line sets the kind only when it builds, Python when it plans (PR #804)
- [ ] An ingest admitted by its plan is not refused at a checkpoint (friendster at 4 GB: refused after 2 min 24 s, needs 4.4 GB; orkut at 300 MB: 327 MB); until then a refusal keeps the phases a rerun can reuse (C-8, R-3) instead of deleting the 32 GB plain copy (dogfood of the F1 close)

**Depends on** nothing.
