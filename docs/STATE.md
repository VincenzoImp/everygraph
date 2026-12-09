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
- Open pull requests, each with its review as a comment (start there):
  - #927 (f2-53, cli/host/py/bench): one must-fix left, the F2 memory note can say
    something false in Python; the smallest correct rule is in the review.
  - #930 (f2-66, io, the slab heap that ends glibc's kept blocks): a criterion ticked
    without a build, a lib test that fails 3 in 1000, `fork` can deadlock a child, one
    global lock slow at 8 and 32 threads, tests of give-back and alignment.
- Long-run queue: the build cells of the matrix on dev (since 21:32), then `sizes`;
  they show whether #915 and the reserve slices ended the build kills and the red
  nightly sizes (f2-57, f2-66).
- Red now: `tier release` (two planner tests at 300 s, f2-59), `sizes` and the build
  cells until their reruns, reporter issues #892, #899, #914, #926 (check them against
  #924, #928 and the reruns).

## Next

1. Red first: #927's and #930's fix rounds (fresh fixers: their authors' contexts are
   gone), the red items above with owners (`plan/status.py`, "red now").
2. The critical path, always running: f2-39 with f2-30's boxes 2 and 3 (engine-run,
   kernels; ROADMAP "F2's lanes", Exposure).
3. Planner memory (Fable): the planner boxes of f2-57, f2-13, f2-65, m3-32 and f2-59's
   two timeout tests.
4. Ingest: f2-52's rest, f2-57's build slice, f2-41.
5. F4's planning lane (Fable, plan and previews only), beside F2; then Map. F3's after.
6. At the session's end: queue the whole matrix and `tier release`.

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
