---
title: Mutation audit of the identifier dictionary
milestone: F2 · Engine on every machine
labels: type:infra, area:ingest, P1, risk:low, size:M
---
**Goal.** Every mutant of `crates/everygraph-ingest/src/ids/` is caught by a test or explained.

**Context.** {{#f0-07-ingest-ids}} kept the dictionary (ADR 0008, 2026-12-05). The audits of {{#f0-10-tests}} and {{#f1-29-verifier-and-resume-checks-tested}} left `ids/` out while its fate was open. `ids/` has 1,874 mutants (PR #620: build 432, dict 349, kind 234, mphf 193, scratch 169, table 161, dense 146, prefix 113, hash 59, mod 18) and an in-source `tests.rs` of 1,293 lines. A survivor in a reservation bound is judged by its direction: one that reserves less is memory outside the ledger, not a harmless loosening.

**Also here.** The full mutant run of ingest that {{#f1-29-verifier-and-resume-checks-tested}} started (GitHub run 47537954389, 40 shards) was cancelled when PR #629 merged, because it held every runner of the repository: this issue runs it again at night, at most 6 shards at a time, and reads its `missed.txt` outside `ids/`, each survivor killed or explained (PR #604 explains most of ingest's).

**Design.** `gh workflow run mutants.yml -f package=everygraph-ingest -f shards=16`, filtered to `ids/`. Property tests over every section offset and every release path, rather than one test per mutant (`docs/WORKER.md` § 3, "Few strong tests").

**Acceptance criteria**
- [ ] The `missed.txt` of `ids/` in the pull request; each survivor killed by a test or explained, and each reservation survivor says whether it reserves more or less
- [ ] The prefix index checks its front-coded `data` against the segment limit before it reserves it, as it does for the spans and the arena (on 32-bit targets keys with no shared prefix can pass 1 GiB; final check of PR #620), and a debug assertion ties the sizing pass to the encoding pass
- [ ] The survivors of ingest outside `ids/` (a new run) are killed or explained in the pull request
- [ ] `ids/tests.rs` keeps only tests of private helpers; tests of public behaviour move to the crate's `tests/`

**Depends on** {{#f0-07-ingest-ids}}, {{#f1-39-ingest-holds-what-it-plans}}, {{#f2-41-dictionary-leftovers}}, {{#f2-23-dictionary-read-errors}}
