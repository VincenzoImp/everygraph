---
title: What the F1 dogfood pass found wrong in the command line and the ingest report
milestone: F1 · Foundations
labels: type:feature, area:cli, P0, risk:low, size:M
---
**Goal.** The defects the dogfood pass of the F1 close found (2026-12-08, `origin/dev` 84051b6d) that a user meets in the first minutes are fixed before F1 closes. Each fix comes with a test that fails before it. The rest of the pass is boxes of F2 issues (listed below).

**Acceptance criteria**
- [ ] `everygraph run` handles SIGINT and SIGTERM as `ingest` does: the stop block of ux-contract § 5.4 and exit 130 or 143 (C-7); today the process is killed with no output after the plan
- [ ] A Parquet input is read by the Parquet reader (`everygraph_ingest::parquet`), on the command line and in Python; today it is read as text and its binary bytes are printed as "lines that are not valid rows" or as a header
- [ ] Each phase line of the ingest report shows that phase's own time, and the lines add up to about the total (today orkut prints "identifiers 0.8 ms" for 9.1 s, and friendster's lines sum to 205 s of 333 s)
- [ ] `explain` of a plan that does not fit prints no "to run it: the same command with run in place of explain" line
- [ ] No report suggests a command that does not exist: today every ingest ends with `next: everygraph map X.eg`, and `map` is an unknown command until F4
- [ ] `export` says when it leaves property columns out (today it writes `source,target` only, byte-equal to `--topology-only`, without the notice that `--topology-only` prints), or exports them
- [ ] A headerless input refused because a column was named says that the file has no header, and lists no false header made of the first data line; Python names a column by position with the same refusal, not a `TypeError`
- [ ] `--help` of `run` says that weights are not read yet and the default is the edge count per pair; the command line and Python refuse or accept the same calls on a weighted graph (today Python `degrees()` refuses where `run degrees` runs)

**Moved to F2 from the same pass:** the scratch estimate of an ingest below the plain copy and the output estimate twice the result (box of {{#f2-06-ingest-product}}); an ingest admitted by its plan and refused at a checkpoint, and the reusable phases thrown away ({{#f2-41-dictionary-leftovers}}); weights read by operations ({{#f2-07-expose-kernels}}); the friction list ({{#f2-44-progress-and-stop-checks}}).

**Depends on** nothing.
