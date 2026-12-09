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
- Lanes running, each with its worktree in `~/everygraph-work/scratch/wt-<branch>`:
  - io, #930 (f2-66 fix round with f2-36, io's boxes of f2-59 and f2-73): its `changed`
    run, then the check of fixes by a reviewer (Opus high).
  - Exposure, the critical path, #938 (f2-70, f2-39 and f2-30 without the planner): in
    tier 2 review. Its next block is the planner side of f2-39 and f2-30 (the closed
    `Representation` enum, derived representations, stages), by paths beside #948 once
    #948 is in review (CLAUDE.md § 6), then f2-07 with f2-44.
  - Planner memory, #948 draft (f2-57, f2-13, f2-65, m3-32, f2-59's timeout tests; Fable).
  - Ingest, #947 draft (f2-52 with #892's Windows lock, f2-57's build slice, f2-41, f2-72).
  - Waiting for a slot: Command line, f2-49's bugs then the rest of f2-53 (Opus high).
  - F3 and F4 are planned (#939) and their previews approved (2026-12-09): the Map lane
    (`f4-03`) and the Viewer lane (`m5-05`, no Rust) start at the next free slots.
- Long-run queue: the build cells of the matrix on dev (since 21:32), then `sizes`;
  they show whether #915 and the reserve slices ended the build kills and the red
  nightly sizes (f2-57, f2-66).
- Red now, each with its box: `tier release` and #899 (f2-59, Planner memory), `sizes`,
  the build cells and #914 (f2-57), #892 (f2-52, Ingest), #926 (f2-70, Exposure), the
  51 missed mutants of `mutants diff` at 4b2d094a1 (f2-70, f2-72, f2-13, m4-07).

## Next

**The memory model is closed (decided 2026-12-10, from the principles of `CONTRIBUTING.md`
and Fable's evaluation of the matrix of 2026-12-09).** The exact ledger, the reads that
avoid kernel memory, and the two kernel terms already built (the page tables, and the page
cache's index by read mode with the session's `left`) stay as merged. Rule: a kind of
kernel memory gets a term only when it grows with the data and has caused a measured kill;
everything else is the fixed margin, verified by a tight-limit run. No new per-kind term
(builds, readers outside a session); the matrix's and memtest's per-term checks go;
red or green is no OOM, the process within its budget, and the tight-limit second run of
each cold chosen cell; refused, forced in-memory and above-threshold cells run warm on a
shared copy. The index's cap by the group's memory is a `plan/LATER.md` line, not a
pending change.

1. **No new lane starts** (the owner, 2026-12-10). The running ones finish: #930, #938
   and #948 (fix rounds and checks), #947 (Ingest, f2-57's build slice left for last),
   and Fable's evaluation of the two choices; they merge in batches.
2. Then **one Fable lane** does it end to end, after #930 and #938 merge: the ADR 0035
   amendment (and ADR 0031, P-21 where they say it), the report and memtest checks, the
   tight-limit run and the warm cells of `tools/matrix.py`, and the open boxes it closes
   (about ten of f2-57), each with its reason; it may use Opus subagents.
3. Then the code is made safe: the merge gate, `sizes`, the matrix's build and run cells
   green on the new bound.
4. Then a **fresh session** re-plans F2 and what follows from the new state.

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
