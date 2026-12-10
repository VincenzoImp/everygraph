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

- **Nothing is building: no open pull request, no lane.** The session of 2026-12-09/10
  merged #927 (dogfood frictions), #930 (the slab heap that gives freed small blocks
  back), #938 (one declaration per operation: the no-OOM suite, the oracle and the
  determinism grid iterate the registry; two heap bugs of the in-lists and the merge),
  #939 (F3 and F4 planned; their previews approved by the owner), #940 (Fable only where
  it pays), #947 (ingest: the Windows job lock, rounds and scatters reserved, the missed
  mutants), #948 (the planner's slice of f2-57), #949 (the memory model closed by rule).
- **The memory model is closed** (ADR 0035 as amended by #949; `design/DECISIONS.md`,
  2026-12-10): the engine's ledger is exact; the reserve has the fixed part and two
  kernel terms (the page tables, the page cache's index by read mode with the session's
  `left`); a kind of kernel memory gets a term only when it grows with the data and has
  killed a run, at its budget or under its tight limit. The matrix decides by no OOM, the
  process within its budget, and a tight-limit second run of each cold cell of the
  planner's choice; refusals, forced in-memory, other thread counts and default cells run
  warm. No per-term check is left.
- **Long-run queue** (queued at 02:40 on 2026-12-10, one job at a time): the build cells
  on 66ea5e103 (before #949, running), then on dev after #949: `sizes`, `tier release`,
  and the `validation` subset in three parts (`--ops build`; `pagerank wcc`; `kcore`,
  the longest: k-core on the map may reach its timeouts). Their results decide the red
  items below and f2-57's last box ("the `validation` subset green by the rule": read the
  report's "not checked" count, `--check` exits ok with cells unchecked).
- **Red items and where their fixes are:** #892 (Windows, fixed by #947) and #926 (fixed
  by #938) close at the next green push run on dev; `tier release` and #899 (f2-59's
  timeout tests, fixed by #948), `sizes` and #914 (the per-term check gone with #949; the
  untracked-heap search fixed by #947), the build kills of f2-66 (dblp-author-paper,
  osm-italy, the slab heap of #930) are decided by the queue's runs above.

## Next

A **fresh session re-plans** from this state (the owner's decision): F2's priorities and
critical path after #938 and #949, the open boxes of f2-57, f2-13, f2-52, f2-49, f2-53,
f2-66 and the findings issues, then F4's lanes (Map `f4-03`, Viewer `m5-05`; previews
approved) and F3's. Known items for it:

1. The critical path: the planner side of f2-39 and f2-30 (the closed `Representation`
   enum, derived representations, stages; the planner lock is free), then f2-07 with
   f2-44, then f2-26 (architecture review, which also answers "can the code be smaller").
2. Command line: f2-49's bugs, then the rest of f2-53.
3. New correctness box of f2-52: phases B and C of the dictionary build reserve exact
   sizes while the pages round their blocks (the review of PR #947).
4. Process: merge every ready pull request in one batch (§ 2), never one at a time;
   start a review as soon as a pull request leaves draft; an agent's fix round goes back
   to it while its context lasts.
5. Scratch left from earlier sessions to keep or delete: `bench-work` (8.4 G),
   `competitors` (5.5 G), `m3-12-reference-runs` (112 G), `audit`, `coord`,
   `coverage-87465c446.json` under `~/everygraph-work/scratch/`.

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
