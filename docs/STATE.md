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

- F2, correctness first. Merged on 2026-12-09: PRs #869–#900 (about 25), among them the
  table writer (#881), the ingest's reservations (#877, #884, #886, #889, #896, #897),
  the reserve's page tables (#895, first slice of f2-57), 32-bit planner and format
  (#888, #891, #893, #894), the approved refusal forms R1 and R3 (#900).
- Running: f2-36's room races (PR #901, in review); f2-57's third slice and the preview
  of `explain`'s `reads` reason (for the owner); f2-52's damaged zstd frames; f2-13's
  command-line holders (piped escaped ids, `export`'s pairs, `--top`).
- Waiting on a preview for the owner: the `reads` reason (f2-57) and R2's common gzip
  case (f2-49).
- Long-run queue: the `validation` matrix since 10:22 (com-friendster's slow cold cells),
  then the build cells and `sizes`; f2-48 closes on the build cells.
- Rules applied since 2026-12-09, to be written into CLAUDE.md § 4 and § 6 at the end of
  the session: a fix of a must-fix merges on the coordinator's read of its diff (a fix
  that changes a mechanism gets a check first) and one review later covers the fixes
  merged since; only a must-fix blocks a merge, a should-fix becomes a box; Fable only
  for risk:high design in the planner, memory accounting or formats, Opus medium for
  low-risk work and its reviews; one merge call per tick with every ready PR.
- Open defects found after a merge: the tier `release` timeouts (f2-59).

## Announced, to be done in a later session

- New repositories of `everygraph-org` (ADR 0036): `everygraph-bench` and the private
  `everygraph-research` at the F2 close. `everygraph-site` exists (private, 2026-12-09).

## Waiting on the owner's hands

- The site at everygraph.org (repository `everygraph-site`): import it in Vercel, add the
  domain and its DNS records, then answer PyPI's request for the organization's URL.

- Accounts with 2FA on PyPI, crates.io and npm, and trusted publishers, at the first
  release (the names are reserved as 0.0.0 placeholders).
- A trademark professional (#122).
- The registries' organizations: npm `@everygraph` created and the PyPI Organization
  `everygraph` requested (2026-12-09; PyPI approves by hand). At the first release:
  `everygraph` into each, the crates.io team, trusted publishers (f5-07).
- REPORT § 10: multi-socket servers for a day, a run script on the owner's laptop, a slow
  drive, the colour rule of the map (preview first), RAPL access, a second release-rights
  holder (D-20).
