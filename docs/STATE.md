# State of the project

Read this first. It says where the project is now; it is not a journal. At the end of a
session, replace what is no longer true.

## Where we are (2026-12-01)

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

Development runs F0 and F1 with one agent per issue on separate parts of the code, and
`sccache` as the shared compiler cache:

- #541 `f1-18-registry-shape` (owns `operation.rs`, every `entry.rs`, the engine crate);
- #167 `m2-19-allocator-policy` (owns core memory, the page backend, the CLI's scope);
- #410 `f0-05-frontier-primitive` (owns the frontier driver and the kernel bodies);
- #532 `f3-05-refinement-out-of-core` (lab arms; runs in the background).

Done since the plan was published (2026-12-01): the six sources became three (#406), one
per-node array type (#407), the engine crate (#409) and the operation registry (#418),
the planner without its time model (#408), the `.eg` logical identity and result lineage
(#432), header blocks that survive two crashes (#519), the graph statistics (#422),
resumable ingest (#40), the oracle's certificates and relations (#192), the validation
matrix (#426) and its graphs (#24), the paired-round gate (#55), fault injection (#190),
fuzzing in CI (#191), the supply-chain checks (#441), the Leiden schedule (#454), the
selection model (#460), the chunked-hub no-go (#174), the lab cleanup (#414), the first
defects (part of #427) and the M1 records (#428).

Next once #541 merges: the result model (`f1-02`), the 2^27 lift (`f1-03`), planner v2
(`f1-07`), the CLI and Python from the registry (`f1-08`, `f1-14`).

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
- A Windows-only lint broke `main` after a merge (#524 → #542): the PR's own CI had not run the Windows platform job on its last commit. Check that every platform job ran on the head commit before merging a PR that touches the platform crates.
- Removing a worktree before its pull request merges forces a re-creation when the PR then conflicts; remove worktrees only after the merge.
- After a burst of merges, `board.py sync` was skipped, so `plan/closed.json` went stale and `check_adrs.py` passed when it should have failed (sweep of 2026-12-01). Run `board.py sync` after every merge, before the next one, and commit `closed.json` with it. Issue bodies cite items by name, not by line number, because lines move.

A lesson that becomes a rule moves to CLAUDE.md and leaves this list.

- A window script that runs official suites back to back is refused from the second suite
  on: the first suite's own load trips the idle gate. Wait for the 1-minute load to fall
  between suites, and take `rc=$?` before any `$(…)` in the log line.
- Resume after a usage limit in two waves: the critical path and reviews first, then
  experiments and long research.
- Send the findings of both reviews of a pull request to its author in one message.
- After each merge that closes an issue, run `board.py sync` and
  `docs/tools/check_adrs.py` in the same push.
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
