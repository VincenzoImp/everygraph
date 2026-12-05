# State of the project

Read this first. It says where the project is now; it is not a journal. At the end of a
session, replace what is no longer true.

## Where we are (2026-12-05)

- **The repository** is public (`VincenzoImp/everygraph`). The board is
  `users/VincenzoImp/projects/7`. Every commit is signed off; the DCO check runs on every
  pull request. CI runs on GitHub-hosted runners only.
- **The direction** is the review of 2026-12 (`docs/research/review-2026-12/REPORT.md`),
  which the owner approved on 2026-11-30: every graph and every machine (the validation
  matrix, ADR 0030); a planner that follows production practice (ADR 0031); no numeric
  targets; existing code reworked to the new design first (F0); production systems first,
  papers second. CLAUDE.md states these as rules.
- **The plan** is `plan/issues/*.md` in the milestones F0 rework, F1 foundations, F2 engine
  on every machine, F3 communities, F4 map, F5 packages and 0.1 launch, G Graphalytics
  (beside 0.1), 0.2, the 0.x threads and Research. The order of work is in
  `docs/ROADMAP.md`; `python3 plan/next.py` lists what is ready. An issue file that starts
  with "Closed by the review of 2026-12" is closed; its GitHub issue closes when the plan
  is published.
- **The product** so far: the `.eg` container, the compressed adjacency and the property
  columns; the I/O layer and the memory accountant; ingest with the identifier dictionary;
  the edge-map framework with PageRank, BFS, SSSP, weak and strong components, core numbers
  and degrees; the planner; Leiden and the map hierarchy; the `.egmap` file; point queries
  and filtered views; the command line (without the planner) and a first slice of the
  Python package. Nothing is released. Known defects are in
  `docs/research/review-2026-12/audit/` and the F0 and F1 issues.
- **Decisions in force** are in `docs/DESIGN.md` and `docs/adr/`; user-facing choices in
  `design/DECISIONS.md`.

## In flight

F0 is closed (epic #405). F1 is under way; the owner asked for speed: merge on
`tools/ci_local.sh` and the review, without waiting for GitHub; fix `main` forward; CI on
`main` checks only the newest commit (#628); at most about 6 agents compile at once on
this host; a mutant run on GitHub takes at most 6 shards.

Merged on 2026-12-05: #606, #614, #615, #616, #620 (#412: the dictionary stays, ADR 0008
amended), #622 (PR CI split), #625 (planner slice 2; ADR 0031 step 2 amended), #627,
#628, #629 (verifier and resume tests), #630 (int64 identifiers), #634 (a failed
scheduled run opens an issue; matrix known list), #636 (a stopped read keeps what its
stop names; the two flaky tests made deterministic), #637 (reservations checked against
the counting allocator; four under-reservations of format fixed; reviewed after merge).

- Planner v2 (#424): slices 1–5 merged (#647 admission: one atomic grant, three bands;
  ADR 0031 amended again: the lower band edge is what the run holds until its
  checkpoint). Post-merge reviews: slice 3's fixes in a follow-up PR, slice 5's review
  running. Slice 6 (explain): the preview for the owner is being prepared. Slice 7
  (ingest through the same planner): next, Fable high;
- #425 `f1-08-cli-planner` (the CLI from the registry, through plan and admit): in
  development;
- #645 `f1-32-releases-after-frees` (early releases the counting allocator found in
  ingest, kernels, community): in development;
- follow-ups of post-merge reviews in development: Parquet (#643's three must-fixes);
- F2 beside F1: f2-04 + f2-05 (BFS parents, kernel gaps), f2-25 (buckets at 16 threads).

Merged since: #635 (measured rates), #638 + #646 (triangles; Friendster count equals
SNAP's), #639, #642, #643 (Parquet reader, first slice), #644, #647.

**The owner's process review (2026-12-05) is the plan of the process work:**
`docs/research/process-review-2026-12/directive.md`. It overrides CLAUDE.md § 2 "Merging",
§ 4 (`ci-ok` before a merge), § 5 (the DESIGN.md row in the same pull request), § 6
(`ci_local.sh` before every push) and the `board.py` steps; each pull request of its § 3
replaces the lines it makes false. Applied as a side lane beside the feature work, in
the order of its § 4: `tools/gate.sh`, `tools/merge.sh`, `tools/promote.sh` and the
versioned hooks first; then the workflow change (hosted CI on pushes to `main` only,
nothing cancelled); then the branch `stable` at the last commit with a green full run.
Until `merge.sh` exists the coordinator merges a batch by hand the same way: the heads
squashed on the tip of `main` in the kept merge worktree (`/home/tux/graphlab/merge-wt`),
`tools/ci_local.sh` on the result, then the merges in order. A full run by hand on
`main` is in progress: 47560539853 (the last finished full run on `main` was 804ee04a,
14:51 UTC). The sweep of 2026-12-05 is merged (#653).

Red on `main` now, each with its owner: the planner test
`a_stream_reads_direct_only_when_the_page_cache_can_neither_keep_nor_hold_the_edges`
on macOS and Windows since #625 (the follow-up of slice 5 fixes it); the nightly no-OOM
job (two tests: `f1-33-nightly-no-oom-green`). Review findings that live only in a pull
request until their follow-up merges: #647's (M1, S1–S4, N1–N6: branch
`f1-07-planner-v2-s5-review`). Waiting to merge as one batch: #651 (Parquet review
fixes), #652 (f1-32).

