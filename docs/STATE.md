# State of the project

Read this first. It says where the project is now; it is not a journal: what was merged
is in `git log`. Replace what is no longer true, in at most one commit per tick.

## Where we are (2026-12-09)

- **Repository** `everygraph-org/everygraph` (public; moved from the owner's account on
  2026-12-09, the old URL redirects). `dev` is the fast default branch;
  `main` is the verified branch (`CLAUDE.md` § 2).
- **F1 is closed** (#429, #417): the report is `docs/reports/F1.md`. F2 is next: its lane
  map is `docs/ROADMAP.md`, "F2's lanes"; `python3 plan/next.py` lists the ready issues,
  correctness first (f2-48, f2-49, f2-52, f2-36, then the Exposure lane's critical path).
- **Plan** in waves: issues labelled `later` are frozen until their milestone's close;
  ideas go to `plan/LATER.md`.
- **Rules:** `CLAUDE.md` (coordinator, and § 1 says where every other rule lives),
  `docs/WORKER.md` (workers), `CONTRIBUTING.md` (product and code), `docs/checks.md`
  (which check runs when), `.claude/agents/` (roles: implementer, reviewer, experimenter,
  sweeper).
- **This host's work area** is `~/everygraph-work/` (`data/`, `scratch/`, `merge-wt/`,
  `library/`), named in `.env.local` and the user settings.

## In flight

- F2, correctness first. On 2026-12-09 about 60 pull requests merged (#865–#932): the
  memory promise on builds (page tables of mapped scratch read by positional reads,
  #915; reserve by read mode, #895, #906, #908, #921), export and printing within their
  budget (#904, #911, #917), damaged zstd and dictionary reservations (#884, #905, #923),
  written pages (#898, #901, #910, #912), refusals in the approved words (#900, #928),
  32-bit figures (#888, #893, #894), kernels' and strong components' bounds (#918, #931),
  the determinism grid in time (#913, #924), representations by declaration (#929, the
  first box of the critical path f2-30), and the rules of block pull requests (#932).
- Lanes running (session of 2026-12-09 evening), each with its worktree in
  `~/everygraph-work/scratch/wt-<branch>`:
  - io, the fix round of #930 (f2-66) with f2-36, io's boxes of f2-59 and f2-73 (Opus high).
  - Command line, the fix round of #927 (f2-53: the F2 memory note in Python); then
    f2-49's bugs as its next block (Opus high).
  - Exposure, the critical path: f2-70's red test and mutants, f2-39 with f2-30's boxes 2
    and 3, branch `f2-39-one-declaration-per-operation` (Opus high).
  - Planner memory: the planner boxes of f2-57, f2-13, f2-65, m3-32, f2-59's two timeout
    tests, f2-71; branch `f2-57-reserve-counts-what-the-plan-holds` (Fable).
  - F4 planning (then F3): issues, lanes and previews only, branch `f4-00-epic` (Fable).
  - Waiting for a slot: Ingest (f2-52 with the Windows resume test of #892, f2-57's build
    slice, f2-41, f2-72's missed mutants).
- Long-run queue: the build cells of the matrix on dev (since 21:32), then `sizes`;
  they show whether #915 and the reserve slices ended the build kills and the red
  nightly sizes (f2-57, f2-66).
- Red now, each with its box: `tier release` and #899 (f2-59, Planner memory), `sizes`,
  the build cells and #914 (f2-57), #892 (f2-52, Ingest), #926 (f2-70, Exposure), the
  51 missed mutants of `mutants diff` at 4b2d094a1 (f2-70, f2-72, f2-13, m4-07).

## Next

1. Merge #927 and #930 after their checks of fixes; the Ingest lane at the first free slot.
2. The critical path always running: Exposure's block 1, then f2-07 with f2-44.
3. Planner memory's block 1, then f2-14 with f2-31.
4. F4's lanes once the planning pull request merges and the owner approves its previews.
5. At the session's end: queue the whole matrix and `tier release`.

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
