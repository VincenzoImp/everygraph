---
title: Every mutant of the ingest crate is caught or explained
milestone: F2 · Engine on every machine
labels: type:infra, area:ingest, P1, risk:low, size:M
---
**Goal.** Every mutant of `everygraph-ingest`, the identifier dictionary `ids/` included, is caught by a test or explained.

**Context.** {{#f0-07-ingest-ids}} kept the dictionary (ADR 0008, 2026-12-05). The audits of {{#f0-10-tests}} and {{#f1-29-verifier-and-resume-checks-tested}} left `ids/` out while its fate was open. `ids/` has 1,874 mutants (PR #620: build 432, dict 349, kind 234, mphf 193, scratch 169, table 161, dense 146, prefix 113, hash 59, mod 18) and an in-source `tests.rs` of 1,293 lines. A survivor in a reservation bound is judged by its direction: one that reserves less is memory outside the ledger, not a harmless loosening.

**Also here.** The crate's mutants outside `ids/`, merged from {{#f1-39-ingest-holds-what-it-plans}} on 2026-12-08: the missed mutants of the reporter issues #710 and #762, the rest of the nightly list (142 not run, 31 planned-figure survivors listed in PR #775), and the full run without `ids/` (4,097 mutants, about 19 h; PR #604 explains most of the earlier survivors, left by #610 and #611). The F1 close's whole-crate runs (`close-b-after`, `close-c-after` in the long-run queue) give the starting `missed.txt`.

**Design.** `tools/longrun.sh add mutants crate everygraph-ingest` on this host, at night (`docs/checks.md`). Property tests over every section offset and every release path, rather than one test per mutant (`CONTRIBUTING.md`, "Tests").

**Acceptance criteria**
- [ ] The `missed.txt` of `ids/` in the pull request; each survivor killed by a test or explained, and each reservation survivor says whether it reserves more or less
- [ ] The prefix index checks its front-coded `data` against the segment limit before it reserves it, as it does for the spans and the arena (on 32-bit targets keys with no shared prefix can pass 1 GiB; final check of PR #620), and a debug assertion ties the sizing pass to the encoding pass
- [ ] The survivors of ingest outside `ids/` (the missed mutants of #710 and #762, the rest of the nightly list and a full run without `ids/`) are in the pull request's `missed.txt`: each survivor that lowers a reservation killed by a test, each other killed or explained; the full run's time recorded against the mutants job's limit
- [ ] `ids/tests.rs` keeps only tests of private helpers; tests of public behaviour move to the crate's `tests/`

**Depends on** {{#f2-41-dictionary-leftovers}}, {{#f2-52-ingest-buffers-reserved}}
