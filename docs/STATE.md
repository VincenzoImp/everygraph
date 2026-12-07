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

- `main` follows the newest green `dev` run; no reporter issue open.
- F1, engine lane: E0b done (PRs #753, #755: the engine writes no text; the host draws
  every word). #669 part 1 merged (PR #760, written and reviewed by Fable); part 2 (fault
  injection at every reservation, two calls in one process, corrupt `.stats`, event order,
  P-9 in Python) in development, by Fable.
- F1, ingest lane: #711 slices 1–3 merged (#715, #740, #744, #754); slice 4 (PR #759, the
  dense set as Roaring-style containers, by Fable) has three review must-fixes at work
  (an OOM kill on the re-read path, a macOS mutex allocating outside the ledger, thread
  contention on one container).
- Left in F1 after the two lanes: #700's approved forms in the host, #607's and #701's
  last boxes, #425's `degrees` rows, #666; then #332 → #166 → #429.
- Trial of Fable as implementer (owner, 2026-12-06): #760 passed its first review with no
  must-fix; #759 had three.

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
