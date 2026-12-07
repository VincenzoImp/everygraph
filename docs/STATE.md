# State of the project

Read this first. It says where the project is now; it is not a journal: what was merged
is in `git log`. Replace what is no longer true, in at most one commit per tick.

## Where we are (2026-12-07)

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

- `main` follows the newest green `dev` run. Reporter issues open: #710 and #762 (missed mutants; owners in #711 and #669).
- F1, engine lane: #669 parts 1–2 merged (PRs #760, #761); part 3 is PR #772 (one lane
  PR, by Fable): its review asked for three must-fixes and six smaller ones, at work with
  its author, beside the nightly sizes and the engine's mutants on this host.
- F1, ingest lane: #711 slices 1–4 merged; the rest of #711 (with the text fuzz crash
  #769 and the full mutant run of ingest) is one lane PR at work, by Fable.
- Early F1-close work on free crates: every kernel against a reference on random graphs
  and the full mutant run of format (#429); the gate's wall time (#332); the matrix
  report's paired regret and the slow-drive shape (#525, F2, bench only).
- Missed mutants of the nightly run (#710, #762): core, format, kernels and community done
  (PR #766); ingest and engine are boxes of #711 and #669.
- F2 data: a weighted OSM road graph, the WDC host graph and an OpenAlex citation graph
  are registered (PR #765).
- Plan integrity: an issue closes only with no open box (PR #767: `merge.sh` refuses,
  `publish.py` fails). The 22 closed F1 issues were audited (108 boxes met, 8 moved);
  107 older closed issues with 637 open boxes are being audited.
- Process (owner, 2026-12-07): fixes go back to their author; one lane per pull request;
  Fable for the F1 critical lanes until #669 and #711 close. Measured so far: a check of
  fixes by Opus high took 8–17 minutes and 130–140 k tokens.
- Left in F1 after the two lanes: #700's approved forms in the host, #607's and #701's
  last boxes, #425's `degrees` rows, #666; then #332 → #166 → #429.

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
