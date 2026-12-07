---
title: The nightly no-OOM job passes on main
milestone: F2 · Engine on every machine
labels: type:feature, area:foundations, P0, risk:medium, size:M
---
**Goal.** The job "no-OOM, nightly sizes" is green on `main`: each failure is fixed, or is a known exception that names its open issue.

**Context.** PR #606 removed the kills and gave the cgroup matrix its tracked exceptions. Two other tests of the job still fail (dispatch run 47552707595 on the branch of PR #639, which held `main` up to about 18:00 UTC of 2026-12-05; the same in run 47551025027 and in a local run of PR #652):
- `a_long_search_finds_no_graph_where_untracked_heap_grows`: the dictionary 34.7 B per node ({{#f2-12-dictionary-untracked-heap}}), hops/mapped 1.4 B per node, leiden/streamed 2.4 B per node, bfs/streamed 1.06, wcc/streamed 1.03, against the suite's limit of 1.0 B per node.
- `untracked_heap_does_not_grow_at_nightly_sizes`: "ingest no longer holds untracked heap that grows … remove it from `ops::KNOWN`". The entry is stale; it also carries the cgroup bound and `refuses_late`, now {{#f1-39-ingest-holds-what-it-plans}}'s.

A run by hand on a branch opens no issue, so nothing tracked these.

**Also here** (found while fixing PR #654): in the command line `untracked_peak_bytes` is always net of the process reservation (`PROCESS_RESERVE`, 16 MiB): `process_ledger` reserves it and `Budget::book` counts it in the ledger the measure reads, so heap outside the ledger below about 16 MiB reads as 0. The figure must count the reserve as what it is (room for what the ledger does not track), not as tracked memory, or the no-OOM checks of the command line cannot see a small miss.

**Design.** For each figure above the limit: find the allocation (the counting allocator names the purpose), reserve it or fix its release, or, when its fix belongs to an open issue ({{#f2-12-dictionary-untracked-heap}}), give the test a known exception that names the issue, as the cgroup matrix has. Split the stale ingest entry: remove the untracked part the test no longer needs, keep what {{#f1-39-ingest-holds-what-it-plans}} still tracks.

**Acceptance criteria** (figures by PRs #676 and #690, the counting test by #678, the stale entry by #677 and #707; the scheduled failures of 2026-12-03 to 2026-12-05 ran on the old commit f7542e1f)
- [x] Each figure of the long search above 1.0 B per node has its cause, and is fixed or is a known exception with its issue
- [x] The stale part of the ingest `KNOWN` entry is removed
- [ ] `untracked_peak_bytes` of a command-line run (built on the branch `f1-33-process-reserve`; it waits for the dictionary's chunk buffer to be reserved, the first two boxes of {{#f1-39-ingest-holds-what-it-plans}}) sees heap outside the ledger below the process reserve: a test allocates 1 MiB outside the ledger and finds it
- [x] `everygraph-memtest --test counting every_block_is_counted_and_each_phase_keeps_its_untracked_bytes` is deterministic: it failed once under load ("live 1900, expected 1000", 900 bytes from another thread of the process while it measured; found on PR #654) and passes alone; the measure starts once every thread of the test runs, as PR #652 did for the ledger test, proven by 1,000 runs under load
- [x] A run of the job on `main` is green, linked here; the pull request that makes it green closes #657 ("CI: no-OOM, nightly sizes failed") — the scheduled run now runs on `dev` and `main` follows green `dev`: run 47838660624 (2026-12-07, "no-OOM, nightly sizes" green), and the nightly sizes green on this host at 361a1291 (27 min)
- [x] `everygraph-memtest --test no_oom untracked_heap_does_not_grow_with_the_graph` passes 50 runs of 50 with every core busy (PR #637 paired the figures and ran 20 of 20; left by #588) — 50 of 50 at f3797895, 16 runs at once on 32 threads, each counted only on "1 passed" (long-run queue, 2026-12-08)

**Depends on** {{#f1-32-releases-after-frees}}, {{#f1-39-ingest-holds-what-it-plans}}
