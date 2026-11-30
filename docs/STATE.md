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
  specs, ROADMAP, README and user documents (PRs #391–#396 merged into it). Before it is
  published and development resumes, the owner asked for a full review round: an
  independent reader checks the whole plan and repository, the coordinator fixes what it
  finds, and a second check confirms nothing broke.
- **Batch C** of the review's experiments (generality on web, road and synthetic graphs,
  4 threads and a slow drive; r3 E1 Leiden schedule; Icebug): its results fill REPORT § 5.2
  and decide `f3-02-leiden-schedule`.
- **Next:** publish the plan, close the superseded issues and the old milestones, sync the
  board, then development by priority from F0 and F1 with parallel agents on separate
  parts of the code.

## Waiting on the owner's hands

- **Accounts with 2FA** on PyPI, crates.io and npm, and trusted publishers, at the first
  release. The names are reserved as 0.0.0 placeholders.
- **Domains, a GitHub organization and the npm scope** `@everygraph` (#122).
- **A trademark and patent professional** (#122, m8-10): advisable before the first
  release, not a blocker.
- **REPORT § 10:** renting multi-socket servers for a day (NUMA, many cores); a probe run on
  the owner's laptop; a slow drive on this host; the colour rule of the map (preview first);
  branch protection; RAPL access; a second release-rights holder (D-20); deleting the two
  stale `lab-m1-*` branches.

## Lessons that still change behaviour
- Constants fitted on one graph and one host were off 4–7.8× elsewhere, and a storage kind guessed from a device name moved one estimate 23× on a CI runner (review of 2026-12, E3 and the runner probe). Measure during the run; validate on the matrix.
- During the review, agents that only read still disturbed experiment runs, and two agents committed in the main checkout. Every agent works in its own worktree, even for reading and writing documents (2026-11-30).
- Subagents cannot write some Markdown files (the harness refused REPORT.md); they return the text and the coordinator commits it (2026-11-30).
- The OpenAlex budget without a key (about 1,000 requests a day) is shared by IP; use the owner's key in `~/.config/openalex/key`, never printed (2026-11-30).
- Read-only agents disturb an official window: the sweep's sub-agents ran greps during the window of 2026-11-27, and the harness marked 7 components-kcore rows disturbed. During a window, run only work bound by the network (2026-11-27).
- Never commit in the main checkout during a window: the next official run records the new revision (2026-11-27).
- A CI agent force-pushed its own branch once, before its pull request existed. The rule is no force-push at all, on any branch (2026-11-27).
- A window script that runs official suites back to back is refused from the second suite on: the first suite's own load trips the idle gate. Wait for the 1-minute load to fall between suites, and take `rc=$?` before any `$(…)` in the log line (2026-11-27).
- A nested `Cargo.lock` that builds workspace crates goes stale when a workspace crate gains a dependency (#288 → the reference driver); CI now checks every nested lock outside `lab/` (#318).

Lessons that became rules are in CLAUDE.md and are not repeated here.

- Screen trademark registers (USPTO through TSDR, TMview) before proposing any name. The
  name was chosen from package registries only, and an application for it had been filed a
  week earlier.
- Measure palettes and contrast; a palette chosen by eye failed for colour-blind readers.
  Typeset user-facing text before calling it done: text that looked fine in Markdown broke
  when typeset.
- Measure the configuration that ships. The first headline numbers were taken on
  uncompressed arrays while the default storage is compressed.
- Experiment reports overstate in predictable places: a check that cannot fail counted as
  evidence, a memory peak given to the wrong phase. Keep the independent review for lab
  pull requests whose numbers reach FINDINGS.
- Review rounds in series are the main slowdown on product pull requests. Send the
  findings of both reviews to the author in one message, and skip a further round when no
  must-fix touches correctness.
- Each agent builds cold in its own worktree (24 worktrees held 149 GB, 10–28 GB of
  `target/` each) with no shared compiler cache; load reached 77 with eleven agents that
  ran `cargo`. Build efficiency is being measured.
- Load-sensitive tests (heap and retention bounds, file locks; #230) failed on four pull
  requests in one day, and each cost a CI rerun.
- When every stream waits on CI or review at once, the machine is idle. Keep a queue of
  ready experiments (M1 issues that need no merge) to start when the load drops.
- Runs on `main` shared one CI concurrency group, so GitHub cancelled every pending run when a newer merge queued: most merged commits were never tested on `main` (fixed in PR #262). After the dev profile changed (#256), caches were cold and an advisory mutants shard hit its job limit and showed red.
- About twelve Opus and Fable agents at once (eight research agents, four implementers, reviewers and a synthesis) used up the account's 5-hour usage window at about 12:00, and every agent stopped for 20 minutes. Usage, not only CPU, limits parallelism. Resume in priority order and stagger: the critical path and reviews first, experiments and long research later.
- 12:42 sweep skipped on purpose: the Fable coherence pass (PRs #252, #253) went over the plan, rules and documents two hours earlier, and the usage window is the scarce resource. A sweep repeats only after a stretch of merges large enough to drift.
- Closing #57 and #21 made `check_adrs.py` fail on every open pull request, because ADRs and DESIGN still named them as holding open work. Rule: after each merge that closes an issue, the coordinator runs `board.py sync` and `docs/tools/check_adrs.py` and re-points the citations in the same push.
- Parallel authors picked the same next issue number (m3-25 to m3-28 three times, m8-12 twice). Rule: a subagent names a proposed issue file `mN-xx-<slug>.md`, and the coordinator gives it its number before the merge.
- Two pull requests green alone broke `main` together: #270 removed `FileSink::into_file` and #239 added an example that called it (fixed in #276). CI on each push to `main` (#262) caught it within the hour. Before merging a PR that removes or renames a public item, grep the other open PRs for it.
- 26 polling loops (`until grep …; do sleep …; done`) outlived the agents that started them, some for two days, waiting on files that would never change. Each self-check now lists our `sleep` loops with their parent's age and working directory (`ps -u tux`, `/proc/PID/cwd`) and stops, by PID, those whose agent has finished. Agents bound every wait loop with a count or a timeout.
- The 5-hour usage window ran out again at about 17:00, with 10–12 agents active since 12:20. The machine stood idle for 30 minutes (load 0). Keep about 6 agents at once and use medium effort where the table allows; resume in two waves (critical path and reviews first, then the rest).
- Wait loops of the form `until ! pgrep -f "<pattern>"` never end: the loop's own command line contains the pattern. Nine such loops of one agent ran for 2–3 hours. Agents wait on a recorded PID or a `done` line, with a bound (in the implementer brief).
- #46 and #45 closed on merge although their PRs said `Part of`: an earlier commit message said `Closes #N`, and the squash merge kept it. After merging a `Part of` PR, the coordinator checks the issue is still open and reopens it if not.
- Main's test job was red for about 90 minutes after #288: the map reader check found a partial `node_modules` in `target/`, which the Rust cache prunes (fixed in #306). The merges after #288 did not check main's run. Tools that install into `target/` check the installed version, not only that a directory exists.
- Four pull requests changed the edge-map `Source` trait at once (#291 prefix decode, #303 cache, #307 `list_prefix`, #315 views), and two designed prefix decode twice. A shared core interface now has one owning stream at a time (CLAUDE.md § 6).
- #46 closed a second time from PR #303's squash message: a squash lists every commit of the branch, including main's commits merged into it, so #254's `Closes #46` came along. The coordinator now merges with an explicit body (`gh pr merge --squash --body …`) that names only the PR's own closing keyword.

