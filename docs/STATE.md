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

- F2 lanes, started 2026-12-09 with `tools/start.sh` (correctness first):
  - tools: f2-48 (#832), branch `f2-48-reports-say-what-ran`;
  - engine step 1: f2-49 (#833), PR #870, back with its author for 2 must-fixes; its six
    previews (`design/preview/refusals.md` on the branch) wait for the owner; f2-36 and
    the io/cli slice of f2-13 wait for it;
  - ingest step 1: f2-52 (#836), branch `f2-52-ingest-buffers-reserved` (ingest and py;
    the cli/host callers follow once the engine lane frees them);
  - f2-13 (#446): core's heap PR #871 and the format slice PR #872, both in tier-2
    review; the result column and the Parquet row group wait for the engine lane's cli,
    the format heap test for f2-62 (memtest, after f2-48), the window and the view for
    f2-57.
- Long-run queue: `sizes`, then `matrix validation --shapes host --limit 32G --jobs 8`.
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
