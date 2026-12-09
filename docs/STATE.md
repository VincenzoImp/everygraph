# State of the project

Read this first. It says where the project is now; it is not a journal: what was merged
is in `git log`. Replace what is no longer true, in at most one commit per tick.

## Where we are (2026-12-09)

- **Repository** `everygraph-org/everygraph` (public; moved from the owner's account on
  2026-12-09, the old URL redirects). `dev` is the fast default branch;
  `main` is the verified branch (`CLAUDE.md` § 2).
- **F1 is closed** (#429, #417): the report is `docs/reports/F1.md`. F2 is next: its lane
  map is `docs/ROADMAP.md`, "F2's lanes"; `python3 plan/next.py` lists the ready issues,
  correctness first (f2-48, f2-49, f2-52, f2-36, then the engine lane's critical path).
- **Plan** in waves: issues labelled `later` are frozen until their milestone's close;
  ideas go to `plan/LATER.md`.
- **Rules:** `CLAUDE.md` (coordinator, and § 1 says where every other rule lives),
  `docs/WORKER.md` (workers), `CONTRIBUTING.md` (product and code), `docs/checks.md`
  (which check runs when), `.claude/agents/` (roles: implementer, reviewer, experimenter,
  sweeper).
- **This host's work area** is `~/everygraph-work/` (`data/`, `scratch/`, `merge-wt/`,
  `library/`), named in `.env.local` and the user settings.

## In flight

- F2 lanes (correctness first):
  - tools: f2-48 (#832): PR #876 merged; its build box waits for the queue's build
    cells, then #832 closes and f2-57 (engine step 2) is free;
  - engine step 1: f2-49 (#833): PR #870 merged; the approved previews R1–R5 are next
    (R6 needs ingest's dictionary header, R7 is built); f2-36 is free once it starts;
  - ingest: f2-52 (#836): PR #877 merged; its zstd sequences box (correctness) and the
    other reader boxes are the next ingest slice; the cli/host callers follow the io/cli lane;
  - f2-13 (#446): core's heap merged (PR #871); the format slice PR #872 approved, its last
    small fixes (with the planner's 32-bit sums) in flight; the result column and the Parquet row group follow on io and cli; the format
    heap test waits for f2-62 (#875); the window and the view for f2-57.
- Long-run queue: `matrix validation --shapes host --limit 32G --jobs 8`, then the build
  cells and `sizes` after PR #876.
- Open defects found after a merge: the tier `release` timeouts (f2-59).

## Waiting on the owner's hands

- Accounts with 2FA on PyPI, crates.io and npm, and trusted publishers, at the first
  release (the names are reserved as 0.0.0 placeholders).
- A trademark professional (#122).
- The registries' organizations: npm `@everygraph` created and the PyPI Organization
  `everygraph` requested (2026-12-09; PyPI approves by hand). At the first release:
  `everygraph` into each, the crates.io team, trusted publishers (f5-07).
- REPORT § 10: multi-socket servers for a day, a run script on the owner's laptop, a slow
  drive, the colour rule of the map (preview first), RAPL access, a second release-rights
  holder (D-20).
