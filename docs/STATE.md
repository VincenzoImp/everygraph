# State of the project

Read this first. It says where the project is now; it is not a journal: what was merged
is in `git log`. Replace what is no longer true, in at most one commit per tick.

## Where we are (2026-12-08)

- **Repository** `VincenzoImp/everygraph` (public). `dev` is the fast default branch;
  `main` is the verified branch (`CLAUDE.md` § 2).
- **Plan** in waves: `python3 plan/next.py` lists the ready issues of F1, F2 and the chain
  heads; issues labelled `later` are frozen until their milestone's close; ideas go to
  `plan/LATER.md`.
- **Rules:** `CLAUDE.md` (coordinator, and § 1 says where every other rule lives),
  `docs/WORKER.md` (workers), `CONTRIBUTING.md` (product and code), `docs/checks.md`
  (which check runs when), `.claude/agents/` (roles: implementer, reviewer, experimenter,
  sweeper).

## In flight

- F1's code lanes are merged; F1 is in its close (#429), by `plan/f1-close-plan.md` (the
  Fable retrospective of 2026-12-08). #711, #669, #700, #607, #666 moved to F2; f1-40
  holds the defects of the dogfood pass that a user meets first.
- Close lanes merged: B0 baseline, N names, W work area, T1 local checks, T2 hosted CI
  (jobs call the gate's lanes; Miri and TSan on a push only when the core or `unsafe`
  code changed), D1 (heap tests count their own threads), C1–C6 a (moves, visibility,
  helpers, one build driver, `choose` in stages), C1 b, C2 b, C4 b (tests and comments),
  f1-40 (#806, the dogfood defects), `tools/mutants.sh file`. In flight: C3 b (ingest),
  C5 b (engine, with its missed mutants), C6 b (host, cli, py). Next: R (rules), then the
  close (matrix, baseline, mutant comparison with `close-b-base`, report).
- Every product lane proves the product unchanged: the baseline equal to
  `bench/results/close/1743d89a82cb.txt`, the same test list, the move check.
- Long-run queue (`tools/longrun.sh list`): the mutants of every crate on the branch
  `close-b-base` (dev before the **b** lanes), to compare with the same runs after them.
- Reporter issues open: #710, #762 (missed mutants; the engine's go with C5 b).

## Waiting on the owner's hands

- Accounts with 2FA on PyPI, crates.io and npm, and trusted publishers, at the first
  release (the names are reserved as 0.0.0 placeholders).
- Domains, a GitHub organization, the npm scope `@everygraph`, a trademark professional
  (#122).
- REPORT § 10: multi-socket servers for a day, a run script on the owner's laptop, a slow
  drive, the colour rule of the map (preview first), RAPL access, a second release-rights
  holder (D-20).

## Lessons that still change behaviour

- A planner bound that drops is checked against the run's reservation, stage by stage, on
  a graph larger than the block slack.
- A golden transcript or a test text written on Linux can hold figures of the platform
  (read mode, page size, thread count, the system's error texts): write it from inputs
  that do not depend on the platform.
- Cite items in issues by name, not by line number.
- `cmd | grep -q` under `pipefail` can be false on a large output (SIGPIPE): the oracle
  was skipped once in a merge (fixed by PR #764).
- A squash merge's body names only the pull request's own closing keyword.
- Resume after a usage limit in two waves: the critical path and reviews first.
- A window script of official suites waits for the load to fall between suites.
- Screen trademark registers before proposing a name; measure palettes and contrast and
  the configuration that ships; use the owner's OpenAlex key from
  `~/.config/openalex/key`.
