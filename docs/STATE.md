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
  - engine step 1: f2-49 (#833), branch `f2-49-refusal-words` (its preview boxes go to
    the owner); f2-36 waits for it;
  - ingest step 1: f2-52 (#836), branch `f2-52-ingest-buffers-reserved` (ingest and py;
    the cli/host callers follow once the engine lane frees them);
  - f2-13 (#446) in slices: core's heap (`f2-13-small-untracked-slopes`), format
    (`…-format`), io's result column (`…-io`); the window and the view wait for f2-57;
  - the sweep, branch `sweep-2026-12-09`.
- Long-run queue: `sizes`, then `matrix validation --shapes host --limit 32G` in four
  parts by `--only` (com-friendster; wdc-host-2012; twitter-2010, sk-2005, openalex,
  kron-25; the rest).
- Open defects found after a merge: #853 (the fuzz corpus job; fixed by PR #855, closed
  after the next green nightly run) and the tier `release` timeouts (f2-59).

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
