# State of the project

Read this first. It says where the project is now; it is not a journal. At the end of a
session, replace what is no longer true.

## Where we are (2026-11-30)

- **The repository** is public (`VincenzoImp/everygraph`). The board is
  `users/VincenzoImp/projects/7`. Every commit is signed off; the DCO check runs on every
  pull request.
- **The review of 2026-12 is done.** `docs/research/review-2026-12/REPORT.md` holds the
  audit, the state of the art, the experiments, the target architecture and the releases;
  `plan-diff.md`, `matrix.md`, `register.md` and `coherence.md` sit beside it. The owner
  approved its direction on 2026-11-30, with these decisions: every graph and every machine
  (no constant from one host or a few graphs; the validation matrix, ADR 0030); a planner
  that follows production practice (exact memory, the obvious choice, adaptation from rates
  measured during the run; no probe, no profile, no predicted seconds; ADR 0031); no
  numeric targets; existing code reworked to the new design first (F0); production systems
  first, papers second.
- **The plan** is `plan/issues/*.md` in the milestones F0 rework, F1 foundations, F2 engine
  on every machine, F3 communities, F4 map, F5 packages and 0.1 launch, G Graphalytics
  (beside 0.1), 0.2, the 0.x threads and Research. M0–M9 are history. The order of work is
  in `docs/ROADMAP.md`; `python3 plan/next.py` lists what is ready.
- **The product** so far: the `.eg` container, the compressed adjacency and the property
  columns; the I/O layer and the memory accountant; ingest with the identifier dictionary;
  the edge-map framework with PageRank, BFS, SSSP, weak and strong components, core numbers
  and degrees; the planner; production Leiden and the map hierarchy; the `.egmap` file;
  point queries and filtered views; the command line (without the planner) and a first
  slice of the Python package. Nothing is released. Known defects and cliffs are in
  `docs/research/review-2026-12/audit/` and the F0/F1 issues.
- **CI** runs on GitHub-hosted runners only; rules in CONTRIBUTING.md.
- **Decisions in force** are in `docs/DESIGN.md` and `docs/adr/` (amended by the review:
  0002, 0003, 0004, 0011–0014, 0016, 0019–0022, 0026, 0028, 0029; new 0030–0034); user-facing
  choices in `design/DECISIONS.md`. Promise 2's wording and two public claims were narrowed
  (REPORT § 10 #6, ADR 0011).

## In flight

- **Plan integration** on the branch `plan/integration`: the rewritten issues, ADRs, DESIGN,
  specs, ROADMAP, README and user documents. The work of PRs #391–#396 is merged into this
  branch; those PRs close when it merges. The branch changes `docs/spec/`, so it reaches
  `main` through a pull request. Before it is published and development resumes, the
  owner asked for a full review round: an independent reader checked the whole plan and
  repository, the coordinator fixed what it found, and a second check confirms nothing
  broke.
- **Batch C** of the review's experiments (`rs-06-review-batch-c`: generality on web, road
  and synthetic graphs, 4 threads and a slow drive; r3 E1 Leiden schedule; Icebug): its
  results fill REPORT § 5.2 and decide `f3-02-leiden-schedule`.
- **Next:** publish the plan, close the superseded issues and the old milestones, sync the
  board, then development by priority from F0 and F1 with parallel agents on separate
  parts of the code.

## Waiting on the owner's hands

- **Accounts with 2FA** on PyPI, crates.io and npm, and trusted publishers, at the first
  release. The names are reserved as 0.0.0 placeholders.
- **Domains, a GitHub organization and the npm scope** `@everygraph` (#122).
- **A trademark and patent professional** (#122, m8-10): advisable before the first
  release, not a blocker.
- **REPORT § 10:** renting multi-socket servers for a day (NUMA, many cores); a run script
  on the owner's laptop; a slow drive on this host; the colour rule of the map (preview
  first); branch protection; RAPL access; a second release-rights holder (D-20); deleting
  the two stale `lab-m1-*` branches.

## Lessons that still change behaviour

Lessons that became rules are in CLAUDE.md and are not repeated here.

- Every agent works in its own worktree, also for reading and writing documents: agents
  that only read disturbed experiment runs and official windows, and two agents committed
  in the main checkout. During an official window, run only work bound by the network, and
  never commit in the main checkout (the next official run records the new revision).
- A window script that runs official suites back to back is refused from the second suite
  on: the first suite's own load trips the idle gate. Wait for the 1-minute load to fall
  between suites, and take `rc=$?` before any `$(…)` in the log line.
- Usage, not only CPU, limits parallelism: about twelve Opus and Fable agents at once used
  up the 5-hour usage window twice in one day. Keep about six agents at once, use medium
  effort where CLAUDE.md § 6 allows, and resume in two waves (critical path and reviews
  first, then experiments and long research).
- Keep a queue of ready work that needs no merge (experiments, documents), to start when
  every stream waits on CI or review.
- Send the findings of both reviews of a pull request to its author in one message.
- After each merge that closes an issue, run `board.py sync` and `docs/tools/check_adrs.py`
  and re-point every citation of the closed issue in the same push.
- A subagent names a proposed issue file `<prefix>-xx-<slug>.md`; the coordinator gives it
  its number before the merge (parallel authors picked the same number three times).
- Before merging a pull request that removes or renames a public item, grep the other open
  pull requests for it (two green pull requests broke `main` together).
- A squash merge lists every commit of the branch, so an old `Closes #N` closes the issue.
  Merge with an explicit body (`gh pr merge --squash --body …`) that names only the pull
  request's own closing keyword, and after a `Part of` merge check the issue is still open.
- Every wait loop has a bound (a count or a timeout) and waits on a recorded PID or a
  `done` line, never on `pgrep -f`, whose own command line matches the pattern. Each
  self-check lists our `sleep` loops and stops, by PID, those whose agent has finished.
- Screen trademark registers (USPTO through TSDR, TMview) before proposing any name.
- Measure palettes and contrast, and typeset user-facing text before calling it done.
- Measure the configuration that ships.
- The OpenAlex budget without a key is shared by IP; use the owner's key in
  `~/.config/openalex/key`, never printed.
