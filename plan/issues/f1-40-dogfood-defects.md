---
title: What the F1 dogfood pass found wrong in the command line and the ingest report
milestone: F1 · Foundations
labels: type:feature, area:cli, P0, risk:low, size:M
---
**Goal.** The defects the dogfood pass of the F1 close found (2026-12-08, `origin/dev` 84051b6d) that a user meets in the first minutes are fixed before F1 closes. Each fix comes with a test that fails before it. The rest of the pass is boxes of F2 issues (listed below).

**Acceptance criteria**
- [x] `everygraph run` handles SIGINT and SIGTERM as `ingest` does: the stop block of ux-contract § 5.4 and exit 130 or 143 (C-7); today the process is killed with no output after the plan (PR #811: `a_run_stops_at_each_stage_with_its_block`, `an_interrupted_run_stops_cleanly_and_keeps_nothing`; a stop during the keep, checked by hand 6 of 6, has no reliable test: box of {{#f2-44-progress-and-stop-checks}})
- [x] A Parquet input is read by the Parquet reader (`everygraph_ingest::parquet`), on the command line and in Python; today it is read as text and its binary bytes are printed as "lines that are not valid rows" or as a header — PR #811: a Parquet file is no longer read as text; it is refused with `Unsupported` on both surfaces. Building from Parquet moved to the first box of {{#m2-06-parquet-reader}}
- [x] Each phase line of the ingest report shows that phase's own time, and the lines add up to about the total (today orkut prints "identifiers 0.8 ms" for 9.1 s, and friendster's lines sum to 205 s of 333 s) (PR #811: each phase from the end of the one before; on orkut .gz the phases sum to 11.3 s of 11.4 s)
- [x] `explain` of a plan that does not fit prints no "to run it: the same command with run in place of explain" line (PR #811: every operation one byte below its smallest budget)
- [x] No report suggests a command that does not exist: today every ingest ends with `next: everygraph map X.eg`, and `map` is an unknown command until F4 (PR #811: `next: everygraph info NAME.eg`, and the test runs it)
- [x] `export` says when it leaves property columns out (today it writes `source,target` only, byte-equal to `--topology-only`, without the notice that `--topology-only` prints), or exports them (PR #811: `Not exported: the edge columns …`)
- [x] A headerless input refused because a column was named says that the file has no header, and lists no false header made of the first data line; Python names a column by position with the same refusal, not a `TypeError` (PR #811)
- [x] `--help` of `run` says that weights are not read yet and the default is the edge count per pair; the command line and Python refuse or accept the same calls on a weighted graph (today Python `degrees()` refuses where `run degrees` runs) (PR #811: a sweep of the 7 operations on both surfaces)

**Moved to F2 from the same pass:** the scratch estimate of an ingest below the plain copy and the output estimate twice the result (box of {{#f2-06-ingest-product}}); an ingest admitted by its plan and refused at a checkpoint, and the reusable phases thrown away ({{#f2-41-dictionary-leftovers}}); weights read by operations ({{#f2-07-expose-kernels}}); the friction list ({{#f2-44-progress-and-stop-checks}}).

**Depends on** nothing.
