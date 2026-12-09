# State of the project

Read this first. It says where the project is now; it is not a journal: what was merged
is in `git log`. Replace what is no longer true, in at most one commit per tick.

## Where we are (2026-12-09)

- **Repository** `VincenzoImp/everygraph` (public). `dev` is the fast default branch;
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
  `library/`), named in `.env.local` and the user settings. A symlink `~/graphlab` keeps
  the session that renamed it working; remove that link once a new
  session has started with the new settings.

## In flight

- Nothing. The session that closed F1 ends here, so that the next one starts with the
  rules of PR #863 and the new work area (`CLAUDE.md` § 1).
- Open defects found after a merge: #853 (the fuzz corpus job; fixed by PR #855, closed
  after the next green nightly run) and the tier `release` timeouts (f2-59).

## Waiting on the owner's hands

- Accounts with 2FA on PyPI, crates.io and npm, and trusted publishers, at the first
  release (the names are reserved as 0.0.0 placeholders).
- The npm scope `@everygraph`, a trademark professional (#122).
- Announced: the move of this repository to the organization `everygraph-org` (made by the
  owner; domains `everygraph.org` and `everygraph.dev` held). The coordinator runs it with
  the owner's token after F1 closes, in a quiet moment with no open pull request, by
  `plan/issues/f5-07-organization-repositories.md`.
- REPORT § 10: multi-socket servers for a day, a run script on the owner's laptop, a slow
  drive, the colour rule of the map (preview first), RAPL access, a second release-rights
  holder (D-20).
