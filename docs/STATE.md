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

- `main` follows the newest green `dev` run. The nightly no-OOM job (#657) waits for its
  first night on a current commit.
- The plan was audited on 2026-12-06 (staleness of F1/F2; coverage of every promise; a
  Fable review of the order). F1's order, from that review:
  - Engine lane, serial (engine, lock planner): E0 the engine tests split and decoupled
    from other crates' figures (first box of #669) → E1 #711 slice 2 (every box that
    changes a planned figure) → E2 #669 in three PRs (Fable review on the first).
  - Beside it, no engine: #711 slice 3 → #666 (green nightly, closes #657).
  - CLI lane, serial (cli, lock cli-output): #607 → #701 → #425 → #700's forms.
  - Beside everything: #573 (macOS cells, F1's exit).
  - Close window: #332 → #166 → #429.
- Open: #740 (#711 slice 2a: the transposition's cut as a second checkpoint; Fable review
  approved with three fixes at work), #739 (#573: macOS cells judged by their footprint;
  the Windows job race fixed and a green run on four machines before merge), #741 (closes
  #738, a macOS test with too tight a window; merging). The rest of #711 slice 2 (the
  identifiers checkpoint, the bitmap across blocks, `--threads N`) comes after #740.
- Next in F2, only where F1 does not touch: #721, #566's matrix boxes, #54 boxes 1, 4, 7,
  8, #82 in a gap of the py crate, f2-40's boxes after #717 and E0.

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
- A squash merge's body names only the pull request's own closing keyword.
- A subagent names a proposed issue file `<prefix>-xx-<slug>.md`; the coordinator gives
  it its number. Agents edit no plan file.
- Resume after a usage limit in two waves: the critical path and reviews first.
- A window script of official suites waits for the load to fall between suites.
- Screen trademark registers before proposing a name; measure palettes and contrast and
  the configuration that ships; use the owner's OpenAlex key from
  `~/.config/openalex/key`.
