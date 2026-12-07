# State of the project

Read this first. It says where the project is now; it is not a journal: what was merged
is in `git log`. Replace what is no longer true, in at most one commit per tick.

## Where we are (2026-12-07, evening)

- **Repository** `VincenzoImp/everygraph` (public). `dev` is the fast default branch:
  every product merge goes through `tools/merge.sh N…` (the heads squashed on the tip of
  `dev`, `tools/gate.sh merge` on the result, then the merges). Hosted CI runs every job on
  pushes to `dev`, one run at a time, nothing cancelled. `main` is the verified branch:
  `tools/promote.sh` moves it to the newest `dev` commit with a green run. A red job opens
  an issue "CI: <job> failed"; its fix says `Closes #N`.
- **Process:** `docs/research/process-review-2026-12/directive.md` (the owner's review of
  2026-12-05). Done: parts A, B, C, G and the plan items of E. Left: D (`tools/start.sh`
  with crate and lock records; splits of the hot files), F (one test binary per crate,
  test tiers, one fixture crate), the generalisation register (E), H (`plan/status.py`;
  the coordinator restarts inside the repository).
- **Plan** in waves: `python3 plan/next.py` lists the ready issues of F1, F2 and the chain
  heads; issues labelled `later` are frozen until their milestone's close; ideas go to
  `plan/LATER.md`.
- **Rules:** `CLAUDE.md` (coordinator), `docs/WORKER.md` (what a brief cites),
  `CONTRIBUTING.md`, `.claude/agents/`. Models: Opus medium or high by task; Fable for
  critical reviews and design, sparingly.

## In flight

- `main` follows the newest green `dev` run (all platforms green on 2d2b5acb). Reporter
  issues open: #710, #762 (missed mutants: the long-run queue), #769 (the input is fixed by
  PR #775; closed by hand after a green fuzz run).
- F1's code lanes are merged: planner (#669 parts 1–3 and leftovers: PRs #760, #761,
  #772, #785), ingest (#711 slices 1–6 and its engine side: PRs #759, #775, #780, #788),
  CLI and text (PR #777; #701, #424, #425 closed), gate speed (PR #784: lanes and a merge
  tier). Their open boxes are follow-ups, previews and long runs.
- In flight: the workspace's test and lint hygiene (one lane: #332 one test binary per
  crate and one tier switch, #166 one lint configuration, #427's small defects).
- Long-run queue (`/home/tux/graphlab/scratch/longrun/results.txt`): nightly sizes green on
  dev (27 min); local fuzzing found two defects in 30 minutes (fixed in PR #788) and runs
  the other targets in rotation; mutants wait until no lane needs the gate.
- Next: #666 (nightly no-OOM green on `main`), then the F1 close (#429): the Fable
  retrospective, then one reorganization of code, tests, CI, process, agentic setup and
  work area, from the evidence collected in #429 and the memory note on the F1 close.
- Process (CLAUDE.md § 4): local first; checks matched to the phase (tests of what changed;
  a light merge gate on batches; slow checks in the long-run queue at any hour; the
  strict set at milestone closes); one review round, only must-fixes before merge; fixes
  back to the author; one lane per pull request; the speed regulated by open defects.

## Waiting on the owner's hands

- Accounts with 2FA on PyPI, crates.io and npm, and trusted publishers, at the first
  release (the names are reserved as 0.0.0 placeholders).
- Domains, a GitHub organization, the npm scope `@everygraph`, a trademark professional
  (#122).
- REPORT § 10: multi-socket servers for a day, a run script on the owner's laptop, a slow
  drive, the colour rule of the map (preview first), RAPL access, a second release-rights
  holder (D-20).

## Lessons that still change behaviour

- Review after merge finds real defects every time: each finding gets a follow-up pull
  request or an issue the same hour.
- A red scheduled or `dev` run is a defect, never the normal state: its fix starts the
  same hour.
- A planner bound that drops is checked against the run's reservation, stage by stage, on
  a graph larger than the block slack.
- A golden transcript or a test text written on Linux can hold figures of the platform
  (read mode, page size, thread count, the system's error texts): write it from inputs
  that do not depend on the platform.
- Two stacked pull requests do not merge in one batch: merge the first, merge `dev` into
  the second, then merge it.
- A push with `-q` hides a rejected push: check `git status` after every push.
- Before a shared measurement (44 GB, 32 threads) runs beside workers' gates, wait for a
  quiet window: three gates and a large run drove the load to 150.
- Remove a worktree only after its pull request is merged and the merge verified.
- Cite items in issues by name, not by line number.
- A pull request body writes a closing keyword only at the start of a line, for its own
  issue: a quoted example closed #669 (PR #767; `merge.sh` reads line starts after #768).
- `cmd | grep -q` under `pipefail` can be false on a large output (SIGPIPE): the oracle
  was skipped once in a merge (fixed by PR #764).
- Every workflow's reporter issues are checked each tick, not only CI's: the mutants run
  was red for two days unseen.
- A squash merge's body names only the pull request's own closing keyword.
- A subagent names a proposed issue file `<prefix>-xx-<slug>.md`; the coordinator gives
  it its number. Agents edit no plan file.
- Resume after a usage limit in two waves: the critical path and reviews first.
- A window script of official suites waits for the load to fall between suites.
- Screen trademark registers before proposing a name; measure palettes and contrast and
  the configuration that ships; use the owner's OpenAlex key from
  `~/.config/openalex/key`.
