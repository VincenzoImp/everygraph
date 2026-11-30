# State of the project

Read this first. It says where the project is now; it is not a journal. At the end of a
session, replace what is no longer true.

## Where we are (2026-11-30)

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

- **Plan integration** on the branch `plan/integration`: the rewritten issues, ADRs,
  DESIGN, specifications, ROADMAP, README and user documents. PRs #391–#396 are merged
  into this branch and close when it merges. The branch changes `docs/spec/`, so it
  reaches `main` through a pull request. Before it merges, the owner asked for a full
  review round of the plan and the repository; its fixes land on this branch.
- **Batch C** of the review's experiments (`rs-06-review-batch-c`: generality on web, road
  and synthetic graphs, 4 threads and a slow drive; r3 E1 Leiden schedule; Icebug). Its
  results fill REPORT § 5.2 and decide `f3-02-leiden-schedule`.
- **Next:** merge the plan, publish it (`plan/publish.py`), close the superseded issues
  and the old milestones on GitHub, sync the board. Then development by priority from F0
  and F1, with parallel agents on separate parts of the code.

## Waiting on the owner's hands

- **Accounts with 2FA** on PyPI, crates.io and npm, and trusted publishers, at the first
  release. The names are reserved as 0.0.0 placeholders.
- **Domains, a GitHub organization and the npm scope** `@everygraph` (#122).
- **A trademark and patent professional** (#122): advisable before the first release, not
  a blocker.
- **REPORT § 10:** renting multi-socket servers for a day (NUMA, many cores); a run script
  on the owner's laptop; a slow drive on this host; the colour rule of the map (preview
  first); branch protection; RAPL access; a second release-rights holder (D-20); deleting
  the two stale `lab-m1-*` branches.

## Lessons that still change behaviour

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