Next: f1-25,
f1-27, f1-30 (mutants at night), f1-31, m2-18, m3-34. Check the first complete GitHub run
of the new CI layout (#622) and the first nightly with the issue reporter (#634).

Done since the plan was published (2026-12-01): the six sources became three (#406), one
per-node array type (#407), the engine crate (#409) and the operation registry (#418),
the registry's shape (#541), the planner without its time model (#408), the `.eg` logical
identity and result lineage (#432), the result model (#419), header blocks that survive
two crashes (#519), the graph statistics (#422), the frontier primitive (#410), resumable
ingest (#40), the oracle's certificates and relations (#192), the validation matrix
(#426) and its graphs (#24), the paired-round gate (#55), fault injection (#190), fuzzing
in CI (#191), the supply-chain checks (#441), the Leiden schedule (#454), the selection
model (#460), the chunked-hub no-go (#174), the lab cleanup (#414), the M1 records
(#428), the drift checks (#552), the block cache deleted (#411), bench inputs from the
product (#507), the first result hints (part of #449), the process-wide budget (#167),
the audit defects (#427), the 2^27 lift (#420), Leiden in the registry (part of #453),
SSSP's one-thread speed (#553), Python from the registry (#431), ingest's untracked
memory (#565), the sealed source with read modes (#421) and the local CI rule (#577).

Also ready: the ledger reclaim (`f1-13`). Delete `$EVERYGRAPH_DATA/csr/` except `uk-2005`
once the planner tests read `export/` (`f1-07`).

## Waiting on the owner's hands

- **Accounts with 2FA** on PyPI, crates.io and npm, and trusted publishers, at the first
  release. The names are reserved as 0.0.0 placeholders.
- **Domains, a GitHub organization and the npm scope** `@everygraph` (#122).
- **A trademark and patent professional** (#122): advisable before the first release, not
  a blocker.
- **REPORT § 10:** renting multi-socket servers for a day (NUMA, many cores); a run script
  on the owner's laptop; a slow drive on this host; the colour rule of the map (preview
  first); branch protection; RAPL access; a second release-rights holder (D-20).

## Lessons that still change behaviour

- **A checkpoint after every batch of merges.** With `main` checking only its newest
  commit (#628) and merges every few minutes, no CI run of `main` completed for five
  hours on 2026-12-05 (the last was 804ee04a at 14:51 UTC; 22 product pull requests
  later, macOS, Windows, Miri and TSan had not run on the combined `main`). The rule:
  after a batch of merges, and at least every three hours of development, stop merging
  product code, dispatch a full run on `main` by hand (`gh workflow run ci.yml --ref
  main`: a run by hand is not cancelled by a push and includes the nightly sizes), run
  the workspace tests locally meanwhile, and merge again only when the run has been
  read and each red job has a fix or an issue.
- Review after merge finds real defects every time (nine in four reviews on
  2026-12-05): each finding gets a follow-up pull request or an issue the same hour, and
  a pull request that changes the bytes of a file on disk is reviewed before it merges.

- A red scheduled run is a defect, never the normal state: the nightly no-OOM job was red
  four nights and its fix sat on a local branch for three days while other pull requests
  merged (F0 retrospective, finding 1). Work that fixes a red `main` or nightly opens a
  draft pull request the same day; f1-26 makes failures open issues.
- A planner bound that drops must be checked against the run's reservation, stage by
  stage, on a graph larger than the block slack: #616's smaller plan was refused by the
  run it planned.

- Windows-only failures reached `main` twice (#524 → #542, #549): on pull requests the platforms job tested only core, io, format and ingest, not the CLI. It now covers the CLI too; check that every platform job ran on the head commit before merging.
- Removing a worktree before its pull request merges forces a re-creation when the PR then conflicts; remove worktrees only after the merge.
- After a burst of merges, `board.py sync` was skipped, so `plan/closed.json` went stale and `check_adrs.py` passed when it should have failed (sweep of 2026-12-01). Run `board.py sync` and `docs/tools/check_adrs.py` after every merge, before the next one, and commit `closed.json` with it. Issue bodies cite items by name, not by line number, because lines move.
- A window script that runs official suites back to back is refused from the second suite
  on: the first suite's own load trips the idle gate. Wait for the 1-minute load to fall
  between suites, and take `rc=$?` before any `$(…)` in the log line.
- Resume after a usage limit in two waves: the critical path and reviews first, then
  experiments and long research.
- Send the findings of both reviews of a pull request to its author in one message.
- A subagent names a proposed issue file `<prefix>-xx-<slug>.md`; the coordinator gives it
  its number before the merge (parallel authors picked the same number three times).
- Before merging a pull request that removes or renames a public item, grep the other open
  pull requests for it (two green pull requests broke `main` together).
- A squash merge lists every commit of the branch, so an old `Closes #N` closes the issue.
  Merge with an explicit body (`gh pr merge --squash --body …`) that names only the pull
  request's own closing keyword, and after a `Part of` merge check the issue is still open.
- Never wait on `pgrep -f`: its own command line matches the pattern. Each self-check
  lists our `sleep` loops and stops, by PID, those whose agent has finished.
- Screen trademark registers (USPTO through TSDR, TMview) before proposing any name.
- Measure palettes and contrast, and typeset user-facing text before calling it done.
- Measure the configuration that ships.
- The OpenAlex budget without a key is shared by IP; use the owner's key in
  `~/.config/openalex/key`, never printed.
- Speed is lost in correction rounds, not in writing code: most memory and format pull
  requests needed a second round for a must-fix on correctness (out-of-range reads,
  reservations not given back). Slice `risk:high` memory and format work into one
  mechanism per pull request, and ask authors for property tests over every offset and
  every release path before review (the common brief says so).
- Agents edit only their own issue file; changes to other plan files come back in the
  report and the coordinator commits them to `main` (shared plan files caused conflicts).
- Before starting an agent, compare the files it will touch with `gh pr diff --name-only`
  of the open pull requests.
- Effort trial of 2026-12-01: `risk:medium` work at Opus medium needed more review
  rounds (f1-14: 3 must-fixes) than at high (f3-01: 1; f1-03 and f2-22: 0). Keep Opus high
  for `risk:medium` and `risk:high` implementation, as CLAUDE.md § 6 says.

- From the sweep of 2026-12-01 (PR #571): a review starts only when the PR's CI is green;
  an author merges `main` once, after the last review, not after every merge; owners of
  a shared type (`Pages`, the planner tests) are sequenced. A new check starts in warn
  mode or is announced to the open PRs first (#554's rules turned two open PRs red). Plan
  commits to `main` pass the local pre-commit hook (`.git/hooks/pre-commit`: publish
  dry-run, `check_adrs.py`, `check_drift.py`); an unknown label reached `main` once.
- Escalation (CLAUDE.md § 6), 2026-12-01: PR #576 (`f1-20`) failed review twice on
  correctness (directed ingest killed by glibc retention; then a cut that charges one
  block with the whole graph's events, refusing at 700 MB what `main` runs). Its fix goes
  to Fable at high effort; the design question is pages for every large buffer versus a
  process-wide `mallopt` pin, which the CLI alone can apply.
- Decision of 2026-12-01 (ADR 0031 amended, PR #580, from the planner's design review by
  Fable, `docs/research/planner-review-2026-12/review.md`): admission in three bands with a
  checkpoint refusal; the ledger at allocation is the guarantee against OOM; holders by
  stage with `{least, most, elastic}`; one counted allocator in the CLI and Python
  (`f1-22`) instead of a `mallopt` pin; tight bounds (`f2-29`) moved into F1.
- ADR 0032 amended by PR #587 (planner slice 1b): a registry holder is `{least, most, elastic}`; `Bound` and the spillable kind are gone.
- Two PRs that both change what the CLI prints or what a run stores (golden transcripts, result sizes) can break `main` together though their texts merge cleanly (#594 + #596 changed a stored result by 0.1 kB). Re-run the CLI tests after merging `main` into the second one before merging it.
A lesson that becomes a rule moves to CLAUDE.md and leaves this list.
