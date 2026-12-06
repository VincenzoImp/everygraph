# State of the project

Read this first. It says where the project is now; it is not a journal: what was merged
is in `git log`. Replace what is no longer true, in at most one commit per tick.

## Where we are (2026-12-06)

- **Repository** `VincenzoImp/everygraph` (public). `dev` is the fast default branch:
  every product merge goes through `tools/merge.sh N…` (the heads squashed on the tip of
  `dev`, `tools/gate.sh full` on the result, then the merges). Hosted CI runs every job on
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

- `main` is at 5f4494b7. The nightly no-OOM job (#657): the failures of 2026-12-03 to
  2026-12-05 ran on an old commit; the next scheduled run is the first on a current one.
- Slice 7 of the planner (#668): parts 1 and 2 merged (#689, #704). Left: part 3 (the
  documents) and the boxes the reviews of #704 added (reservations before the cut from
  the read, the transposition's cut as a second checkpoint).
- #706 `f2-40-frontier-per-level-cost` (next slice of #670): review fixes in; a check of
  them runs. Accepted trade-off: 0.76x at 16 threads, 1.05-1.08x at 1 thread (a box).
- `tools/merge.sh` adds the oracle job when a batch changes a crate (#708).
- Left for the coordinator's window: the Friendster map run of #182, and the monitor's
  replay of the tracer's Leiden-16G case (#566; the permission check refused it to a
  worker; the owner decides).
- Next, by chain: part 3 of slice 7 and its boxes, then f1-36; the streams chain from
  f2-16; f2-07 (registry entries for built kernels).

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
- Remove a worktree only after its pull request is merged and the merge verified.
- Cite items in issues by name, not by line number.
- A squash merge's body names only the pull request's own closing keyword.
- A subagent names a proposed issue file `<prefix>-xx-<slug>.md`; the coordinator gives
  it its number. Agents edit no plan file.
- Resume after a usage limit in two waves: the critical path and reviews first.
- A window script of official suites waits for the load to fall between suites.
- Screen trademark registers before proposing a name; measure palettes and contrast and
  the configuration that ships; use the owner's OpenAlex key from
  `~/.config/openalex/key`.
